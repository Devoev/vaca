//! [`VacationCalendar`]: which days are vacation, and how much each of them costs.

use std::collections::BTreeSet;
use std::ops::RangeInclusive;
use std::path::Path;

use anyhow::{Context, Result};
use chrono::NaiveDate;

use crate::config::{CalendarConfig, HolidayRules};
use crate::day::{CalendarDate, Days};
use crate::source;

/// The vacation days, each classified as workday, weekend or holiday.
pub struct VacationCalendar {
    /// Rules that decide which dates are holidays.
    rules: HolidayRules,

    /// All vacation days, sorted by date.
    vacation_days: BTreeSet<CalendarDate>,
}

impl VacationCalendar {
    /// Loads data to construct a new [`VacationCalendar`].
    ///
    /// The function reads the vacation dates from `source`, loads the public holidays of `rules.country` for
    /// `years` into the holiday database, and creates a calendar classified with `rules`.
    ///
    /// A relative path in `source` is resolved against `config_dir`.
    ///
    /// The holiday database is global and can only be loaded once, so this must be called at
    /// most once per process.
    ///
    /// # Panics
    /// Panics if the holiday database has no data for one of the `years`.
    pub async fn load(
        source: CalendarConfig,
        config_dir: &Path,
        rules: HolidayRules,
        years: RangeInclusive<i32>,
    ) -> Result<Self> {
        let dates = source::load_vacation_dates(&source, config_dir).await?;

        holidays::Builder::new()
            .countries(&[rules.country])
            .years(*years.start()..*years.end() + 1)
            .init()
            .context("could not load holiday data")?;

        for year in years {
            let first = NaiveDate::from_ymd_opt(year, 1, 1).unwrap();
            assert!(
                holidays::contains(rules.country, first).is_ok(),
                "no holiday data for {year}"
            );
        }

        Ok(Self::new(dates, rules))
    }

    /// Constructs a new [`VacationCalendar`].
    ///
    /// The vacation dates are provides as the `dates` iterator.
    /// Upon construction, each date is classified according to the given holiday `rules`
    ///
    /// Note that this function does **not** load the holiday database.
    /// This has to be done before.
    pub fn new(dates: impl IntoIterator<Item = NaiveDate>, rules: HolidayRules) -> Self {
        let vacation_days = dates.into_iter().map(|date| rules.classify(date)).collect();
        VacationCalendar {
            rules,
            vacation_days,
        }
    }

    /// Classifies any `date`, vacation or not, as a [`CalendarDate`].
    pub fn classify(&self, date: NaiveDate) -> CalendarDate {
        self.rules.classify(date)
    }

    /// Returns `true` if the given `date` is a vacation day, `false` otherwise.
    pub fn is_vacation(&self, date: &CalendarDate) -> bool {
        self.vacation_days.contains(date)
    }

    /// Returns the vacation days used between `from` and `to` (inclusive).
    pub fn taken(&self, from: NaiveDate, to: NaiveDate) -> Days {
        self.vacation_days
            .iter()
            .filter(|day| (from..=to).contains(&day.date()))
            .map(CalendarDate::cost)
            .sum()
    }
}
