//! Basic types for vacation days: what kind of day a date is and how much taking it off costs.

mod calendar_date;
mod days;
mod holiday;

pub use calendar_date::CalendarDate;
pub use days::Days;
pub use holiday::Holiday;
