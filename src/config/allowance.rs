//! The `[allowance]` section: how many vacation days are available.

use std::collections::BTreeMap;

use anyhow::{Result, anyhow};
use chrono::NaiveDate;
use serde::Deserialize;

use crate::days::Days;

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
