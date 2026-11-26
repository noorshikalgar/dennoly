//! People who work for the household, and the terms they are paid on.
//!
//! A helper is paid either a monthly salary or per visit. Their terms (pay,
//! week offs, paid leaves) apply from a month onwards; a pay change in April
//! leaves March as it was. The first terms always start in the month the
//! helper joined.

use chrono::{Datelike, NaiveDate, Weekday};
use serde::{Deserialize, Serialize};

use crate::money::{Paise, check_amount};
use crate::month::Month;

/// What a helper does. Only a label (and an icon in the app); the
/// arithmetic is the same for everyone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Work {
    Maid,
    Cook,
    CookClean,
    Driver,
    Cleaner,
    Nanny,
    Gardener,
    Watchman,
    Other,
}

impl Work {
    pub const ALL: [Work; 9] = [
        Work::Maid,
        Work::Cook,
        Work::CookClean,
        Work::Driver,
        Work::Cleaner,
        Work::Nanny,
        Work::Gardener,
        Work::Watchman,
        Work::Other,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Work::Maid => "maid",
            Work::Cook => "cook",
            Work::CookClean => "cook_clean",
            Work::Driver => "driver",
            Work::Cleaner => "cleaner",
            Work::Nanny => "nanny",
            Work::Gardener => "gardener",
            Work::Watchman => "watchman",
            Work::Other => "other",
        }
    }

    pub fn parse(s: &str) -> Option<Work> {
        Work::ALL.into_iter().find(|w| w.as_str() == s)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PayKind {
    /// A fixed salary for the month.
    Monthly,
    /// A rate for each visit (a cleaner who comes twice a week).
    PerVisit,
}

impl PayKind {
    pub fn as_str(self) -> &'static str {
        match self {
            PayKind::Monthly => "monthly",
            PayKind::PerVisit => "per_visit",
        }
    }

    pub fn parse(s: &str) -> Option<PayKind> {
        match s {
            "monthly" => Some(PayKind::Monthly),
            "per_visit" => Some(PayKind::PerVisit),
            _ => None,
        }
    }
}

/// The weekly days off, as bits: Monday is bit 0, Sunday bit 6.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct WeekOffs(pub u8);

impl WeekOffs {
    pub const NONE: WeekOffs = WeekOffs(0);

    pub fn is_off(self, day: Weekday) -> bool {
        self.0 & (1 << day.num_days_from_monday()) != 0
    }

    /// At least one working day a week, and no bits beyond Sunday.
    pub fn check(self) -> Result<WeekOffs, &'static str> {
        if self.0 > 0b0111_1111 {
            return Err("week offs are days of the week");
        }
        if self.0 == 0b0111_1111 {
            return Err("there must be at least one working day a week");
        }
        Ok(self)
    }
}

/// The most paid leaves a month can allow.
pub const MAX_PAID_LEAVES: u8 = 10;

/// How a helper is paid, from some month onwards.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Terms {
    pub pay_kind: PayKind,
    /// The month's salary, or the rate per visit.
    pub amount: Paise,
    pub week_offs: WeekOffs,
    /// Absences a month that are still paid (monthly pay only).
    pub paid_leaves: u8,
    /// Pay for an extra visit; `None` means a day's pay (salary ÷ days in the
    /// month) or the visit rate.
    pub extra_rate: Option<Paise>,
}

impl Terms {
    pub fn check(self) -> Result<Terms, &'static str> {
        check_amount(self.amount)?;
        self.week_offs.check()?;
        if self.paid_leaves > MAX_PAID_LEAVES {
            return Err("paid leaves can be at most 10 a month");
        }
        if self.pay_kind == PayKind::PerVisit && self.paid_leaves != 0 {
            return Err("paid leaves are only for a monthly salary");
        }
        if let Some(rate) = self.extra_rate {
            check_amount(rate)?;
        }
        Ok(self)
    }
}

/// The terms in force in `month`: the latest that started on or before it.
/// `history` is sorted by month, oldest first. Before the first terms there
/// are none (the helper had not joined yet).
pub fn terms_for(history: &[(Month, Terms)], month: Month) -> Option<&Terms> {
    history.iter().rev().find(|(from, _)| *from <= month).map(|(_, t)| t)
}

