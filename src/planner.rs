use chrono::{Datelike, Month, NaiveDate, Weekday};

use crate::vacation_day::VacationDay;

/// Total number of vacation days per year.
const TOTAL_VACATION_DAYS: usize = 28;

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
    pub fn num_taken_days(&self) -> usize {
        self.vacation_days
            .iter()
            .filter(|day| matches!(day, VacationDay::Workday(..)))
            .count()
    }

    /// Returns the total number of remaining vacation days.
    pub fn num_remaining_days(&self) -> usize {
        TOTAL_VACATION_DAYS - self.num_taken_days()
    }

    pub fn print_month_calendar(&self, year: i32, month: Month) {
        let first_day = NaiveDate::from_ymd_opt(year, month.number_from_month(), 1).unwrap();
        let days_in_month = month.num_days(year).unwrap();

        println!("\nNovember 2025");
        println!("Mo Tu We Th Fr Sa Su");

        for _ in 0..first_day.weekday().num_days_from_monday() {
            print!("   ");
        }

        for day in 1..=days_in_month {
            let date =
                NaiveDate::from_ymd_opt(year, month.number_from_month(), day as u32).unwrap();
            let vac_day = VacationDay::from(date);

            match vac_day {
                VacationDay::Weekend(..) => {
                    print!("\x1b[44m{:>2}\x1b[0m ", day);
                }
                VacationDay::Holiday(..) => {
                    print!("\x1b[43m{:>2}\x1b[0m ", day);
                }
                _ if self.vacation_days.contains(&vac_day) => {
                    print!("\x1b[42m{:>2}\x1b[0m ", day);
                }
                VacationDay::Workday(..) => {
                    print!("{:>2} ", day);
                }
            }

            if date.weekday() == Weekday::Sun {
                println!();
            }
        }

        println!("\n\nVacation days: green, weekends: blue");
    }
}
