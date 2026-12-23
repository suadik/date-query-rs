use std::fmt;

use jiff::civil::Date;

/// Why a query could not run.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The text is not a day of the week, `"weekday"` or `"weekend"`.
    InvalidDay(String),
    /// `nth` was given 0. It counts from 1.
    InvalidNth,
    /// The text is not a year, a month or a date that exists.
    InvalidPeriod(String),
    /// The range ends before it starts.
    InvalidRange {
        /// The first date of the range.
        start: Date,
        /// The last date of the range.
        end: Date,
    },
    /// The weekend is empty or takes up the whole week.
    InvalidWeekend,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidDay(day) => {
                write!(
                    f,
                    r#"invalid day {day:?}, use a name such as "tue" or "Tuesday""#
                )
            }
            Self::InvalidNth => f.write_str("n should be 1 or more"),
            Self::InvalidPeriod(period) => write!(
                f,
                r#"invalid period {period:?}, use a year, a month such as "mar 2020" or a date such as "2020-03-10""#
            ),
            Self::InvalidRange { start, end } => {
                write!(
                    f,
                    "invalid date range, {end} is before the start date {start}"
                )
            }
            Self::InvalidWeekend => {
                f.write_str("weekend should have at least one day and leave at least one weekday")
            }
        }
    }
}

impl std::error::Error for Error {}