/// When a helper's start date moves, their first terms move with it, so
/// that the first terms always begin in the month they joined. Returns the
/// months whose terms are dropped (they would start before the new first
/// terms, and are replaced by it) and the move of the first terms, if any.
///
/// `months` is sorted, oldest first, and not empty. Works the same for
/// deliveries, whose changes start on a date rather than a month.
pub fn rebase_terms<T: Ord + Copy>(months: &[T], start: T) -> (Vec<T>, Option<(T, T)>) {
    // The terms that should be in force in the start month: the latest that
    // began on or before it, or else the earliest.
    let keep = months.iter().rposition(|m| *m <= start).unwrap_or(0);
    let drop = months[..keep].to_vec();
    let first = months[keep];
    let moved = (first != start).then_some((first, start));
    (drop, moved)
}

/// The days of `month` the helper was with the household, between their
/// start date and (if they left) their end date, both included.
pub fn employed_days(month: Month, start: NaiveDate, end: Option<NaiveDate>) -> u32 {
    let from = start.max(month.first_day());
    let to = end.map_or(month.last_day(), |e| e.min(month.last_day()));
    if to < from { 0 } else { (to - from).num_days() as u32 + 1 }
}

/// The employed days that are not week offs: the days they are expected.
pub fn working_days(month: Month, start: NaiveDate, end: Option<NaiveDate>, offs: WeekOffs) -> u32 {
    let from = start.max(month.first_day());
    let to = end.map_or(month.last_day(), |e| e.min(month.last_day()));
    from.iter_days().take_while(|d| *d <= to).filter(|d| !offs.is_off(d.weekday())).count() as u32
}

/// `amount × num ÷ den`, rounded to the nearest paisa (half up).
pub fn prorate(amount: Paise, num: u32, den: u32) -> Paise {
    assert!(den > 0, "prorate by zero days");
    let n = i128::from(amount) * i128::from(num) * 2 + i128::from(den);
    (n / (i128::from(den) * 2)) as Paise
}

/// What a month would cost if nothing unusual happens (no leave beyond the
/// paid ones, no extras, no advances): the salary for the days employed, or
/// the visit rate for every working day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Estimate {
    pub employed_days: u32,
    pub working_days: u32,
    pub amount: Paise,
}

