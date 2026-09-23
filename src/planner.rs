use std::fmt::{self, Display};

use chrono::{Datelike, Month, NaiveDate};
use owo_colors::OwoColorize;

use crate::vacation_day::VacationDay;

/// Vacation planner.
pub struct Planner {
    vacation_days: Vec<VacationDay>,
}

impl Planner {
    /// Constructs a new vacation planner from a given iterator of dates for vacation.
    pub fn new(dates: impl Iterator<Item = NaiveDate>) -> Self {
        Planner {
            vacation_days: dates.map(VacationDay::from).collect(),
        }
    }

    /// Returns the total number of days used for vacation.
    pub fn num_taken_days(&self, year: i32) -> usize {
        self.vacation_days
            .iter()
            .filter(|day| matches!(day, VacationDay::Workday(date) if date.year() == year))
            .count()
    }

    /// Returns the total number of remaining vacation days.
    pub fn num_remaining_days(&self, year: i32, total_days_year: usize) -> usize {
        total_days_year - self.num_taken_days(year)
    }

    /// Returns a [`CalendarYear`] for the given `year` and `columns` months per row.
    pub fn year(&self, year: i32, columns: usize) -> CalendarYear<'_> {
        CalendarYear {
            planner: self,
            year,
            columns,
        }
    }
}

/// A calendar month.
struct CalendarMonth<'a> {
    planner: &'a Planner,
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
                let vacation_day = VacationDay::from(date);

                match vacation_day {
                    VacationDay::Weekend(..) => write!(f, "{:>2} ", day.on_blue())?,
                    VacationDay::Holiday(..) => write!(f, "{:>2} ", day.on_yellow())?,
                    _ if self.planner.vacation_days.contains(&vacation_day) => {
                        write!(f, "{:>2} ", day.on_green())?;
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

/// A calendar year displayed in a grid of months, with `columns` months per row.
pub struct CalendarYear<'a> {
    planner: &'a Planner,
    year: i32,
    columns: usize,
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
            "  ".on_green(),
            "  ".on_blue(),
            "  ".on_yellow(),
            width = grid_width.saturating_sub(LEGEND_WIDTH) / 2
        )
    }
}
