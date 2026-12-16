//! Configuration file loading.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use directories::ProjectDirs;
use serde::Deserialize;

mod allowance;
mod calendar;
mod colors;
mod holidays;

pub use allowance::AllowanceConfig;
#[cfg(test)]
pub use allowance::CarryOver;
pub use calendar::CalendarConfig;
pub use colors::CalendarColors;
pub use holidays::HolidayRules;

/// Contents of the config file.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub calendar: CalendarConfig,
    pub holidays: HolidayRules,
    pub allowance: AllowanceConfig,
    #[serde(default)]
    pub colors: CalendarColors,
}

impl Config {
    /// Default location of the config file, e.g. `~/.config/vaca/config.toml` on Linux.
    pub fn default_path() -> Option<PathBuf> {
        ProjectDirs::from("", "", "vaca").map(|dirs| dirs.config_dir().join("config.toml"))
    }

    /// Reads and parses the config file at `path`. Fails if it does not exist.
    pub fn load(path: &Path) -> Result<Self> {
        if !path.exists() {
            bail!(
                "config file {} not found, see the README for an example",
                path.display()
            );
        }
        let text = fs::read_to_string(path)
            .with_context(|| format!("could not read config file {}", path.display()))?;
        toml::from_str(&text).with_context(|| format!("invalid config file {}", path.display()))
    }
}
