//! Holiday rules that decide which dates are holidays.

use chrono::{Datelike, NaiveDate, Weekday};
use holidays::Country;
use serde::Deserialize;

use crate::cal_date::CalendarDate;

/// Either a full, half or no holiday.
///
/// Special dates such as Christmas Eve can be a half holiday.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Holiday {
    /// Full day off, taking it off costs no vacation.
    Full,

    /// Half day off, taking it off costs half a vacation day.
    Half,

    /// No holiday, unless the country has a public holiday on that date.
    None,
}

/// Rules that decide which dates are holidays.
#[derive(Debug, Clone, Copy)]
pub struct HolidayRules {
    pub country: Country,
    pub christmas_eve: Holiday,
    pub new_years_eve: Holiday,
}

impl HolidayRules {
    /// Classifies the given `date` as a [`CalendarDate`].
    ///
    /// Requires the holiday database to be initialized for `self.country`.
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
