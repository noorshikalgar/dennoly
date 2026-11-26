//! Dennoly domain logic that does not need a database: money amounts,
//! calendar months, phone numbers, safe labels, helpers' pay terms, and (to
//! come) the month's attendance and settlement arithmetic.

pub mod attendance;
pub mod delivery;
pub mod helper;
pub mod money;
pub mod month;
pub mod phone;
pub mod settle;
pub mod text;

pub use attendance::{Mark, MonthDays};
pub use helper::{PayKind, Terms, WeekOffs, Work};
pub use money::{Paise, check_amount};
pub use month::Month;
pub use phone::normalize_phone;
pub use settle::{MoneyItem, MoneyKind, Slip};
pub use text::{TextError, clean_label, clean_note};
