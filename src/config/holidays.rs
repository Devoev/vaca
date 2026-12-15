//! The `[holidays]` section: which dates count as holidays.

use chrono::{Datelike, NaiveDate, Weekday};
use holidays::Country;
use serde::{Deserialize, Deserializer};

use crate::day::{CalendarDate, Holiday};

/// Rules that decide which dates are holidays, read from the `[holidays]` config section.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HolidayRules {
    /// ISO 3166-1 alpha-2 country code, e.g. `DE`.
    #[serde(deserialize_with = "deserialize_country")]
    pub country: Country,

    #[serde(default = "full_holiday")]
    pub christmas_eve: Holiday,

    #[serde(default = "full_holiday")]
    pub new_years_eve: Holiday,
}

impl HolidayRules {
    /// Classifies the given `date` as a [`CalendarDate`].
    ///
    /// Public holidays are only recognized once the holiday database is loaded, see
    /// [`VacationCalendar::load`](crate::calendar::VacationCalendar::load).
    pub fn classify(&self, date: NaiveDate) -> CalendarDate {
        if matches!(date.weekday(), Weekday::Sat | Weekday::Sun) {
            return CalendarDate::Weekend(date);
        }

        let special = match (date.month(), date.day()) {
            (12, 24) => Some(self.christmas_eve),
            (12, 31) => Some(self.new_years_eve),
            _ => None,
        };

        match special {
            Some(Holiday::Full) => CalendarDate::Holiday(date),
            Some(Holiday::Half) => CalendarDate::HalfHoliday(date),
            _ if holidays::contains(self.country, date).unwrap_or(false) => {
                CalendarDate::Holiday(date)
            }
            _ => CalendarDate::Workday(date),
        }
    }
}

fn full_holiday() -> Holiday {
    Holiday::Full
}

fn deserialize_country<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Country, D::Error> {
    let code = String::deserialize(deserializer)?;
    code.to_uppercase().parse().map_err(|_| {
        serde::de::Error::custom(format!("unknown or unsupported country code `{code}`"))
    })
}
