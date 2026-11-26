//! A calendar month, written "2026-11". Dennoly's screens are all about one
//! month at a time.

use std::fmt;
use std::str::FromStr;

use chrono::{Datelike, NaiveDate};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Month {
    year: i32,
    month: u32,
}

impl Month {
    pub fn new(year: i32, month: u32) -> Option<Self> {
        ((1..=12).contains(&month) && (1970..=2200).contains(&year)).then_some(Month { year, month })
    }

    pub fn of(date: NaiveDate) -> Self {
        Month { year: date.year(), month: date.month() }
    }

    pub fn year(self) -> i32 {
        self.year
    }

    pub fn month(self) -> u32 {
        self.month
    }

    pub fn first_day(self) -> NaiveDate {
        NaiveDate::from_ymd_opt(self.year, self.month, 1).expect("valid month")
    }

    pub fn last_day(self) -> NaiveDate {
        self.next().first_day().pred_opt().expect("valid date")
    }

    pub fn days(self) -> u32 {
        self.last_day().day()
    }

    pub fn next(self) -> Self {
        self.plus_months(1)
    }

    pub fn prev(self) -> Self {
        self.plus_months(-1)
    }

    /// The month `n` months later (or earlier, for negative `n`).
    pub fn plus_months(self, n: i32) -> Self {
        let index = self.year * 12 + (self.month as i32 - 1) + n;
        Month { year: index.div_euclid(12), month: index.rem_euclid(12) as u32 + 1 }
    }

    /// Whole months from `self` to `other` (positive when `other` is later).
    pub fn months_until(self, other: Month) -> i32 {
        (other.year - self.year) * 12 + other.month as i32 - self.month as i32
    }

    /// The given day in this month, moved back to the last day when the month
    /// is shorter (a bill due on the 31st is due on 30 April and 28 February).
    pub fn day_clamped(self, day: u32) -> NaiveDate {
        let day = day.clamp(1, self.days());
        NaiveDate::from_ymd_opt(self.year, self.month, day).expect("clamped day")
    }

    pub fn contains(self, date: NaiveDate) -> bool {
        Month::of(date) == self
    }
}

impl fmt::Display for Month {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}", self.year, self.month)
    }
}

impl FromStr for Month {
    type Err = &'static str;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let err = "a month looks like 2026-11";
        let (y, m) = s.trim().split_once('-').ok_or(err)?;
        if y.len() != 4 || m.len() != 2 {
            return Err(err);
        }
        Month::new(y.parse().map_err(|_| err)?, m.parse().map_err(|_| err)?).ok_or(err)
    }
}

impl Serialize for Month {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Month {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        s.parse().map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(s: &str) -> Month {
        s.parse().unwrap()
    }

    #[test]
    fn parse_and_print() {
        assert_eq!(m("2026-11").to_string(), "2026-11");
        for bad in ["2026-13", "2026-00", "26-11", "2026-1", "november", "", "2026/11"] {
            assert!(bad.parse::<Month>().is_err(), "{bad}");
        }
    }

    #[test]
    fn arithmetic_crosses_years() {
        assert_eq!(m("2026-12").next(), m("2027-01"));
        assert_eq!(m("2026-01").prev(), m("2025-12"));
        assert_eq!(m("2026-11").plus_months(14), m("2028-01"));
        assert_eq!(m("2026-11").plus_months(-23), m("2024-12"));
        assert_eq!(m("2026-11").months_until(m("2027-02")), 3);
        assert_eq!(m("2027-02").months_until(m("2026-11")), -3);
    }

    #[test]
    fn days_and_clamping() {
        assert_eq!(m("2026-02").days(), 28);
        assert_eq!(m("2028-02").days(), 29);
        assert_eq!(m("2026-04").day_clamped(31).to_string(), "2026-04-30");
        assert_eq!(m("2026-02").day_clamped(31).to_string(), "2026-02-28");
        assert_eq!(m("2026-11").day_clamped(0).to_string(), "2026-11-01");
        assert_eq!(m("2026-11").last_day().to_string(), "2026-11-30");
        assert!(m("2026-11").contains("2026-11-30".parse().unwrap()));
        assert!(!m("2026-11").contains("2026-12-01".parse().unwrap()));
    }
}
