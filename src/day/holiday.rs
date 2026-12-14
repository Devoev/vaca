//! [`Holiday`], how much of a special date is a day off.

use serde::Deserialize;

/// Either a full, half or no holiday.
///
/// Special dates such as Christmas Eve can be a half holiday.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Holiday {
    /// Full day off, taking it off costs no vacation.
    Full,

    /// Half day off, taking it off costs half a vacation day.
    Half,

    /// No holiday, unless the country has a public holiday on that date.
    None,
}
