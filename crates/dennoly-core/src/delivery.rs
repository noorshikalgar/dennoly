//! Home deliveries: milk, newspaper, ironing, the water can...
//!
//! An item is delivered in its usual quantity on its delivery days, at the
//! price in force that day. Both the usual (quantity, days) and the price
//! change from a date onwards, so earlier days keep what applied then. A day
//! can have its own quantity (guests came: 2 litres; 0 means skipped), and a
//! pause (a trip) stops everything for a few days.
//!
//! Quantities are in thousandths of the unit (1500 = 1.5 litres), so half
//! litres and 250 g packets stay whole numbers.

use std::collections::HashMap;

use chrono::{Datelike, NaiveDate};
use serde::{Deserialize, Serialize};

use crate::helper::prorate;
use crate::money::{Paise, check_amount};
use crate::month::Month;
use crate::settle::round_rupees;

/// The largest quantity in a day: 100 units.
pub const MAX_QTY: u32 = 100_000;
/// A pause can be at most a year long.
pub const MAX_PAUSE_DAYS: i64 = 366;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PriceKind {
    /// A price for each unit delivered (milk by the litre).
    PerUnit,
    /// A fixed price for the month (most newspapers), less paused days.
    Monthly,
}

impl PriceKind {
    pub fn as_str(self) -> &'static str {
        match self {
            PriceKind::PerUnit => "per_unit",
            PriceKind::Monthly => "monthly",
        }
    }

    pub fn parse(s: &str) -> Option<PriceKind> {
        match s {
            "per_unit" => Some(PriceKind::PerUnit),
            "monthly" => Some(PriceKind::Monthly),
            _ => None,
        }
    }
}

/// What applies from a date onwards.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Usual {
    /// Thousandths of the unit on each delivery day.
    pub qty: u32,
    /// Delivery days as bits: Monday is bit 0, Sunday bit 6.
    pub days: u8,
    /// Per unit, or for the month.
    pub price: Paise,
}

impl Usual {
    pub fn check(self) -> Result<Usual, &'static str> {
        if self.qty == 0 || self.qty > MAX_QTY {
            return Err("the usual quantity must be more than 0 and at most 100");
        }
        if self.days == 0 || self.days > 0b0111_1111 {
            return Err("pick at least one delivery day");
        }
        check_amount(self.price)?;
        Ok(self)
    }

    fn delivers_on(self, date: NaiveDate) -> bool {
        self.days & (1 << date.weekday().num_days_from_monday()) != 0
    }
}

pub fn check_qty(qty: u32) -> Result<u32, &'static str> {
    if qty > MAX_QTY { Err("a day's quantity can be at most 100") } else { Ok(qty) }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pause {
    pub from: NaiveDate,
    pub to: NaiveDate,
}

impl Pause {
    pub fn check(self) -> Result<Pause, &'static str> {
        if self.to < self.from {
            return Err("a pause ends on or after the day it starts");
        }
        if (self.to - self.from).num_days() >= MAX_PAUSE_DAYS {
            return Err("a pause can be at most a year long");
        }
        Ok(self)
    }

    pub fn covers(self, date: NaiveDate) -> bool {
        self.from <= date && date <= self.to
    }
}

/// The usual in force on `date`: the latest that started on or before it.
pub fn usual_on(history: &[(NaiveDate, Usual)], date: NaiveDate) -> Option<Usual> {
    history.iter().rev().find(|(from, _)| *from <= date).map(|(_, u)| *u)
}

/// What happens on one day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Day {
    /// Before the item started or after it stopped.
    Inactive,
    Paused,
    /// Delivered (or skipped, when the quantity is 0), at this price.
    Qty { qty: u32, price: Paise, changed: bool },
}

pub struct Item<'a> {
    pub start: NaiveDate,
    pub end: Option<NaiveDate>,
    pub history: &'a [(NaiveDate, Usual)],
    pub pauses: &'a [Pause],
    /// Days with their own quantity.
    pub changes: &'a HashMap<NaiveDate, u32>,
}

impl Item<'_> {
    pub fn day(&self, date: NaiveDate) -> Day {
        if date < self.start || self.end.is_some_and(|e| date > e) {
            return Day::Inactive;
        }
        let Some(usual) = usual_on(self.history, date) else { return Day::Inactive };
        if self.pauses.iter().any(|p| p.covers(date)) {
            return Day::Paused;
        }
        match self.changes.get(&date) {
            Some(&qty) => Day::Qty { qty, price: usual.price, changed: true },
            None => Day::Qty { qty: if usual.delivers_on(date) { usual.qty } else { 0 }, price: usual.price, changed: false },
        }
    }
}

