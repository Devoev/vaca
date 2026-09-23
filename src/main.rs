mod vacation_day;

use chrono::NaiveDate;

use crate::vacation_day::VacationDay;

/// Total number of vacation days per year.
const TOTAL_VACATION_DAYS: usize = 28;

fn main() {
    holidays::init().unwrap();

    let dates = example_vacation_days();
    let vacation_days = dates.into_iter().map(|date| VacationDay::from(date));
    let taken_days = vacation_days
        .filter(|day| matches!(day, VacationDay::Workday(..)))
        .count();

    println!(
        "You have {} vacation days left.",
        TOTAL_VACATION_DAYS - taken_days
    );
}

fn example_vacation_days() -> Vec<NaiveDate> {
    let mut dates = Vec::new();

    dates.push(NaiveDate::from_ymd_opt(2025, 5, 2).unwrap());

    let start = NaiveDate::from_ymd_opt(2025, 10, 15).unwrap();
    dates.extend(start.iter_days().take(3));

    dates.push(NaiveDate::from_ymd_opt(2025, 10, 22).unwrap());
    dates.push(NaiveDate::from_ymd_opt(2025, 10, 31).unwrap());

    let start = NaiveDate::from_ymd_opt(2025, 11, 12).unwrap();
    dates.extend(start.iter_days().take(10));

    let start = NaiveDate::from_ymd_opt(2025, 12, 22).unwrap();
    dates.extend(start.iter_days().take(17));

    dates
}
