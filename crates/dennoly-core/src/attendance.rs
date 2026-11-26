//! Attendance, kept as exceptions only: every working day counts as present
//! unless someone marked it absent or a half day; "extra" is a visit on top
//! (on a week off, or extra work on a working day).
//!
//! Leave is counted in half days, so that half days stay whole numbers.

use chrono::{Datelike, NaiveDate};
use serde::{Deserialize, Serialize};

use crate::helper::{Terms, WeekOffs};
use crate::month::Month;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mark {
    Absent,
    Half,
    Extra,
}

impl Mark {
    pub fn as_str(self) -> &'static str {
        match self {
            Mark::Absent => "absent",
            Mark::Half => "half",
            Mark::Extra => "extra",
        }
    }

    pub fn parse(s: &str) -> Option<Mark> {
        match s {
            "absent" => Some(Mark::Absent),
            "half" => Some(Mark::Half),
            "extra" => Some(Mark::Extra),
            _ => None,
        }
    }
}

/// How far ahead a day can be marked (leave told in advance).
pub const MAX_DAYS_AHEAD: i64 = 90;

/// Whether `mark` makes sense on `date` for a helper with these dates and
/// week offs. `today` bounds how far ahead one can mark.
pub fn check_mark(
    date: NaiveDate,
    mark: Mark,
    start: NaiveDate,
    end: Option<NaiveDate>,
    offs: WeekOffs,
    today: NaiveDate,
) -> Result<(), &'static str> {
    if date < start || end.is_some_and(|e| date > e) {
        return Err("they did not work for the household on that day");
    }
    if (date - today).num_days() > MAX_DAYS_AHEAD {
        return Err("a day can be marked at most 90 days ahead");
    }
    if mark != Mark::Extra && offs.is_off(date.weekday()) {
        return Err("that day is their week off");
    }
    Ok(())
}

/// A month's days for one helper, as the slip will use them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MonthDays {
    /// Days with the household (from joining to leaving, within the month).
    pub employed_days: u32,
    /// Employed days that are not week offs.
    pub working_days: u32,
    pub absent: u32,
    pub half: u32,
    pub extra: u32,
    /// Leave taken, in half days: 2 per absence, 1 per half day.
    pub leave_halves: u32,
    /// The part of it covered by paid leaves, in half days.
    pub paid_halves: u32,
    /// The rest, which costs pay, in half days.
    pub unpaid_halves: u32,
    /// Visits made, in half days (per-visit pay): working days, less leave,
    /// plus extras.
    pub visit_halves: u32,
}

