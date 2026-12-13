//! [`CalendarDate`], a date classified as workday, weekend or holiday.

use std::cmp::Ordering;

use chrono::NaiveDate;

#[cfg(doc)]
use crate::holiday::HolidayRules;

/// A calendar date, classified as workday, weekend or holiday.
///
/// Dates are compared and ordered by their date only. With the same [`HolidayRules`], a date
/// always has the same variant, so two values with the same date are equal.
#[derive(Debug, Clone, Copy)]
pub enum CalendarDate {
    /// Any weekday that is not a holiday.
    Workday(NaiveDate),

    /// Saturday or Sunday.
    Weekend(NaiveDate),

    /// Public holiday.
    Holiday(NaiveDate),

    /// Half-day holiday, e.g. Christmas Eve in some companies.
    HalfHoliday(NaiveDate),
}

impl CalendarDate {
    /// Returns the date.
    pub fn date(&self) -> NaiveDate {
        match *self {
            CalendarDate::Workday(date)
            | CalendarDate::Weekend(date)
            | CalendarDate::Holiday(date)
            | CalendarDate::HalfHoliday(date) => date,
        }
    }

    /// Number of vacation days it costs to take this day off.
    pub fn cost(&self) -> f64 {
        match self {
            CalendarDate::Workday(..) => 1.0,
            CalendarDate::HalfHoliday(..) => 0.5,
            CalendarDate::Weekend(..) | CalendarDate::Holiday(..) => 0.0,
        }
    }
}

impl PartialEq for CalendarDate {
    fn eq(&self, other: &Self) -> bool {
        self.date() == other.date()
    }
}

impl Eq for CalendarDate {}

impl PartialOrd for CalendarDate {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for CalendarDate {
    fn cmp(&self, other: &Self) -> Ordering {
        self.date().cmp(&other.date())
    }
}
