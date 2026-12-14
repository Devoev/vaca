//! Configuration file loading.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use directories::ProjectDirs;
use serde::Deserialize;

mod allowance;
mod calendar;
mod colors;
mod holidays;

pub use allowance::{AllowanceConfig, CarryOver};
pub use calendar::CalendarConfig;
pub use colors::CalendarColors;
pub use holidays::HolidaysConfig;

/// Contents of the config file.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub calendar: CalendarConfig,
    pub holidays: HolidaysConfig,
    pub allowance: AllowanceConfig,
    #[serde(default)]
    pub colors: CalendarColors,
}

impl Config {
    /// Default location of the config file, e.g. `~/.config/vaca/config.toml` on Linux.
    pub fn default_path() -> Option<PathBuf> {
        ProjectDirs::from("", "", "vaca").map(|dirs| dirs.config_dir().join("config.toml"))
    }

    /// Reads and parses the config file at `path`.
    pub fn load(path: &Path) -> Result<Self> {
        let text = fs::read_to_string(path)
            .with_context(|| format!("could not read config file {}", path.display()))?;
        toml::from_str(&text).with_context(|| format!("invalid config file {}", path.display()))
    }
}
