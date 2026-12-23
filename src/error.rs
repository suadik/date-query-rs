use std::fmt;

use jiff::civil::Date;

/// Why a query, schedule or working-day count could not run.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The count of a schedule is 0.
    InvalidCount,
    /// The date to count working days from is not a date that exists.
    InvalidDate,
    /// The text is not a day of the week, `"weekday"` or `"weekend"`.
    InvalidDay(String),
    /// The day of the month is not from 1 to 31.
    InvalidDayOfMonth(u8),
    /// The text is not an interval, such as `"month"` or `"2 weeks"`.
    InvalidInterval(String),
    /// `nth` was given 0. It counts from 1.
    InvalidNth,
    /// The text is not a year, a half-year, a quarter, a month or a date that exists.
    InvalidPeriod(String),
    /// The range ends before it starts.
    InvalidRange {
        /// The first date of the range.
        start: Date,
        /// The last date of the range.
        end: Date,
    },
    /// The start of a schedule is not a date that exists.
    InvalidStart,
    /// The weekend is empty or takes up the whole week.
    InvalidWeekend,
    /// Every day in the month of this date is a weekend or holiday, so it can't move within it.
    NoWorkingDayInMonth(Date),
    /// The schedule goes outside the years 0000 to 9999. One that skips every date does too.
    ScheduleOutOfRange,
    /// The schedule starts on another day of the month than the one it should repeat on.
    StartNotOnDay {
        /// The first date of the schedule.
        start: Date,
        /// The day of the month to repeat on.
        day: u8,
    },
    /// A day of the month was given to a schedule that repeats every few days or weeks.
    UnusedDayOfMonth,
    /// There is no such working day in the years 0000 to 9999.
    WorkingDayOutOfRange,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidCount => f.write_str("count should be 1 or more"),
            Self::InvalidDate => f.write_str(r#"date should be a date such as "2027-01-31""#),
            Self::InvalidDay(day) => {
                write!(
                    f,
                    r#"invalid day {day:?}, use a name such as "tue" or "Tuesday""#
                )
            }
            Self::InvalidDayOfMonth(day) => {
                write!(f, "invalid day of the month {day}, use a number from 1 to 31")
            }
            Self::InvalidInterval(interval) => write!(
                f,
                r#"invalid interval {interval:?}, use one such as "month" or "2 weeks""#
            ),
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
            Self::InvalidStart => f.write_str(r#"start should be a date such as "2027-01-31""#),
            Self::InvalidWeekend => {
                f.write_str("weekend should have at least one day and leave at least one weekday")
            }
            Self::NoWorkingDayInMonth(due) => {
                write!(f, "no working day in the same month as {due}")
            }
            Self::ScheduleOutOfRange => f.write_str(
                "schedule goes outside the years 0000 to 9999, check that it can land on a working day",
            ),
            Self::StartNotOnDay { start, day } => write!(
                f,
                "start {start} should fall on day {day}, or on the last day of a shorter month"
            ),
            Self::UnusedDayOfMonth => f.write_str("day only works with months and years"),
            Self::WorkingDayOutOfRange => {
                f.write_str("no such working day in the years 0000 to 9999")
            }
        }
    }
}

impl std::error::Error for Error {}
