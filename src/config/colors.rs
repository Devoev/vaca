//! The `[colors]` section: colors used in the calendar output.

use owo_colors::{AnsiColors, DynColors};
use serde::{Deserialize, Deserializer};

/// Colors to use for each type of vacation day.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CalendarColors {
    #[serde(deserialize_with = "deserialize_color")]
    pub vacation: DynColors,
    #[serde(deserialize_with = "deserialize_color")]
    pub weekend: DynColors,
    #[serde(deserialize_with = "deserialize_color")]
    pub holiday: DynColors,
}

impl Default for CalendarColors {
    fn default() -> Self {
        Self {
            vacation: DynColors::Ansi(AnsiColors::Green),
            weekend: DynColors::Ansi(AnsiColors::Blue),
            holiday: DynColors::Ansi(AnsiColors::Yellow),
        }
    }
}

/// Parses a color name like `"green"` or `"bright blue"`, or a hex color like `"#ff8800"`.
fn deserialize_color<'de, D: Deserializer<'de>>(deserializer: D) -> Result<DynColors, D::Error> {
    let color = String::deserialize(deserializer)?;
    color
        .parse()
        .map_err(|_| serde::de::Error::custom(format!("invalid color `{color}`")))
}
