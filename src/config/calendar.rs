//! The `[calendar]` section: where to get the vacation events from.

use serde::Deserialize;

/// Environment variable that overrides the calendar password.
pub const PASSWORD_ENV: &str = "VACA_PASSWORD";

/// Where to get the vacation events from.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CalendarConfig {
    /// URL (`http://` or `https://`) or path to an `.ics` file.
    pub source: String,

    /// Events whose title contains this keyword count as vacation.
    pub keyword: String,

    /// Optional username for auth.
    pub username: Option<String>,

    /// Optional password for auth.
    pub password: Option<String>,
}

impl CalendarConfig {
    /// Returns `true` if the source should be downloaded rather than read from disk.
    pub fn is_url(&self) -> bool {
        self.source.starts_with("http://") || self.source.starts_with("https://")
    }

    /// Resolves the password for authentication.
    ///
    /// # Returns
    /// Returns the `VACA_PASSWORD` environment variable if set,
    /// otherwise `password`.
    pub fn resolve_password(&self) -> Option<String> {
        std::env::var(PASSWORD_ENV)
            .ok()
            .or_else(|| self.password.clone())
    }
}
