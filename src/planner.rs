//! [`Planner`] struct to plan the vacation calendar.

use std::collections::HashMap;
use std::iter::zip;
use std::ops::RangeInclusive;

use chrono::{Datelike, NaiveDate};

use crate::display::{CalendarColors, CalendarYear};
use crate::vacation_day::VacationDay;

/// Vacation planner.
pub struct Planner {
    /// Vector of all vacation days.
    vacation_days: Vec<VacationDay>,

    /// The first year covered by this planner.
    first: i32,

    /// The last year covered by this planner.
    last: i32,

    /// Year to total vacation days map.
    vacation_days_per_year: HashMap<i32, usize>,
}

impl Planner {
    /// Constructs a new vacation planner from a given iterator of dates for vacation.
    pub fn new(
        dates: impl Iterator<Item = NaiveDate>,
        years: RangeInclusive<i32>,
        vacation_days: &[usize],
    ) -> Self {
        Planner {
            vacation_days: dates.map(VacationDay::from).collect(),
            first: *years.start(),
            last: *years.end(),
            vacation_days_per_year: zip(years, vacation_days.to_vec()).collect(),
        }
    }

    /// Returns `true` if the given `day` is a vacation day, `false` otherwise.
    pub fn is_vacation(&self, day: &VacationDay) -> bool {
        self.vacation_days.contains(day)
    }

    /// Returns the total number of days used for vacation in the given `year`.
    fn num_taken_days_year(&self, year: i32) -> usize {
        self.vacation_days
            .iter()
            .filter(|day| matches!(day, VacationDay::Workday(date) if date.year() == year))
            .count()
    }

    /// Returns the total number of remaining vacation days in the given `year`.
    fn num_remaining_days_year(&self, year: i32) -> usize {
        self.vacation_days_per_year[&year] - self.num_taken_days_year(year)
    }

    /// Returns the total number of remaining vacation days until the given `year` (inclusive).
    pub fn num_remaining_days_until(&self, year: i32) -> usize {
        (self.first..=year)
            .map(|y| self.num_remaining_days_year(y))
            .sum()
    }

    /// Returns the total number of remaining vacation days.
    pub fn num_remaining_days(&self) -> usize {
        self.num_remaining_days_until(self.last)
    }

    /// Returns a [`CalendarYear`] for the given `year` and `columns` months per row.
    pub fn year(&self, year: i32, columns: usize) -> CalendarYear<'_> {
        CalendarYear {
            planner: self,
            year,
            columns,
            colors: CalendarColors::default(),
        }
    }
}
