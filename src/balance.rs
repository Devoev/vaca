//! Vacation balance per year: how many days are left, carried over and expired.

use std::ops::RangeInclusive;

use anyhow::Result;
use chrono::NaiveDate;

use crate::calendar::VacationCalendar;
use crate::config::AllowanceConfig;
use crate::day::Days;

/// Vacation balance of a single year.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct YearBalance {
    /// Year of the balance.
    pub year: i32,

    /// Days carried over from the previous year (negative if it was overdrawn).
    pub carried_in: Days,

    /// Carried-over days that expired unused, or `None` if none did.
    pub expired: Option<Expired>,

    /// Days left at the end of the year.
    pub remaining: Days,
}

/// Carried-over days that expired unused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Expired {
    /// Number of expired days, always positive.
    pub days: Days,

    /// The date on which they expired.
    pub on: NaiveDate,
}

impl YearBalance {
    /// Computes the balance of `year`, starting with `carried_in` days from the previous year.
    ///
    /// Carried-over days are used before the days of `year`. Fails if `allowance` has no entry
    /// for `year`.
    pub fn new(
        year: i32,
        carried_in: Days,
        calendar: &VacationCalendar,
        allowance: &AllowanceConfig,
    ) -> Result<Self> {
        let first = NaiveDate::from_ymd_opt(year, 1, 1).unwrap();
        let last = NaiveDate::from_ymd_opt(year, 12, 31).unwrap();

        // Compute expired dates
        let expired = allowance
            .carry_over
            .expiry_date(year)
            .map(|on| {
                let used_before_expiry = if on < first {
                    Days::ZERO
                } else {
                    calendar.taken(first, on)
                };
                let days = carried_in - used_before_expiry;
                Expired { days, on }
            })
            .filter(|expired| expired.days > Days::ZERO);
        let expired_days = expired.map_or(Days::ZERO, |expired| expired.days);

        // Compute remaining days
        let remaining =
            allowance.for_year(year)? + carried_in - expired_days - calendar.taken(first, last);

        Ok(YearBalance {
            year,
            carried_in,
            expired,
            remaining,
        })
    }
}

/// The vacation balance of consecutive years, ordered by year.
#[derive(Debug)]
pub struct Balances {
    years: Vec<YearBalance>,
}

impl Balances {
    /// Computes the balance of every year in `years`.
    ///
    /// The first year starts with nothing carried over; each following year starts with the
    /// remaining days of the year before. Fails if `allowance` has no entry for one of the years.
    pub fn new(
        calendar: &VacationCalendar,
        allowance: &AllowanceConfig,
        years: RangeInclusive<i32>,
    ) -> Result<Self> {
        let mut balances = Vec::new();
        let mut carried_in = Days::ZERO;

        for year in years {
            let balance = YearBalance::new(year, carried_in, calendar, allowance)?;
            carried_in = balance.remaining;
            balances.push(balance);
        }

        Ok(Balances { years: balances })
    }

    /// Returns the balance of each year, ordered by year.
    pub fn years(&self) -> &[YearBalance] {
        &self.years
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use holidays::Country;

    use super::*;
    use crate::config::{CarryOver, HolidayRules};
    use crate::day::Holiday;

    fn days(days: f64) -> Days {
        Days::try_from(days).unwrap()
    }

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    /// A calendar with the given vacation dates. Public holidays are not loaded, so only
    /// weekends and the special dates count as days off.
    fn calendar(dates: &[NaiveDate]) -> VacationCalendar {
        let rules = HolidayRules {
            country: Country::DE,
            christmas_eve: Holiday::Half,
            new_years_eve: Holiday::Full,
        };
        VacationCalendar::new(dates.iter().copied(), rules)
    }

    /// Computes the balances and returns them per year.
    fn balances(
        calendar: &VacationCalendar,
        allowance: &AllowanceConfig,
        years: RangeInclusive<i32>,
    ) -> Result<Vec<YearBalance>> {
        Balances::new(calendar, allowance, years).map(|balances| balances.years().to_vec())
    }

    fn allowance(per_year: f64, carry_over: CarryOver) -> AllowanceConfig {
        AllowanceConfig {
            default: Some(days(per_year)),
            carry_over,
            years: BTreeMap::new(),
        }
    }

    #[test]
    fn counts_workdays_half_holidays_and_skips_weekends() {
        // Mon 2025-01-06 (workday), Sat 2025-01-11 (weekend), Wed 2025-12-24 (half holiday).
        let calendar = calendar(&[date(2025, 1, 6), date(2025, 1, 11), date(2025, 12, 24)]);
        let result = balances(
            &calendar,
            &allowance(10.0, CarryOver::Unlimited),
            2025..=2025,
        );

        assert_eq!(result.unwrap()[0].remaining, days(8.5));
    }

    #[test]
    fn unlimited_carry_over_never_expires() {
        let calendar = calendar(&[]);
        let result = balances(
            &calendar,
            &allowance(10.0, CarryOver::Unlimited),
            2025..=2026,
        );
        let result = result.unwrap();

        assert_eq!(result[1].carried_in, days(10.0));
        assert_eq!(result[1].expired, None);
        assert_eq!(result[1].remaining, days(20.0));
    }

    #[test]
    fn never_carry_over_expires_everything_on_new_years_eve() {
        let calendar = calendar(&[]);
        let result = balances(&calendar, &allowance(10.0, CarryOver::Never), 2025..=2026);
        let result = result.unwrap();

        let expired = Expired {
            days: days(10.0),
            on: date(2025, 12, 31),
        };
        assert_eq!(result[1].expired, Some(expired));
        assert_eq!(result[1].remaining, days(10.0));
    }

    #[test]
    fn days_taken_before_the_deadline_use_carried_over_days_first() {
        // Two workdays before the 03-31 deadline, one after it.
        let calendar = calendar(&[date(2026, 2, 2), date(2026, 2, 3), date(2026, 4, 1)]);
        let carry_over = CarryOver::Until { month: 3, day: 31 };
        let result = balances(&calendar, &allowance(10.0, carry_over), 2025..=2026);
        let result = result.unwrap();

        assert_eq!(result[1].carried_in, days(10.0));
        let expired = Expired {
            days: days(8.0),
            on: date(2026, 3, 31),
        };
        assert_eq!(result[1].expired, Some(expired));
        // 10 carried - 8 expired + 10 new - 3 taken.
        assert_eq!(result[1].remaining, days(9.0));
    }

    #[test]
    fn overdrawn_balance_carries_over_and_does_not_expire() {
        // Three workdays with an allowance of two.
        let calendar = calendar(&[date(2025, 1, 6), date(2025, 1, 7), date(2025, 1, 8)]);
        let result = balances(&calendar, &allowance(2.0, CarryOver::Never), 2025..=2026);
        let result = result.unwrap();

        assert_eq!(result[0].remaining, days(-1.0));
        assert_eq!(result[1].carried_in, days(-1.0));
        assert_eq!(result[1].expired, None);
        assert_eq!(result[1].remaining, days(1.0));
    }

    #[test]
    fn missing_allowance_is_an_error() {
        let allowance = AllowanceConfig {
            default: None,
            carry_over: CarryOver::Unlimited,
            years: BTreeMap::from([(2025, days(10.0))]),
        };
        let result = balances(&calendar(&[]), &allowance, 2025..=2026);

        assert!(result.is_err());
    }
}
