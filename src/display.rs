//! Everything that is printed: the calendar grid and the vacation balance.

use core::fmt;
use std::fmt::Display;

use chrono::{Datelike, Month, NaiveDate};
use owo_colors::OwoColorize;

use crate::balance::Balances;
use crate::calendar::VacationCalendar;
use crate::config::CalendarColors;
use crate::day::CalendarDate;

/// A calendar year displayed in a grid of months, with `columns` months per row.
pub struct CalendarYear<'a> {
    /// The vacation days to display.
    calendar: &'a VacationCalendar,

    /// Colors to use for each type of vacation day.
    colors: &'a CalendarColors,

    /// The year to display.
    year: i32,

    /// Number of columns to display in the calendar.
    columns: usize,
}

impl<'a> CalendarYear<'a> {
    /// Creates a calendar of `year` from `calendar` in `colors`, with `columns` months per row.
    pub fn new(
        calendar: &'a VacationCalendar,
        colors: &'a CalendarColors,
        year: i32,
        columns: usize,
    ) -> Self {
        CalendarYear {
            calendar,
            colors,
            year,
            columns,
        }
    }
}

impl Display for CalendarYear<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        const MONTH_WIDTH: usize = 21;
        const MONTH_HEIGHT: usize = 8;
        const MONTH_GAP: &str = "    ";
        const LEGEND_WIDTH: usize = "   Vacation days     Weekends     Holidays".len();

        let calendars: Vec<_> = (1_u8..=12)
            .map(|number| CalendarMonth {
                calendar: self.calendar,
                colors: self.colors,
                year: self.year,
                month: Month::try_from(number).unwrap(),
            })
            .map(|calendar| calendar.to_string())
            .collect();

        let grid_width = self.columns * MONTH_WIDTH + (self.columns - 1) * MONTH_GAP.len();
        writeln!(
            f,
            "{header:=^grid_width$}",
            header = format!(" [ {} ] ", self.year)
        )?;

        for calendar_row in calendars.chunks(self.columns) {
            for line in 0..MONTH_HEIGHT {
                for (index, calendar) in calendar_row.iter().enumerate() {
                    if index > 0 {
                        f.write_str(MONTH_GAP)?;
                    }

                    f.write_str(
                        calendar
                            .lines()
                            .nth(line)
                            .expect("CalendarMonth always renders eight lines"),
                    )?;
                }
                writeln!(f)?
            }
            writeln!(f)?
        }

        write!(
            f,
            "{:width$}{} Vacation days  {} Weekends  {} Holidays",
            "",
            "  ".on_color(self.colors.vacation),
            "  ".on_color(self.colors.weekend),
            "  ".on_color(self.colors.holiday),
            width = grid_width.saturating_sub(LEGEND_WIDTH) / 2
        )
    }
}

/// A calendar month.
struct CalendarMonth<'a> {
    calendar: &'a VacationCalendar,
    colors: &'a CalendarColors,
    year: i32,
    month: Month,
}

impl Display for CalendarMonth<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        const CALENDAR_WIDTH: usize = 21;

        let first_day =
            NaiveDate::from_ymd_opt(self.year, self.month.number_from_month(), 1).unwrap();
        let days_in_month = self.month.num_days(self.year).unwrap() as i32;
        let first_weekday = first_day.weekday().num_days_from_monday() as i32;

        writeln!(
            f,
            "{header:^CALENDAR_WIDTH$}",
            header = format!("{:?} {}", self.month, self.year)
        )?;
        writeln!(f, "Mo Tu We Th Fr Sa Su ")?;

        for week in 0..6 {
            for weekday in 0..7 {
                let day = week * 7 + weekday - first_weekday + 1;

                if !(1..=days_in_month).contains(&day) {
                    write!(f, "   ")?;
                    continue;
                }

                let date =
                    NaiveDate::from_ymd_opt(self.year, self.month.number_from_month(), day as u32)
                        .unwrap();
                let calendar_date = self.calendar.classify(date);

                let color = match calendar_date {
                    CalendarDate::Weekend(..) => Some(self.colors.weekend),
                    CalendarDate::Holiday(..) => Some(self.colors.holiday),
                    _ if self.calendar.is_vacation(&calendar_date) => Some(self.colors.vacation),
                    CalendarDate::HalfHoliday(..) => Some(self.colors.holiday),
                    CalendarDate::Workday(..) => None,
                };

                match color {
                    Some(color) => write!(f, "{:>2} ", day.on_color(color))?,
                    None => write!(f, "{:>2} ", day)?,
                }
            }

            if week < 5 {
                writeln!(f)?
            }
        }

        Ok(())
    }
}

/// The vacation balance: which carried-over days expire, and how many days are left at the end.
impl Display for Balances {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for balance in self.years() {
            if let Some(expired) = balance.expired {
                writeln!(
                    f,
                    "{} of {} carried-over days from {} expire unused on {}.",
                    expired.days.bold().yellow(),
                    balance.carried_in,
                    balance.year - 1,
                    expired.on,
                )?;
            }
        }

        if let Some(last) = self.years().last() {
            write!(
                f,
                "You have {} vacation days left at the end of {}.",
                last.remaining.bold().bright_red(),
                last.year,
            )?;
        }

        Ok(())
    }
}
