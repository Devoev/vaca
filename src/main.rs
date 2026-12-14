use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result, bail};
use chrono::{Datelike, Local, NaiveDate};
use clap::Parser;
use owo_colors::OwoColorize;

mod cal_date;
mod cli;
mod config;
mod display;
mod holiday;
mod planner;
mod source;

use crate::cli::Cli;
use crate::config::Config;
use crate::planner::Planner;

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    // Load config
    let config_path = match cli.config {
        Some(path) => path,
        None => Config::default_path().context("could not determine the config directory")?,
    };
    if !config_path.exists() {
        bail!(
            "config file {} not found, see the README for an example",
            config_path.display()
        );
    }
    let config = Config::load(&config_path)?;

    // Determine the years to compute
    let current_year = Local::now().year();
    let configured_years = &config.allowance.years;
    let from = cli
        .from
        .or(configured_years.keys().next().copied())
        .unwrap_or(current_year);
    let to = cli.to.unwrap_or_else(|| {
        let last_configured = configured_years.keys().last().copied();
        last_configured
            .unwrap_or(current_year)
            .max(current_year)
            .max(from)
    });
    if from > to {
        bail!("--from ({from}) must not be after --to ({to})");
    }

    // Without an explicit range, only show the current year (but still compute the full range)
    let displayed_years = if cli.from.is_some() || cli.to.is_some() {
        from..=to
    } else {
        let year = current_year.clamp(from, to);
        year..=year
    };

    let allowance = (from..=to)
        .map(|year| Ok((year, config.allowance(year)?)))
        .collect::<Result<BTreeMap<_, _>>>()?;

    // Load holidays
    let rules = config.holiday_rules();
    holidays::Builder::new()
        .countries(&[rules.country])
        .years(from..to + 1)
        .init()
        .context("could not load holiday data")?;
    for year in from..=to {
        let first = NaiveDate::from_ymd_opt(year, 1, 1).unwrap();
        if holidays::contains(rules.country, first).is_err() {
            eprintln!("Warning: no holiday data for {year}, public holidays will not be shown");
        }
    }

    // Load vacation dates
    let base_dir = config_path.parent().unwrap_or(Path::new("."));
    let dates = source::load_vacation_dates(&config.calendar, base_dir).await?;

    let planner = Planner::new(
        dates,
        rules,
        from..=to,
        allowance,
        config.allowance.carry_over,
    );

    // Print output
    if !cli.summary {
        for year in displayed_years {
            println!("{}", planner.year(year, cli.columns.into(), config.colors));
            println!();
        }
    }

    let summaries = planner.summaries();
    for summary in &summaries {
        if let Some(expiry) = summary.expiry
            && summary.expired > 0.0
        {
            println!(
                "{} of {} carried-over days from {} expire unused on {}.",
                summary.expired.bold().yellow(),
                summary.carried_in,
                summary.year - 1,
                expiry,
            );
        }
    }

    let remaining = summaries.last().map_or(0.0, |summary| summary.remaining);
    println!(
        "You have {} vacation days left at the end of {to}.",
        remaining.bold().bright_red(),
    );

    Ok(())
}
