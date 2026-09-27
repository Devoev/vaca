use std::error::Error;

use chrono::NaiveDate;
use icalendar::{Calendar, Component};
use owo_colors::OwoColorize;
use reqwest::Client;
use tokio;

mod display;
mod planner;
mod vacation_day;

use crate::planner::Planner;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    holidays::init().unwrap();

    // let planner = example_planner();
    let planner = planner_from_ics().await?;

    println!("{}", planner.year(2025, 4));
    println!("");
    println!("{}", planner.year(2026, 4));
    println!("");
    println!(
        "You have {} vacation days left.",
        planner.num_remaining_days().bold().bright_red(),
    );

    Ok(())
}

async fn planner_from_ics() -> Result<Planner, Box<dyn Error>> {
    // Get credentials from environment variables
    dotenvy::dotenv()?;
    let url = std::env::var("CAL_URL")?;
    let username = std::env::var("CAL_USERNAME")?;
    let password = std::env::var("CAL_PASSWORD")?;

    // Fetch the calendar data and parse
    let client = Client::new();
    let response = client
        .get(url)
        .basic_auth(username, Some(password))
        .send()
        .await?;

    if !response.status().is_success() {
        panic!("Request failed with status: {}", response.status());
    }

    let respone_text = response.text().await?;
    let calendar: Calendar = respone_text.parse()?;

    // Collect vacation dates
    let mut dates = Vec::new();
    for event in calendar
        .events()
        .filter(|event| event.get_summary().unwrap().contains("Urlaub"))
    {
        let start = event.get_start().unwrap().date_naive();
        let end = event.get_end().unwrap().date_naive();
        let num_days = (end - start).num_days();
        dates.extend(start.iter_days().take(num_days as usize));
    }

    // Construct planner
    Ok(Planner::new(dates.into_iter(), 2025..=2026, &[28, 30]))
}

fn example_planner() -> Planner {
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

    // Construct planner
    Planner::new(dates.into_iter(), 2025..=2026, &[28, 30])
}