/// Consecutive days with the same quantity and price, as one line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Run {
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub days: u32,
    pub qty: u32,
    pub price: Paise,
    pub amount: Paise,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bill {
    pub month: Month,
    pub price_kind: PriceKind,
    /// Per unit: the days delivered, grouped. Monthly: one line per price,
    /// with the days counted.
    pub runs: Vec<Run>,
    /// Thousandths of the unit delivered in the month.
    pub units: u64,
    pub delivered_days: u32,
    pub paused_days: u32,
    /// Days that would have had a delivery but were set to 0.
    pub skipped_days: u32,
    /// Days with a quantity different from the usual.
    pub changed_days: u32,
    pub exact: Paise,
    pub rounding: Paise,
    pub total: Paise,
}

pub fn bill(month: Month, kind: PriceKind, item: &Item) -> Bill {
    let mut runs: Vec<Run> = Vec::new();
    let (mut units, mut delivered, mut paused, mut skipped, mut changed_days) = (0u64, 0, 0, 0, 0);
    let days_in = month.days();
    for date in month.first_day().iter_days().take(days_in as usize) {
        let (qty, price) = match item.day(date) {
            Day::Inactive => continue,
            Day::Paused => {
                paused += 1;
                continue;
            }
            Day::Qty { qty, price, changed } => {
                if changed {
                    changed_days += 1;
                    if qty == 0 {
                        skipped += 1;
                    }
                }
                (qty, price)
            }
        };
        let counts = match kind {
            PriceKind::PerUnit => qty > 0,
            // A monthly price covers every active day that is not paused.
            PriceKind::Monthly => true,
        };
        if qty > 0 {
            delivered += 1;
            units += u64::from(qty);
        }
        if !counts {
            continue;
        }
        let shown_qty = if kind == PriceKind::Monthly { 0 } else { qty };
        match runs.last_mut() {
            Some(r) if r.qty == shown_qty && r.price == price && r.to.succ_opt() == Some(date) => {
                r.to = date;
                r.days += 1;
            }
            _ => runs.push(Run { from: date, to: date, days: 1, qty: shown_qty, price, amount: 0 }),
        }
    }
    for r in &mut runs {
        r.amount = match kind {
            PriceKind::PerUnit => prorate(r.price, r.qty * r.days, 1000),
            PriceKind::Monthly => prorate(r.price, r.days, days_in),
        };
    }
    let exact: Paise = runs.iter().map(|r| r.amount).sum();
    let total = round_rupees(exact);
    Bill {
        month,
        price_kind: kind,
        runs,
        units,
        delivered_days: delivered,
        paused_days: paused,
        skipped_days: skipped,
        changed_days,
        exact,
        rounding: total - exact,
        total,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> NaiveDate {
        s.parse().unwrap()
    }
    fn m(s: &str) -> Month {
        s.parse().unwrap()
    }
    const EVERY_DAY: u8 = 0b0111_1111;
    const NO_SUNDAY: u8 = 0b0011_1111;
    fn milk() -> Vec<(NaiveDate, Usual)> {
        vec![(d("2025-01-01"), Usual { qty: 1000, days: EVERY_DAY, price: 6_200 })]
    }

    #[test]
    fn usual_is_checked() {
        assert!(Usual { qty: 1000, days: EVERY_DAY, price: 6200 }.check().is_ok());
        assert!(Usual { qty: 0, days: EVERY_DAY, price: 6200 }.check().is_err());
        assert!(Usual { qty: 100_001, days: EVERY_DAY, price: 6200 }.check().is_err());
        assert!(Usual { qty: 1000, days: 0, price: 6200 }.check().is_err());
        assert!(Usual { qty: 1000, days: EVERY_DAY, price: 0 }.check().is_err());
        assert!(Pause { from: d("2026-11-10"), to: d("2026-11-09") }.check().is_err());
        assert!(Pause { from: d("2026-01-01"), to: d("2027-01-02") }.check().is_err(), "367 days");
        assert!(Pause { from: d("2026-01-01"), to: d("2027-01-01") }.check().is_ok(), "366 days, a leap year's worth");
        assert!(Pause { from: d("2026-11-10"), to: d("2026-11-10") }.check().is_ok());
    }

    #[test]
    fn a_plain_month_of_milk() {
        let changes = HashMap::new();
        let item = Item { start: d("2025-01-01"), end: None, history: &milk(), pauses: &[], changes: &changes };
        let b = bill(m("2026-11"), PriceKind::PerUnit, &item);
        assert_eq!(b.runs.len(), 1);
        assert_eq!((b.runs[0].days, b.runs[0].amount), (30, 186_000), "30 litres at ₹62");
        assert_eq!((b.units, b.total), (30_000, 186_000));
    }

    #[test]
    fn guests_a_trip_and_a_price_rise() {
        let mut history = milk();
        history.push((d("2026-11-16"), Usual { qty: 1000, days: EVERY_DAY, price: 6_400 }));
        let changes = HashMap::from([(d("2026-11-05"), 2500), (d("2026-11-06"), 0)]);
        let pauses = [Pause { from: d("2026-11-20"), to: d("2026-11-24") }];
        let item = Item { start: d("2025-01-01"), end: None, history: &history, pauses: &pauses, changes: &changes };
        let b = bill(m("2026-11"), PriceKind::PerUnit, &item);
        let lines: Vec<_> = b.runs.iter().map(|r| (r.from.day(), r.to.day(), r.qty, r.price, r.amount)).collect();
        assert_eq!(
            lines,
            vec![
                (1, 4, 1000, 6200, 24_800),
                (5, 5, 2500, 6200, 15_500),
                (7, 15, 1000, 6200, 55_800),
                (16, 19, 1000, 6400, 25_600),
                (25, 30, 1000, 6400, 38_400),
            ]
        );
        assert_eq!((b.paused_days, b.skipped_days, b.changed_days), (5, 1, 2));
        assert_eq!(b.delivered_days, 24);
        assert_eq!(b.units, 25_500);
        assert_eq!(b.total, 160_100);
    }

    #[test]
    fn half_litres_and_rounding() {
        let history = [(d("2025-01-01"), Usual { qty: 500, days: EVERY_DAY, price: 5_450 })];
        let changes = HashMap::new();
        let item = Item { start: d("2025-01-01"), end: None, history: &history, pauses: &[], changes: &changes };
        let b = bill(m("2026-12"), PriceKind::PerUnit, &item);
        assert_eq!(b.exact, 84_475, "15.5 litres at ₹54.50");
        assert_eq!((b.total, b.rounding), (84_500, 25));
    }

    #[test]
    fn a_newspaper_on_a_monthly_price() {
        let history = [(d("2025-01-01"), Usual { qty: 1000, days: EVERY_DAY, price: 30_000 })];
        let pauses = [Pause { from: d("2026-11-20"), to: d("2026-11-24") }];
        let changes = HashMap::new();
        let item = Item { start: d("2025-01-01"), end: None, history: &history, pauses: &pauses, changes: &changes };
        let b = bill(m("2026-11"), PriceKind::Monthly, &item);
        assert_eq!(b.runs.iter().map(|r| r.days).sum::<u32>(), 25);
        assert_eq!(b.total, 25_000, "25 of 30 days of ₹300");
    }

    #[test]
    fn only_on_delivery_days_and_within_dates() {
        let history = [(d("2026-11-10"), Usual { qty: 2000, days: NO_SUNDAY, price: 1_000 })];
        let changes = HashMap::from([(d("2026-11-15"), 1000)]); // a Sunday, asked for anyway
        let item = Item { start: d("2026-11-10"), end: Some(d("2026-11-21")), history: &history, pauses: &[], changes: &changes };
        let b = bill(m("2026-11"), PriceKind::PerUnit, &item);
        // 10–21 November: 12 days, one Sunday (15th) with 1 instead of 0.
        assert_eq!(b.delivered_days, 12);
        assert_eq!(b.units, 11 * 2000 + 1000);
        assert_eq!(b.total, 23_000);
        assert_eq!(item.day(d("2026-11-09")), Day::Inactive);
        assert_eq!(item.day(d("2026-11-22")), Day::Inactive);
    }

    #[test]
    fn price_kinds_round_trip() {
        for k in [PriceKind::PerUnit, PriceKind::Monthly] {
            assert_eq!(PriceKind::parse(k.as_str()), Some(k));
        }
    }
}