/// Counts a month. Marks outside the month or the employment are ignored,
/// and so is leave marked on what is (now) a week off: if a pay change
/// moved the week off, the old mark no longer counts.
pub fn month_days(
    month: Month,
    start: NaiveDate,
    end: Option<NaiveDate>,
    terms: &Terms,
    marks: &[(NaiveDate, Mark)],
) -> MonthDays {
    let employed_days = crate::helper::employed_days(month, start, end);
    let working_days = crate::helper::working_days(month, start, end, terms.week_offs);
    let mut d = MonthDays { employed_days, working_days, ..Default::default() };
    for &(date, mark) in marks {
        if !month.contains(date) || date < start || end.is_some_and(|e| date > e) {
            continue;
        }
        let off = terms.week_offs.is_off(date.weekday());
        match mark {
            Mark::Absent if !off => d.absent += 1,
            Mark::Half if !off => d.half += 1,
            Mark::Extra => d.extra += 1,
            _ => {}
        }
    }
    d.leave_halves = d.absent * 2 + d.half;
    d.paid_halves = d.leave_halves.min(u32::from(terms.paid_leaves) * 2);
    d.unpaid_halves = d.leave_halves - d.paid_halves;
    d.visit_halves = (d.working_days * 2).saturating_sub(d.leave_halves) + d.extra * 2;
    d
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::helper::PayKind;

    fn d(s: &str) -> NaiveDate {
        s.parse().unwrap()
    }
    const SUNDAY: WeekOffs = WeekOffs(64);
    fn maid() -> Terms {
        Terms { pay_kind: PayKind::Monthly, amount: 600_000, week_offs: SUNDAY, paid_leaves: 2, extra_rate: None }
    }
    const TODAY: &str = "2026-11-26";

    #[test]
    fn what_can_be_marked() {
        let (start, today) = (d("2025-03-01"), d(TODAY));
        let ok = |date: &str, m| check_mark(d(date), m, start, None, SUNDAY, today);
        assert!(ok("2026-11-24", Mark::Absent).is_ok());
        assert!(ok("2026-11-24", Mark::Half).is_ok());
        assert!(ok("2026-11-24", Mark::Extra).is_ok(), "extra work on a working day");
        assert!(ok("2026-11-22", Mark::Extra).is_ok(), "came on a Sunday");
        assert!(ok("2026-11-22", Mark::Absent).is_err(), "absent on the week off");
        assert!(ok("2026-11-22", Mark::Half).is_err());
        assert!(ok("2025-02-28", Mark::Absent).is_err(), "before joining");
        assert!(ok("2026-12-21", Mark::Absent).is_ok(), "leave told in advance");
        assert!(ok("2027-03-01", Mark::Absent).is_err(), "too far ahead");
        let left = check_mark(d("2026-11-03"), Mark::Absent, start, Some(d("2026-10-31")), SUNDAY, today);
        assert!(left.is_err(), "after leaving");
    }

    #[test]
    fn an_ordinary_month() {
        let days = month_days("2026-11".parse().unwrap(), d("2025-03-01"), None, &maid(), &[]);
        assert_eq!((days.employed_days, days.working_days), (30, 25));
        assert_eq!((days.leave_halves, days.unpaid_halves), (0, 0));
        assert_eq!(days.visit_halves, 50);
    }

    #[test]
    fn leave_beyond_the_paid_leaves() {
        // The README's example: three absences and a half day, two paid leaves.
        let marks = [
            (d("2026-11-03"), Mark::Absent),
            (d("2026-11-04"), Mark::Absent),
            (d("2026-11-14"), Mark::Half),
            (d("2026-11-20"), Mark::Absent),
            (d("2026-11-22"), Mark::Extra), // a Sunday
        ];
        let days = month_days("2026-11".parse().unwrap(), d("2025-03-01"), None, &maid(), &marks);
        assert_eq!((days.absent, days.half, days.extra), (3, 1, 1));
        assert_eq!(days.leave_halves, 7, "3½ days");
        assert_eq!(days.paid_halves, 4, "2 paid leaves");
        assert_eq!(days.unpaid_halves, 3, "1½ days unpaid");
        assert_eq!(days.visit_halves, 50 - 7 + 2);
    }

    #[test]
    fn leave_within_the_paid_leaves_costs_nothing() {
        let marks = [(d("2026-11-03"), Mark::Absent), (d("2026-11-05"), Mark::Half)];
        let days = month_days("2026-11".parse().unwrap(), d("2025-03-01"), None, &maid(), &marks);
        assert_eq!((days.leave_halves, days.paid_halves, days.unpaid_halves), (3, 3, 0));
    }

    #[test]
    fn marks_that_do_not_count() {
        let marks = [
            (d("2026-10-31"), Mark::Absent), // another month
            (d("2026-11-01"), Mark::Absent), // a Sunday (week off moved here later)
            (d("2026-11-10"), Mark::Absent), // before joining
            (d("2026-11-20"), Mark::Absent),
        ];
        let days = month_days("2026-11".parse().unwrap(), d("2026-11-16"), None, &maid(), &marks);
        assert_eq!(days.absent, 1);
        assert_eq!((days.employed_days, days.working_days), (15, 13));
    }

    #[test]
    fn mark_names_round_trip() {
        for m in [Mark::Absent, Mark::Half, Mark::Extra] {
            assert_eq!(Mark::parse(m.as_str()), Some(m));
        }
        assert_eq!(Mark::parse("present"), None);
    }
}
