use chrono::{Datelike, NaiveDate, Weekday};
use holidays::Country;

/// A vacation day.
#[derive(Debug, PartialEq, Eq)]
pub enum VacationDay {
    /// Any weekday that is not a holiday.
    Workday(NaiveDate),

    /// Saturday or Sunday.
    Weekend(NaiveDate),

    /// National holiday.
    Holiday(NaiveDate),
}

impl From<NaiveDate> for VacationDay {
    /// Constructs a [`VacationDay`] from a given `date`.
    ///
    /// Checks if the date is either a weekend or a national holiday. Otherwise it is a workday.
    fn from(date: NaiveDate) -> Self {
        // Match against (Month, Day, Weekday)
        match (date.month(), date.day(), date.weekday()) {
            // Weekend
            (.., Weekday::Sat | Weekday::Sun) => VacationDay::Weekend(date),

            // Dec 24 & Dec 31
            (12, 24 | 31, ..) => VacationDay::Holiday(date),

            // Other national holiday
            _ if holidays::contains(Country::DE, date).unwrap_or(false) => {
                VacationDay::Holiday(date)
            }

            // Standard Workday
            _ => VacationDay::Workday(date),
        }
    }
}
