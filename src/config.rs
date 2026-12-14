//! Configuration file loading.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, anyhow, bail};
use chrono::NaiveDate;
use directories::ProjectDirs;
use holidays::Country;
use owo_colors::DynColors;
use serde::{Deserialize, Deserializer};

use crate::display::CalendarColors;
use crate::holiday::{Holiday, HolidayRules};

/// Environment variable that overrides the calendar password.
pub const PASSWORD_ENV: &str = "VACA_PASSWORD";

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

/// Where to get the vacation events from.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CalendarConfig {
    /// URL (`http://` or `https://`) or path to an `.ics` file.
    pub source: String,

    /// Events whose title contains this keyword count as vacation.
    pub keyword: String,

    pub username: Option<String>,
    pub password: Option<String>,

    /// Shell command whose first output line is the password.
    pub password_command: Option<String>,
}

/// Which dates count as holidays.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HolidaysConfig {
    /// ISO 3166-1 alpha-2 country code, e.g. `DE`.
    #[serde(deserialize_with = "deserialize_country")]
    pub country: Country,

    #[serde(default = "full_holiday")]
    pub christmas_eve: Holiday,

    #[serde(default = "full_holiday")]
    pub new_years_eve: Holiday,
}

/// How many vacation days are available.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AllowanceConfig {
    /// Vacation days for years not listed in `years`.
    pub default: Option<f64>,

    /// What happens to vacation days left at the end of a year.
    #[serde(default)]
    pub carry_over: CarryOver,

    /// Vacation days per year.
    #[serde(default)]
    pub years: BTreeMap<i32, f64>,
}

/// What happens to vacation days left at the end of a year.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub enum CarryOver {
    /// Left-over days carry over forever.
    #[default]
    Unlimited,

    /// Left-over days are lost at the end of the year.
    Never,

    /// Left-over days must be used by this date (month, day) of the following year.
    Until(u32, u32),
}

impl TryFrom<String> for CarryOver {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        let error = || {
            format!(
                "invalid carry_over `{value}`, expected \"unlimited\", \"none\" or a date like \"03-31\""
            )
        };

        match value.as_str() {
            "unlimited" => Ok(CarryOver::Unlimited),
            "none" => Ok(CarryOver::Never),
            date => {
                let (month, day) = date.split_once('-').ok_or_else(error)?;
                let month = month.parse().map_err(|_| error())?;
                let day = day.parse().map_err(|_| error())?;

                // Use a non-leap year so the deadline exists every year.
                NaiveDate::from_ymd_opt(2001, month, day).ok_or_else(error)?;
                Ok(CarryOver::Until(month, day))
            }
        }
    }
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

    /// Returns the holiday rules described by the config.
    pub fn holiday_rules(&self) -> HolidayRules {
        HolidayRules {
            country: self.holidays.country,
            christmas_eve: self.holidays.christmas_eve,
            new_years_eve: self.holidays.new_years_eve,
        }
    }

    /// Returns the vacation days available in `year`.
    pub fn allowance(&self, year: i32) -> Result<f64> {
        self.allowance
            .years
            .get(&year)
            .copied()
            .or(self.allowance.default)
            .ok_or_else(|| {
                anyhow!(
                    "no vacation allowance for {year}: add it under [allowance.years] or set allowance.default"
                )
            })
    }
}

impl CalendarConfig {
    /// Returns `true` if the source should be downloaded rather than read from disk.
    pub fn is_url(&self) -> bool {
        self.source.starts_with("http://") || self.source.starts_with("https://")
    }

    /// Resolves the password, in order of precedence: the `VACA_PASSWORD` environment variable,
    /// `password_command`, then `password`.
    pub fn resolve_password(&self) -> Result<Option<String>> {
        if let Ok(password) = std::env::var(PASSWORD_ENV) {
            return Ok(Some(password));
        }

        if let Some(command) = &self.password_command {
            let output = if cfg!(windows) {
                Command::new("cmd").args(["/C", command]).output()
            } else {
                Command::new("sh").args(["-c", command]).output()
            }
            .with_context(|| format!("could not run password_command `{command}`"))?;

            if !output.status.success() {
                bail!(
                    "password_command `{command}` failed: {}",
                    String::from_utf8_lossy(&output.stderr).trim()
                );
            }

            let stdout = String::from_utf8(output.stdout)
                .context("password_command printed invalid UTF-8")?;
            return Ok(Some(stdout.lines().next().unwrap_or_default().to_string()));
        }

        Ok(self.password.clone())
    }
}

fn full_holiday() -> Holiday {
    Holiday::Full
}

fn deserialize_country<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Country, D::Error> {
    let code = String::deserialize(deserializer)?;
    code.to_uppercase().parse().map_err(|_| {
        serde::de::Error::custom(format!("unknown or unsupported country code `{code}`"))
    })
}

/// Parses a color name like `"green"` or `"bright blue"`, or a hex color like `"#ff8800"`.
pub fn deserialize_color<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<DynColors, D::Error> {
    let color = String::deserialize(deserializer)?;
    color
        .parse()
        .map_err(|_| serde::de::Error::custom(format!("invalid color `{color}`")))
}
