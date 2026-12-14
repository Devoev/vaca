//! [`Days`], a number of vacation days in half-day steps.

use std::fmt::{self, Display};
use std::iter::Sum;
use std::ops::{Add, Sub};

use serde::de::Error;
use serde::{Deserialize, Deserializer};

/// A number of vacation days, in half-day steps. Can be negative (an overdrawn balance).
///
/// Stored as a count of half days, so arithmetic is exact and only multiples of 0.5 can exist.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Days(i32);

impl Days {
    /// Zero days.
    pub const ZERO: Days = Days(0);

    /// Half day.
    pub const HALF: Days = Days(1);

    /// One day.
    pub const ONE: Days = Days(2);

    /// Smallest representable value.
    pub const MIN: Days = Days(i32::MIN);

    /// Largest representable value.
    pub const MAX: Days = Days(i32::MAX);
}

/// Error returned when an `f64` cannot be converted to [`Days`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DaysError {
    /// The value is NaN or infinite.
    NotFinite(f64),

    /// The value is not a multiple of 0.5.
    NotHalfDays(f64),

    /// The value is outside [`Days::MIN`]..=[`Days::MAX`].
    OutOfRange(f64),
}

impl Display for DaysError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DaysError::NotFinite(days) => {
                write!(f, "vacation days must be a finite number, got {days}")
            }
            DaysError::NotHalfDays(days) => {
                write!(f, "vacation days must be a multiple of 0.5, got {days}")
            }
            DaysError::OutOfRange(days) => write!(
                f,
                "vacation days must be between {} and {}, got {days}",
                Days::MIN,
                Days::MAX
            ),
        }
    }
}

impl std::error::Error for DaysError {}

impl TryFrom<f64> for Days {
    type Error = DaysError;

    fn try_from(days: f64) -> Result<Days, DaysError> {
        if !days.is_finite() {
            return Err(DaysError::NotFinite(days));
        }
        let halves = days * 2.0;
        if halves.fract() != 0.0 {
            return Err(DaysError::NotHalfDays(days));
        }
        // `as` would silently clamp out-of-range values, so check first. Both bounds are
        // exactly representable as f64.
        if !(f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&halves) {
            return Err(DaysError::OutOfRange(days));
        }
        Ok(Days(halves as i32))
    }
}

impl Add for Days {
    type Output = Days;

    fn add(self, rhs: Days) -> Days {
        Days(self.0 + rhs.0)
    }
}

impl Sub for Days {
    type Output = Days;

    fn sub(self, rhs: Days) -> Days {
        Days(self.0 - rhs.0)
    }
}

impl Sum for Days {
    fn sum<I: Iterator<Item = Days>>(iter: I) -> Days {
        iter.fold(Days::ZERO, Add::add)
    }
}

/// Formats as `24`, `24.5` or `-0.5`. Width and alignment flags are respected.
impl Display for Days {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.0 < 0 { "-" } else { "" };
        let halves = self.0.unsigned_abs();
        let text = if halves.is_multiple_of(2) {
            format!("{sign}{}", halves / 2)
        } else {
            format!("{sign}{}.5", halves / 2)
        };
        f.pad(&text)
    }
}

/// Accepts integers and floats, e.g. `25` or `24.5`, and rejects anything that
/// [`Days::try_from`] rejects.
impl<'de> Deserialize<'de> for Days {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Days, D::Error> {
        let days = f64::deserialize(deserializer)?;
        Days::try_from(days).map_err(D::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display() {
        assert_eq!(Days(0).to_string(), "0");
        assert_eq!(Days(48).to_string(), "24");
        assert_eq!(Days(49).to_string(), "24.5");
        assert_eq!(Days(-1).to_string(), "-0.5");
        assert_eq!(Days(-3).to_string(), "-1.5");
        assert_eq!(format!("{:>5}", Days(3)), "  1.5");
    }

    #[test]
    fn try_from_f64() {
        assert_eq!(Days::try_from(25.0), Ok(Days(50)));
        assert_eq!(Days::try_from(24.5), Ok(Days(49)));
        assert_eq!(Days::try_from(-0.5), Ok(Days(-1)));
        assert_eq!(Days::try_from(25.3), Err(DaysError::NotHalfDays(25.3)));
        assert!(matches!(
            Days::try_from(f64::NAN),
            Err(DaysError::NotFinite(_))
        ));
        assert_eq!(
            Days::try_from(f64::INFINITY),
            Err(DaysError::NotFinite(f64::INFINITY))
        );
        assert_eq!(Days::try_from(1e12), Err(DaysError::OutOfRange(1e12)));

        // Exactly at the limits.
        assert_eq!(Days::try_from(1073741823.5), Ok(Days::MAX));
        assert_eq!(Days::try_from(-1073741824.0), Ok(Days::MIN));
        assert!(Days::try_from(1073741824.0).is_err());
    }

    #[test]
    fn error_messages() {
        assert_eq!(
            DaysError::NotHalfDays(25.3).to_string(),
            "vacation days must be a multiple of 0.5, got 25.3"
        );
        assert_eq!(
            DaysError::OutOfRange(1e12).to_string(),
            "vacation days must be between -1073741824 and 1073741823.5, got 1000000000000"
        );
    }

    #[test]
    fn arithmetic() {
        let total: Days = [Days::ONE, Days::HALF, Days::ONE].into_iter().sum();
        assert_eq!(total, Days(5));
        assert_eq!(Days::ONE - Days::HALF, Days::HALF);
        assert!(Days::ZERO - Days::HALF < Days::ZERO);
    }

    #[test]
    fn deserialize() {
        #[derive(Deserialize)]
        struct Config {
            days: Days,
        }
        let parse = |s: &str| toml::from_str::<Config>(s).map(|c| c.days);

        assert_eq!(parse("days = 25").unwrap(), Days(50));
        assert_eq!(parse("days = 24.5").unwrap(), Days(49));
        assert!(parse("days = 25.3").is_err());
        assert!(parse("days = nan").is_err());
    }
}
