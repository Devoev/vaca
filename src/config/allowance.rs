//! The `[allowance]` section: how many vacation days are available.

use std::collections::BTreeMap;
use std::ops::RangeInclusive;

use anyhow::{Result, anyhow};
use chrono::NaiveDate;
use serde::Deserialize;

use crate::day::Days;

/// How many vacation days are available.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AllowanceConfig {
    /// Vacation days for years not listed in `years`.
    pub default: Option<Days>,

    /// What happens to vacation days left at the end of a year.
    #[serde(default)]
    pub carry_over: CarryOver,

    /// Vacation days per year.
    #[serde(default)]
    pub years: BTreeMap<i32, Days>,
}

impl AllowanceConfig {
    /// Returns the range of years to compute balance for.
    ///
    /// This range starts from the earliest year to latest year or the `current_year`.
    ///
    /// The first year starts with nothing carried over.
    pub fn balance_years(&self, current_year: i32) -> RangeInclusive<i32> {
        let first = self
            .years
            .first_key_value()
            .map_or(current_year, |(&year, _)| year);
        let last = self
            .years
            .last_key_value()
            .map_or(current_year, |(&year, _)| year);
        first..=last.max(current_year)
    }

    /// Returns the vacation days available in `year`: the entry in `years`, or `default`.
    pub fn for_year(&self, year: i32) -> Result<Days> {
        self.years
            .get(&year)
            .copied()
            .or(self.default)
            .ok_or_else(|| {
                anyhow!(
                    "no vacation allowance for {year}: add it under [allowance.years] or set allowance.default"
                )
            })
    }
}

/// What happens to vacation days left at the end of a year.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub enum CarryOver {
    /// Left-over days carry over forever.
    #[default]
    Unlimited,

    /// Left-over days are lost at the end of the year.
    Never,

    /// Left-over days must be used by this date of the following year.
    Until { month: u32, day: u32 },
}

impl CarryOver {
    /// Computes the expiry date of the `year`.
    ///
    /// This the date on which days carried over expire, or `None` if they never do.
    /// With [`CarryOver::Never`], this is December 31 of the previous year: carried-over days are
    /// already expired when `year` starts.
    pub fn expiry_date(self, year: i32) -> Option<NaiveDate> {
        match self {
            CarryOver::Unlimited => None,
            CarryOver::Never => NaiveDate::from_ymd_opt(year - 1, 12, 31),
            CarryOver::Until { month, day } => NaiveDate::from_ymd_opt(year, month, day),
        }
    }
}

impl TryFrom<String> for CarryOver {
    type Error = String;

    fn try_from(value: String) -> std::result::Result<Self, Self::Error> {
        let error = || {
            format!(
                "invalid carry_over `{value}`, expected \"unlimited\", \"none\" or a date like \"03-31\""
            )
        };

        match value.as_str() {
            "unlimited" => Ok(CarryOver::Unlimited),
            "none" => Ok(CarryOver::Never),
            date => {
                let (month, day) = date.split_once('-').ok_or_else(error)?;
                let month = month.parse().map_err(|_| error())?;
                let day = day.parse().map_err(|_| error())?;

                // Use a non-leap year so the deadline exists every year.
                NaiveDate::from_ymd_opt(2001, month, day).ok_or_else(error)?;
                Ok(CarryOver::Until { month, day })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An allowance with one day in each of the `configured` years.
    fn allowance(configured: &[i32]) -> AllowanceConfig {
        AllowanceConfig {
            default: None,
            carry_over: CarryOver::Unlimited,
            years: configured.iter().map(|&year| (year, Days::ONE)).collect(),
        }
    }

    #[test]
    fn nothing_configured_uses_current_year() {
        assert_eq!(allowance(&[]).balance_years(2026), 2026..=2026);
    }

    #[test]
    fn starts_at_first_configured_year() {
        assert_eq!(allowance(&[2024, 2025]).balance_years(2026), 2024..=2026);
    }

    #[test]
    fn ends_at_last_configured_year_if_in_future() {
        assert_eq!(allowance(&[2025, 2028]).balance_years(2026), 2025..=2028);
    }

    #[test]
    fn configured_years_in_future() {
        assert_eq!(allowance(&[2030, 2031]).balance_years(2026), 2030..=2031);
    }
}
