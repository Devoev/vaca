use chrono::NaiveDate;
use owo_colors::OwoColorize;

mod planner;
mod vacation_day;

use crate::planner::Planner;

fn main() {
    holidays::init().unwrap();

    let dates = example_vacation_days();
    let planner = Planner::new(dates.into_iter());

    println!("{}", planner.year(2025, 4));
    println!("");
    println!("{}", planner.year(2026, 4));
    println!("");

    let remaining_2025 = planner.num_remaining_days(2025, 28);
    let remaining_2026 = planner.num_remaining_days(2026, 30 + remaining_2025);
    println!(
        "You had {} vacation days left in 2025 and have {} vacation days left in 2026.",
        remaining_2025.bold().bright_red(),
        remaining_2026.bold().bright_red(),
    );
}

fn example_vacation_days() -> Vec<NaiveDate> {
    let mut dates = Vec::new();

    // 2025
    dates.push(NaiveDate::from_ymd_opt(2025, 5, 2).unwrap());

    let start = NaiveDate::from_ymd_opt(2025, 10, 15).unwrap();
    dates.extend(start.iter_days().take(3));

    dates.push(NaiveDate::from_ymd_opt(2025, 10, 22).unwrap());
    dates.push(NaiveDate::from_ymd_opt(2025, 10, 31).unwrap());

    let start = NaiveDate::from_ymd_opt(2025, 11, 12).unwrap();
    dates.extend(start.iter_days().take(10));

    let start = NaiveDate::from_ymd_opt(2025, 12, 22).unwrap();
    dates.extend(start.iter_days().take(17));

    // 2026
    dates.push(NaiveDate::from_ymd_opt(2026, 5, 15).unwrap());

    let start = NaiveDate::from_ymd_opt(2026, 6, 19).unwrap();
    dates.extend(start.iter_days().take(3));

    dates.push(NaiveDate::from_ymd_opt(2026, 8, 28).unwrap());

    let start = NaiveDate::from_ymd_opt(2026, 9, 16).unwrap();
    dates.extend(start.iter_days().take(10));

    let start = NaiveDate::from_ymd_opt(2026, 10, 15).unwrap();
    dates.extend(start.iter_days().take(7));

    dates
}
