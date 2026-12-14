//! [`Planner`] struct to plan the vacation calendar.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::RangeInclusive;

use chrono::NaiveDate;

use crate::cal_date::CalendarDate;
use crate::config::CarryOver;
use crate::display::{CalendarColors, CalendarYear};
use crate::holiday::HolidayRules;

/// Vacation planner.
pub struct Planner {
    /// All vacation days, sorted by date.
    vacation_days: BTreeSet<CalendarDate>,

    /// Rules that decide which dates are holidays.
    rules: HolidayRules,

    /// The years covered by this planner.
    years: RangeInclusive<i32>,

    /// Vacation days available in each year of `years`.
    allowance: BTreeMap<i32, f64>,

    /// What happens to vacation days left at the end of a year.
    carry_over: CarryOver,
}

/// Vacation balance of a single year.
#[derive(Debug, Clone, Copy)]
pub struct YearSummary {
    pub year: i32,

    /// Days carried over from the previous year (negative if it was overdrawn).
    pub carried_in: f64,

    /// Carried-over days that expire unused.
    pub expired: f64,

    /// The date on which carried-over days expire, if they do.
    pub expiry: Option<NaiveDate>,

    /// Days left at the end of the year.
    pub remaining: f64,
}

impl Planner {
    /// Constructs a new vacation planner from the given vacation `dates`.
    ///
    /// `allowance` must contain an entry for every year in `years`.
    pub fn new(
        dates: impl IntoIterator<Item = NaiveDate>,
        rules: HolidayRules,
        years: RangeInclusive<i32>,
        allowance: BTreeMap<i32, f64>,
        carry_over: CarryOver,
    ) -> Self {
        Planner {
            vacation_days: dates.into_iter().map(|date| rules.classify(date)).collect(),
            rules,
            years,
            allowance,
            carry_over,
        }
    }

    /// Classifies the given `date` as a [`CalendarDate`].
    pub fn classify(&self, date: NaiveDate) -> CalendarDate {
        self.rules.classify(date)
    }

    /// Returns `true` if the given `date` is a vacation day, `false` otherwise.
    pub fn is_vacation(&self, date: &CalendarDate) -> bool {
        self.vacation_days.contains(date)
    }

    /// Returns the vacation days used between `from` and `to` (inclusive).
    fn taken(&self, from: NaiveDate, to: NaiveDate) -> f64 {
        self.vacation_days
            .iter()
            .filter(|day| (from..=to).contains(&day.date()))
            .map(CalendarDate::cost)
            .sum()
    }

    /// Returns the vacation balance of every year, in order.
    ///
    /// Carried-over days are used before the days of the current year.
    pub fn summaries(&self) -> Vec<YearSummary> {
        let mut carried_in = 0.0;

        self.years
            .clone()
            .map(|year| {
                let first = NaiveDate::from_ymd_opt(year, 1, 1).unwrap();
                let last = NaiveDate::from_ymd_opt(year, 12, 31).unwrap();

                let expiry = match self.carry_over {
                    CarryOver::Unlimited => None,
                    CarryOver::Never => first.pred_opt(),
                    CarryOver::Until(month, day) => NaiveDate::from_ymd_opt(year, month, day),
                };
                let expired = match expiry {
                    Some(expiry) if carried_in > 0.0 => {
                        let used_before_expiry = if expiry < first {
                            0.0
                        } else {
                            self.taken(first, expiry)
                        };
                        (carried_in - used_before_expiry).max(0.0)
                    }
                    _ => 0.0,
                };

                let summary = YearSummary {
                    year,
                    carried_in,
                    expired,
                    expiry,
                    remaining: carried_in - expired + self.allowance[&year]
                        - self.taken(first, last),
                };
                carried_in = summary.remaining;
                summary
            })
            .collect()
    }

    /// Returns a [`CalendarYear`] for the given `year` and `columns` months per row.
    pub fn year(&self, year: i32, columns: usize, colors: CalendarColors) -> CalendarYear<'_> {
        CalendarYear {
            planner: self,
            year,
            columns,
            colors,
        }
    }
}
