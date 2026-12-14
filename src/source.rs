//! Loading vacation dates from an `.ics` calendar.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use chrono::{Days, NaiveDate};
use icalendar::{Calendar, Component, DatePerhapsTime};
use reqwest::Client;

use crate::config::CalendarConfig;

/// Loads all vacation dates from the calendar described by `config`.
///
/// Relative file paths are resolved against `base_dir`.
pub async fn load_vacation_dates(
    config: &CalendarConfig,
    base_dir: &Path,
) -> Result<BTreeSet<NaiveDate>> {
    let text = if config.is_url() {
        fetch(config).await?
    } else {
        let path = base_dir.join(&config.source);
        fs::read_to_string(&path)
            .with_context(|| format!("could not read calendar file {}", path.display()))?
    };

    let calendar: Calendar = text
        .parse()
        .map_err(anyhow::Error::msg)
        .context("could not parse calendar")?;

    Ok(vacation_dates(&calendar, &config.keyword))
}

/// Downloads the calendar, using basic auth if a username is configured.
async fn fetch(config: &CalendarConfig) -> Result<String> {
    let password = config.resolve_password()?;
    let mut request = Client::new().get(&config.source);

    match (&config.username, password) {
        (Some(username), password) => request = request.basic_auth(username, password),
        (None, Some(_)) => bail!("a calendar password is set, but no username"),
        (None, None) => {}
    }

    let response = request
        .send()
        .await
        .with_context(|| format!("could not download calendar from {}", config.source))?;

    if !response.status().is_success() {
        bail!(
            "downloading the calendar failed with status {}",
            response.status()
        );
    }

    Ok(response.text().await?)
}

/// Collects the dates of all events whose title contains `keyword`.
fn vacation_dates(calendar: &Calendar, keyword: &str) -> BTreeSet<NaiveDate> {
    let mut dates = BTreeSet::new();

    for event in calendar.events() {
        if !event
            .get_summary()
            .is_some_and(|summary| summary.contains(keyword))
        {
            continue;
        }
        let Some(start) = event.get_start() else {
            continue;
        };
        let start = start.date_naive();

        // All-day events end on the day after the last day, timed events on the last day itself.
        let end = match event.get_end() {
            Some(DatePerhapsTime::Date(end)) => end,
            Some(end) => end.date_naive() + Days::new(1),
            None => start + Days::new(1),
        };

        // Always count the start day, even for events that end where they start.
        dates.insert(start);
        dates.extend(start.iter_days().take_while(|date| *date < end));
    }

    dates
}
