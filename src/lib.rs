//! Spanish number spell-out, date conversions and the Banguat exchange rate for CSGT apps.
//!
//! Port of the pure helpers of `csgt/utils` `v10.1.1` (`Csgt\Utils\Utils`).
#[cfg(feature = "admin")]
pub mod admin;
#[cfg(feature = "banguat")]
mod banguat;
mod dates;
mod spell_out;

pub use dates::{HUMAN_TO_MYSQL_FAILURE, MYSQL_TO_HUMAN_FAILURE, human_to_mysql_date, mysql_to_human_date};
pub use spell_out::{Currency, SpellOutError, SpellOutOptions, UnknownCurrency, spell_out};

#[cfg(feature = "banguat")]
pub use banguat::{ENDPOINT, exchange_rate, exchange_rate_at};