pub fn estimate(month: Month, start: NaiveDate, end: Option<NaiveDate>, terms: &Terms) -> Estimate {
    let employed = employed_days(month, start, end);
    let working = working_days(month, start, end, terms.week_offs);
    let amount = match terms.pay_kind {
        PayKind::Monthly => prorate(terms.amount, employed, month.days()),
        PayKind::PerVisit => terms.amount * Paise::from(working),
    };
    Estimate { employed_days: employed, working_days: working, amount }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(s: &str) -> Month {
        s.parse().unwrap()
    }
    fn d(s: &str) -> NaiveDate {
        s.parse().unwrap()
    }
    fn monthly(amount: Paise, offs: u8, leaves: u8) -> Terms {
        Terms { pay_kind: PayKind::Monthly, amount, week_offs: WeekOffs(offs), paid_leaves: leaves, extra_rate: None }
    }
    const SUNDAY: u8 = 1 << 6;

    #[test]
    fn work_names_round_trip() {
        for w in Work::ALL {
            assert_eq!(Work::parse(w.as_str()), Some(w));
        }
        assert_eq!(Work::parse("butler"), None);
    }

    #[test]
    fn week_offs() {
        let offs = WeekOffs(SUNDAY | 1); // Sunday and Monday
        assert!(offs.is_off(Weekday::Sun) && offs.is_off(Weekday::Mon));
        assert!(!offs.is_off(Weekday::Tue));
        assert!(WeekOffs(0b0111_1111).check().is_err(), "every day off");
        assert!(WeekOffs(0b1000_0000).check().is_err(), "an eighth day");
        assert!(WeekOffs::NONE.check().is_ok());
    }

    #[test]
    fn terms_are_checked() {
        assert!(monthly(600_000, SUNDAY, 2).check().is_ok());
        assert!(monthly(0, SUNDAY, 2).check().is_err(), "no pay");
        assert!(monthly(600_000, SUNDAY, 11).check().is_err(), "too many leaves");
        let visit = Terms { pay_kind: PayKind::PerVisit, ..monthly(30_000, 0, 1) };
        assert!(visit.check().is_err(), "paid leaves on per-visit pay");
        assert!(Terms { paid_leaves: 0, ..visit }.check().is_ok());
        assert!(Terms { extra_rate: Some(-5), ..monthly(600_000, 0, 0) }.check().is_err());
    }

    #[test]
    fn the_terms_in_force() {
        let history = [(m("2026-01"), monthly(500_000, 0, 2)), (m("2026-04"), monthly(600_000, 0, 2))];
        assert_eq!(terms_for(&history, m("2025-12")), None, "before joining");
        assert_eq!(terms_for(&history, m("2026-01")).unwrap().amount, 500_000);
        assert_eq!(terms_for(&history, m("2026-03")).unwrap().amount, 500_000, "March keeps the old pay");
        assert_eq!(terms_for(&history, m("2026-04")).unwrap().amount, 600_000);
        assert_eq!(terms_for(&history, m("2027-09")).unwrap().amount, 600_000);
    }

    #[test]
    fn first_terms_follow_the_start_date() {
        let months = [m("2026-01"), m("2026-04"), m("2026-07")];
        // Joined earlier than thought: the first terms move back.
        assert_eq!(rebase_terms(&months, m("2025-11")), (vec![], Some((m("2026-01"), m("2025-11")))));
        // Same month: nothing to do.
        assert_eq!(rebase_terms(&months, m("2026-01")), (vec![], None));
        // Joined later, in May: April's terms were the ones in force then;
        // January's never applied.
        assert_eq!(rebase_terms(&months, m("2026-05")), (vec![m("2026-01")], Some((m("2026-04"), m("2026-05")))));
        // Joined exactly when a pay change began.
        assert_eq!(rebase_terms(&months, m("2026-07")), (vec![m("2026-01"), m("2026-04")], None));
    }

    #[test]
    fn days_with_the_household() {
        let nov = m("2026-11"); // 30 days, starts on a Sunday
        assert_eq!(employed_days(nov, d("2025-03-01"), None), 30);
        assert_eq!(employed_days(nov, d("2026-11-16"), None), 15, "joined on the 16th");
        assert_eq!(employed_days(nov, d("2025-03-01"), Some(d("2026-11-10"))), 10, "left on the 10th");
        assert_eq!(employed_days(nov, d("2026-12-01"), None), 0, "not yet joined");
        assert_eq!(employed_days(nov, d("2025-03-01"), Some(d("2026-10-31"))), 0, "already left");
        // November 2026 has five Sundays (1, 8, 15, 22, 29).
        assert_eq!(working_days(nov, d("2025-03-01"), None, WeekOffs(SUNDAY)), 25);
        assert_eq!(working_days(nov, d("2026-11-16"), None, WeekOffs(SUNDAY)), 13);
        assert_eq!(working_days(nov, d("2026-12-01"), None, WeekOffs(SUNDAY)), 0);
    }

    #[test]
    fn prorating_rounds_to_the_nearest_paisa() {
        assert_eq!(prorate(600_000, 15, 30), 300_000);
        assert_eq!(prorate(100, 1, 3), 33);
        assert_eq!(prorate(200, 1, 3), 67);
        assert_eq!(prorate(1, 1, 2), 1, "half rounds up");
        assert_eq!(prorate(1_000_000_000_000, 31, 31), 1_000_000_000_000, "no overflow");
    }

    #[test]
    fn a_months_estimate() {
        let nov = m("2026-11");
        let maid = monthly(600_000, SUNDAY, 2);
        assert_eq!(
            estimate(nov, d("2025-03-01"), None, &maid),
            Estimate { employed_days: 30, working_days: 25, amount: 600_000 }
        );
        assert_eq!(estimate(nov, d("2026-11-16"), None, &maid).amount, 300_000, "half the month");
        let cleaner = Terms { pay_kind: PayKind::PerVisit, ..monthly(30_000, SUNDAY, 0) };
        assert_eq!(estimate(nov, d("2025-03-01"), None, &cleaner).amount, 25 * 30_000);
    }
}
