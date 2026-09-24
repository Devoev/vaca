//! Structs for displaying the calendar.

use core::fmt;
use std::fmt::Display;

use chrono::{Datelike, Month, NaiveDate};
use owo_colors::{AnsiColors, DynColors, OwoColorize};

use crate::planner::Planner;
use crate::vacation_day::VacationDay;

/// Colors to use for each type of vacation day.
#[derive(Debug, Clone, Copy)]
pub struct CalendarColors {
    pub vacation: DynColors,
    pub weekend: DynColors,
    pub holiday: DynColors,
}

impl Default for CalendarColors {
    fn default() -> Self {
        Self {
            vacation: DynColors::Ansi(AnsiColors::Green),
            weekend: DynColors::Ansi(AnsiColors::Blue),
            holiday: DynColors::Ansi(AnsiColors::Yellow),
        }
    }
}

/// A calendar year displayed in a grid of months, with `columns` months per row.
pub struct CalendarYear<'a> {
    /// Planner that owns this calendar year.
    pub planner: &'a Planner,

    /// The year to display.
    pub year: i32,

    /// Number of columns to display in the calendar.
    pub columns: usize,

    /// Colors to use for each type of vacation day.
    pub colors: CalendarColors,
}

impl Display for CalendarYear<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        const MONTH_WIDTH: usize = 21;
        const MONTH_HEIGHT: usize = 8;
        const MONTH_GAP: &str = "    ";
        const LEGEND_WIDTH: usize = "   Vacation days     Weekends     Holidays".len();

        let calendars: Vec<_> = (1_u8..=12)
            .map(|number| CalendarMonth {
                planner: self.planner,
                year: self.year,
                month: Month::try_from(number).unwrap(),
                colors: self.colors,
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
                writeln!(f, "")?
            }
            writeln!(f, "")?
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
    pub planner: &'a Planner,
    pub year: i32,
    pub month: Month,
    pub colors: CalendarColors,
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
                let vacation_day = VacationDay::from(date);

                match vacation_day {
                    VacationDay::Weekend(..) => {
                        write!(f, "{:>2} ", day.on_color(self.colors.weekend))?
                    }
                    VacationDay::Holiday(..) => {
                        write!(f, "{:>2} ", day.on_color(self.colors.holiday))?
                    }
                    _ if self.planner.is_vacation(&vacation_day) => {
                        write!(f, "{:>2} ", day.on_color(self.colors.vacation))?;
                    }
                    VacationDay::Workday(..) => write!(f, "{:>2} ", day)?,
                }
            }

            if week < 5 {
                writeln!(f, "")?
            }
        }

        Ok(())
    }
}
