//! Command line arguments.

use std::ops::RangeInclusive;
use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use clap::Parser;

use crate::config::Config;

/// Vacation planner that computes how many vacation days you have left.
///
/// --from and --to only choose which calendars are shown. The remaining days are always
/// computed over all years in the config.
#[derive(Debug, Parser)]
#[command(version, about)]
pub struct Cli {
    /// Path to the config file [default: ~/.config/vaca/config.toml]
    #[arg(short, long, value_name = "PATH")]
    pub config: Option<PathBuf>,

    /// First year to show [default: the current year, or --to if earlier]
    #[arg(long, value_name = "YEAR")]
    pub from: Option<i32>,

    /// Last year to show [default: the current year, or --from if later]
    #[arg(long, value_name = "YEAR")]
    pub to: Option<i32>,

    /// Number of months per row in the calendar
    #[arg(long, value_name = "N", default_value_t = 4, value_parser = clap::value_parser!(u8).range(1..=12))]
    pub columns: u8,

    /// Only print the remaining vacation days, without calendars
    #[arg(short, long)]
    pub summary: bool,
}

impl Cli {
    /// Returns the `--config` path, or the default config location.
    pub fn config_path(&self) -> Result<PathBuf> {
        match &self.config {
            Some(path) => Ok(path.clone()),
            None => Config::default_path().context("could not determine the config directory"),
        }
    }

    /// Returns the years whose calendar is shown, from `--from` to `--to`.
    ///
    /// Each bound defaults to the `current_year`, moved as needed to keep the range non-empty:
    /// `--from 2030` shows only 2030, `--to 2024` shows only 2024.
    pub fn displayed_years(&self, current_year: i32) -> Result<RangeInclusive<i32>> {
        let from = self
            .from
            .unwrap_or_else(|| current_year.min(self.to.unwrap_or(current_year)));
        let to = self.to.unwrap_or_else(|| current_year.max(from));
        if from > to {
            bail!("--from ({from}) must not be after --to ({to})");
        }

        Ok(from..=to)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Resolves the displayed years for the given arguments and current year 2026.
    fn years(args: &[&str]) -> Result<RangeInclusive<i32>> {
        let cli = Cli::try_parse_from(["vaca"].iter().chain(args)).unwrap();
        cli.displayed_years(2026)
    }

    #[test]
    fn shows_current_year_by_default() {
        assert_eq!(years(&[]).unwrap(), 2026..=2026);
    }

    #[test]
    fn explicit_range_is_shown_completely() {
        assert_eq!(
            years(&["--from", "2024", "--to", "2025"]).unwrap(),
            2024..=2025
        );
    }

    #[test]
    fn only_from_extends_to_current_year() {
        assert_eq!(years(&["--from", "2024"]).unwrap(), 2024..=2026);
    }

    #[test]
    fn only_from_in_future_shows_that_year() {
        assert_eq!(years(&["--from", "2030"]).unwrap(), 2030..=2030);
    }

    #[test]
    fn only_to_starts_at_current_year() {
        assert_eq!(years(&["--to", "2028"]).unwrap(), 2026..=2028);
    }

    #[test]
    fn only_to_in_past_shows_that_year() {
        assert_eq!(years(&["--to", "2024"]).unwrap(), 2024..=2024);
    }

    #[test]
    fn from_after_to_is_an_error() {
        let error = years(&["--from", "2027", "--to", "2025"]).unwrap_err();
        assert_eq!(
            error.to_string(),
            "--from (2027) must not be after --to (2025)"
        );
    }
}
