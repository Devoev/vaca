use chrono::NaiveDate;

mod planner;
mod vacation_day;

use crate::planner::Planner;

fn main() {
    holidays::init().unwrap();

    let dates = example_vacation_days();
    let planner = Planner::new(dates.into_iter());

    println!(
        "You have {} vacation days left.",
        planner.num_remaining_days()
    );

    println!("");

    let year = planner.year(2025, 4);
    println!("{}", year);
}

fn example_vacation_days() -> Vec<NaiveDate> {
    let mut dates = Vec::new();

    dates.push(NaiveDate::from_ymd_opt(2025, 4, 11).unwrap());

    let start = NaiveDate::from_ymd_opt(2025, 7, 7).unwrap();
    dates.extend(start.iter_days().take(3));

    dates.push(NaiveDate::from_ymd_opt(2025, 7, 18).unwrap());
    dates.push(NaiveDate::from_ymd_opt(2025, 8, 1).unwrap());

    let start = NaiveDate::from_ymd_opt(2025, 9, 8).unwrap();
    dates.extend(start.iter_days().take(10));

    let start = NaiveDate::from_ymd_opt(2025, 11, 24).unwrap();
    dates.extend(start.iter_days().take(17));

    dates
}
