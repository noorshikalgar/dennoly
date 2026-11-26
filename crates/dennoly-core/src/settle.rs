//! The month's salary slip: what a helper earned, what comes off, what is
//! paid. Every line is kept, so the slip can show its working.
//!
//! Rules (also in docs/PLAN.md):
//! - Monthly pay: the salary for the days with the household (prorated when
//!   joining or leaving mid-month); unpaid leave costs a day's pay (salary ÷
//!   days in the month) per day; an extra is paid at the extra rate, or a
//!   day's pay.
//! - Per visit: the visit rate for every visit made (working days, less
//!   leave, half days as half a visit); extras at the extra rate if one is
//!   set, else as visits.
//! - Bonuses are added and one-off deductions taken off in their month.
//! - Advances and loans come back on a fixed schedule from their first
//!   month: an advance in full, a loan in instalments, until repaid.
//! - Exact paise throughout; the total is rounded to whole rupees once, at
//!   the end (half up), and the rounding is a line of its own.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::attendance::MonthDays;
use crate::helper::{PayKind, Terms, prorate};
use crate::money::Paise;
use crate::month::Month;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MoneyKind {
    /// Money given ahead; taken back in full from its first month's pay.
    Advance,
    /// A larger amount, taken back in monthly instalments.
    Loan,
    /// Extra money for the month (Diwali, a festival).
    Bonus,
    /// A one-off amount taken off the month's pay.
    Deduction,
}

impl MoneyKind {
    pub fn as_str(self) -> &'static str {
        match self {
            MoneyKind::Advance => "advance",
            MoneyKind::Loan => "loan",
            MoneyKind::Bonus => "bonus",
            MoneyKind::Deduction => "deduction",
        }
    }

    pub fn parse(s: &str) -> Option<MoneyKind> {
        match s {
            "advance" => Some(MoneyKind::Advance),
            "loan" => Some(MoneyKind::Loan),
            "bonus" => Some(MoneyKind::Bonus),
            "deduction" => Some(MoneyKind::Deduction),
            _ => None,
        }
    }

    /// Advances and loans are given now and come back later.
    pub fn is_recovered(self) -> bool {
        matches!(self, MoneyKind::Advance | MoneyKind::Loan)
    }
}

/// An advance, loan, bonus or deduction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MoneyItem {
    pub id: String,
    pub date: NaiveDate,
    pub kind: MoneyKind,
    pub amount: Paise,
    /// The month it counts in (bonus, deduction) or starts coming back
    /// (advance, loan).
    pub month: Month,
    /// Taken back each month (loans); the whole amount for an advance.
    pub instalment: Paise,
    pub note: Option<String>,
}

impl MoneyItem {
    /// What comes back in `month` (advances and loans only).
    pub fn recovery_in(&self, month: Month) -> Paise {
        if !self.kind.is_recovered() || month < self.month {
            return 0;
        }
        let before = Paise::from(self.month.months_until(month)) * self.instalment;
        (self.amount - before).clamp(0, self.instalment)
    }

    /// What came back on schedule in the months before `month`.
    pub fn recovered_before(&self, month: Month) -> Paise {
        if !self.kind.is_recovered() || month <= self.month {
            return 0;
        }
        (Paise::from(self.month.months_until(month)) * self.instalment).min(self.amount)
    }

    /// What is still to come back after `month`'s pay.
    pub fn remaining_after(&self, month: Month) -> Paise {
        if !self.kind.is_recovered() {
            return 0;
        }
        if month < self.month {
            return self.amount;
        }
        let paid = Paise::from(self.month.months_until(month) + 1) * self.instalment;
        (self.amount - paid).max(0)
    }

    /// The last month something comes back in.
    pub fn last_month(&self) -> Month {
        if !self.kind.is_recovered() || self.instalment <= 0 {
            return self.month;
        }
        let months = (self.amount + self.instalment - 1) / self.instalment;
        self.month.plus_months(i32::try_from(months - 1).unwrap_or(i32::MAX / 2))
    }

