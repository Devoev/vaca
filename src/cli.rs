//! Command line arguments.

use std::path::PathBuf;

use clap::Parser;

/// Vacation planner that computes how many vacation days you have left.
///
/// Without --from or --to, only the current year's calendar is shown. The remaining days are
/// always computed over the whole range.
#[derive(Debug, Parser)]
#[command(version, about)]
pub struct Cli {
    /// Path to the config file [default: ~/.config/vaca/config.toml]
    #[arg(short, long, value_name = "PATH")]
    pub config: Option<PathBuf>,

    /// First year to show and compute [default: earliest year in allowance.years, or the current year]
    #[arg(long, value_name = "YEAR")]
    pub from: Option<i32>,

    /// Last year to show and compute [default: the later of the current year and the latest year in allowance.years]
    #[arg(long, value_name = "YEAR")]
    pub to: Option<i32>,

    /// Number of months per row in the calendar
    #[arg(long, value_name = "N", default_value_t = 4, value_parser = clap::value_parser!(u8).range(1..=12))]
    pub columns: u8,

    /// Only print the remaining vacation days, without calendars
    #[arg(short, long)]
    pub summary: bool,
}
