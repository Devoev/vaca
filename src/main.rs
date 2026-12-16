use std::path::Path;

use anyhow::Result;
use chrono::{Datelike, Local};
use clap::Parser;

mod balance;
mod calendar;
mod cli;
mod config;
mod day;
mod display;
mod source;

use crate::balance::Balances;
use crate::calendar::VacationCalendar;
use crate::cli::Cli;
use crate::config::Config;
use crate::display::CalendarYear;

#[tokio::main]
async fn main() -> Result<()> {
    // Parse CLI and config
    let cli = Cli::parse();
    let config_path = cli.config_path()?;
    let config_dir = config_path.parent().unwrap_or(Path::new("."));
    let Config {
        calendar,
        holidays,
        allowance,
        colors,
    } = Config::load(&config_path)?;

    // Compute years for balance,
    let current_year = Local::now().year();
    let balance_years = allowance.balance_years(current_year);
    let displayed_years = cli.displayed_years(current_year)?;

    // Holiday data is needed both for the balance and for every calendar shown.
    let holiday_years = *balance_years.start().min(displayed_years.start())
        ..*balance_years.end().max(displayed_years.end()) + 1;

    // Load calendar and compute balances
    let vacations = VacationCalendar::load(calendar, config_dir, holidays, holiday_years).await?;
    let balances = Balances::new(&vacations, &allowance, balance_years)?;

    // Print out
    if !cli.summary {
        let columns = cli.columns.into();
        for year in displayed_years {
            println!("{}", CalendarYear::new(&vacations, &colors, year, columns));
            println!();
        }
    }
    println!("{balances}");

    Ok(())
}