    pub fn check(&self) -> Result<(), &'static str> {
        crate::money::check_amount(self.amount)?;
        if self.kind == MoneyKind::Loan {
            crate::money::check_amount(self.instalment)?;
            if self.instalment > self.amount {
                return Err("an instalment cannot be more than the loan");
            }
            if (self.amount + self.instalment - 1) / self.instalment > 120 {
                return Err("a loan is repaid in at most 120 instalments");
            }
        } else if self.instalment != self.amount {
            return Err("only a loan is repaid in instalments");
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SlipLine {
    pub id: String,
    pub kind: MoneyKind,
    pub date: NaiveDate,
    pub amount: Paise,
    pub note: Option<String>,
    /// Advances and loans: what is left to come back after this month.
    pub remaining: Paise,
}

/// A month's slip. Stored as it was when paid, so it never changes after.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Slip {
    pub month: Month,
    pub pay_kind: PayKind,
    /// The salary or the visit rate this month.
    pub rate: Paise,
    pub days: MonthDays,
    pub paid_leaves: u8,
    /// Monthly: the salary for the days with the household. Per visit: the
    /// regular visits.
    pub base: Paise,
    /// Monthly: a day's pay for each unpaid day.
    pub leave_deduction: Paise,
    pub extra_rate: Paise,
    pub extras: Paise,
    pub bonuses: Vec<SlipLine>,
    pub deductions: Vec<SlipLine>,
    pub recoveries: Vec<SlipLine>,
    /// Exact total before rounding.
    pub exact: Paise,
    /// What rounding to whole rupees added (or took).
    pub rounding: Paise,
    /// What to pay, in whole rupees. Negative when what comes off is more
    /// than was earned.
    pub total: Paise,
}

/// Rounds paise to whole rupees, half up (−0.50 rounds to 0).
pub fn round_rupees(p: Paise) -> Paise {
    (p + 50).div_euclid(100) * 100
}

/// `last` is the month the helper leaves in: everything still owed on an
/// advance or a loan comes back from that final pay.
pub fn slip(month: Month, terms: &Terms, days: MonthDays, money: &[MoneyItem], last: bool) -> Slip {
    let d = month.days();
    let (base, leave_deduction, extra_rate, extras) = match terms.pay_kind {
        PayKind::Monthly => {
            let s = terms.amount;
            let base = prorate(s, days.employed_days, d);
            let leave = prorate(s, days.unpaid_halves, d * 2);
            let rate = terms.extra_rate.unwrap_or_else(|| prorate(s, 1, d));
            (base, leave, rate, rate * Paise::from(days.extra))
        }
        PayKind::PerVisit => {
            let r = terms.amount;
            let rate = terms.extra_rate.unwrap_or(r);
            let regular_halves = days.visit_halves.saturating_sub(days.extra * 2);
            (prorate(r, regular_halves, 2), 0, rate, rate * Paise::from(days.extra))
        }
    };
    let line = |m: &MoneyItem, amount: Paise| SlipLine {
        id: m.id.clone(),
        kind: m.kind,
        date: m.date,
        amount,
        note: m.note.clone(),
        remaining: if last { 0 } else { m.remaining_after(month) },
    };
    let mut bonuses = Vec::new();
    let mut deductions = Vec::new();
    let mut recoveries = Vec::new();
    for m in money {
        match m.kind {
            MoneyKind::Bonus if m.month == month => bonuses.push(line(m, m.amount)),
            MoneyKind::Deduction if m.month == month => deductions.push(line(m, m.amount)),
            MoneyKind::Advance | MoneyKind::Loan => {
                let r = if last { m.amount - m.recovered_before(month) } else { m.recovery_in(month) };
                if r > 0 {
                    recoveries.push(line(m, r));
                }
            }
            _ => {}
        }
    }
    let sum = |v: &[SlipLine]| v.iter().map(|l| l.amount).sum::<Paise>();
    let exact = base - leave_deduction + extras + sum(&bonuses) - sum(&deductions) - sum(&recoveries);
    let total = round_rupees(exact);
    Slip {
        month,
        pay_kind: terms.pay_kind,
        rate: terms.amount,
        days,
        paid_leaves: terms.paid_leaves,
        base,
        leave_deduction,
        extra_rate,
        extras,
        bonuses,
        deductions,
        recoveries,
        exact,
        rounding: total - exact,
        total,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::attendance::{Mark, month_days};
    use crate::helper::WeekOffs;

    fn d(s: &str) -> NaiveDate {
        s.parse().unwrap()
    }
    fn m(s: &str) -> Month {
        s.parse().unwrap()
    }
    fn maid() -> Terms {
        Terms { pay_kind: PayKind::Monthly, amount: 600_000, week_offs: WeekOffs(64), paid_leaves: 2, extra_rate: None }
    }
    fn item(kind: MoneyKind, amount: Paise, month: &str, instalment: Paise) -> MoneyItem {
        MoneyItem { id: format!("{}-{month}", kind.as_str()), date: m(month).first_day(), kind, amount, month: m(month), instalment, note: None }
    }

    #[test]
    fn the_readme_example() {
        // ₹6,000, 2 paid leaves; November: absent 3 days, a half day; ₹1,000 advance.
        let marks = [
            (d("2026-11-03"), Mark::Absent),
            (d("2026-11-04"), Mark::Absent),
            (d("2026-11-14"), Mark::Half),
            (d("2026-11-20"), Mark::Absent),
        ];
        let days = month_days(m("2026-11"), d("2025-03-01"), None, &maid(), &marks);
        let advance = item(MoneyKind::Advance, 100_000, "2026-11", 100_000);
        let s = slip(m("2026-11"), &maid(), days, &[advance], false);
        assert_eq!(s.base, 600_000);
        assert_eq!(s.leave_deduction, 30_000, "1½ days at ₹200");
        assert_eq!(s.recoveries[0].amount, 100_000);
        assert_eq!(s.recoveries[0].remaining, 0);
        assert_eq!(s.total, 470_000, "₹4,700");
        assert_eq!(s.rounding, 0);
    }

    #[test]
    fn extras_and_bonus() {
        let days = month_days(m("2026-11"), d("2025-03-01"), None, &maid(), &[(d("2026-11-22"), Mark::Extra)]);
        let bonus = item(MoneyKind::Bonus, 300_000, "2026-11", 300_000);
        let s = slip(m("2026-11"), &maid(), days, &[bonus], false);
        assert_eq!((s.extra_rate, s.extras), (20_000, 20_000), "a day's pay");
        assert_eq!(s.total, 600_000 + 20_000 + 300_000);
        let set = Terms { extra_rate: Some(25_000), ..maid() };
        assert_eq!(slip(m("2026-11"), &set, days, &[], false).extras, 25_000);
    }

    #[test]
    fn joining_mid_month() {
        let days = month_days(m("2026-11"), d("2026-11-16"), None, &maid(), &[]);
        let s = slip(m("2026-11"), &maid(), days, &[], false);
        assert_eq!(s.base, 300_000, "15 of 30 days");
        assert_eq!(s.total, 300_000);
    }

    #[test]
    fn rounding_once_at_the_end() {
        // ₹7,777 in a 31-day month: a day is ₹250.87...
        let terms = Terms { amount: 777_700, ..maid() };
        let marks = [(d("2026-12-01"), Mark::Absent), (d("2026-12-02"), Mark::Absent), (d("2026-12-03"), Mark::Half)];
        let days = month_days(m("2026-12"), d("2025-03-01"), None, &terms, &marks);
        let s = slip(m("2026-12"), &terms, days, &[], false);
        assert_eq!(s.leave_deduction, 12_544, "½ day of 777700/31");
        assert_eq!(s.exact, 765_156);
        assert_eq!((s.total, s.rounding), (765_200, 44));
        assert_eq!(round_rupees(149), 100);
        assert_eq!(round_rupees(150), 200);
        assert_eq!(round_rupees(-50), 0);
        assert_eq!(round_rupees(-51), -100);
    }

    #[test]
    fn per_visit() {
        let cleaner = Terms { pay_kind: PayKind::PerVisit, amount: 30_000, week_offs: WeekOffs(64), paid_leaves: 0, extra_rate: None };
        let marks = [(d("2026-11-17"), Mark::Absent), (d("2026-11-18"), Mark::Half), (d("2026-11-22"), Mark::Extra)];
        let days = month_days(m("2026-11"), d("2026-11-16"), None, &cleaner, &marks);
        let s = slip(m("2026-11"), &cleaner, days, &[], false);
        // 13 working days, one missed, one half: 11½ regular visits, plus one extra.
        assert_eq!(s.base, 345_000);
        assert_eq!(s.extras, 30_000);
        assert_eq!(s.total, 375_000);
        let dearer = Terms { extra_rate: Some(50_000), ..cleaner };
        assert_eq!(slip(m("2026-11"), &dearer, days, &[], false).total, 395_000);
    }

    #[test]
    fn a_loan_in_instalments() {
        let loan = item(MoneyKind::Loan, 1_000_000, "2026-09", 300_000); // ₹10,000 at ₹3,000
        assert_eq!(loan.recovery_in(m("2026-08")), 0);
        assert_eq!(loan.recovery_in(m("2026-09")), 300_000);
        assert_eq!(loan.recovery_in(m("2026-11")), 300_000);
        assert_eq!(loan.recovery_in(m("2026-12")), 100_000, "the last, smaller instalment");
        assert_eq!(loan.recovery_in(m("2027-01")), 0);
        assert_eq!(loan.remaining_after(m("2026-08")), 1_000_000);
        assert_eq!(loan.remaining_after(m("2026-10")), 400_000);
        assert_eq!(loan.remaining_after(m("2026-12")), 0);
        assert_eq!(loan.last_month(), m("2026-12"));
        let days = month_days(m("2026-12"), d("2025-03-01"), None, &maid(), &[]);
        let s = slip(m("2026-12"), &maid(), days, &[loan], false);
        assert_eq!((s.recoveries[0].amount, s.total), (100_000, 500_000));
    }

    #[test]
    fn more_off_than_earned() {
        let days = month_days(m("2026-11"), d("2026-11-25"), None, &maid(), &[]);
        let advance = item(MoneyKind::Advance, 500_000, "2026-11", 500_000);
        let s = slip(m("2026-11"), &maid(), days, &[advance], false);
        assert_eq!(s.base, 120_000, "6 days");
        assert_eq!(s.total, -380_000, "they owe it back");
    }

    #[test]
    fn items_are_checked() {
        assert!(item(MoneyKind::Loan, 1_000_000, "2026-09", 300_000).check().is_ok());
        assert!(item(MoneyKind::Loan, 1_000_000, "2026-09", 2_000_000).check().is_err(), "instalment above the loan");
        assert!(item(MoneyKind::Loan, 1_000_000, "2026-09", 1).check().is_err(), "a million instalments");
        assert!(item(MoneyKind::Advance, 100_000, "2026-09", 50_000).check().is_err(), "advance in parts");
        assert!(item(MoneyKind::Bonus, 0, "2026-09", 0).check().is_err());
        for k in [MoneyKind::Advance, MoneyKind::Loan, MoneyKind::Bonus, MoneyKind::Deduction] {
            assert_eq!(MoneyKind::parse(k.as_str()), Some(k));
        }
    }

    #[test]
    fn leaving_settles_what_is_owed() {
        // ₹10,000 loan at ₹3,000 from September; she leaves on 15 October.
        let loan = item(MoneyKind::Loan, 1_000_000, "2026-09", 300_000);
        let later = MoneyItem { month: m("2026-11"), ..item(MoneyKind::Advance, 50_000, "2026-11", 50_000) };
        assert_eq!(loan.recovered_before(m("2026-10")), 300_000);
        let days = month_days(m("2026-10"), d("2025-03-01"), Some(d("2026-10-15")), &maid(), &[]);
        let s = slip(m("2026-10"), &maid(), days, &[loan, later], true);
        assert_eq!(s.base, 290_323, "15 of 31 days");
        let back: Vec<_> = s.recoveries.iter().map(|r| (r.amount, r.remaining)).collect();
        assert_eq!(back, vec![(700_000, 0), (50_000, 0)], "the rest of the loan and the advance from next month");
        assert_eq!(s.total, 290_300 - 750_000);
    }
}
