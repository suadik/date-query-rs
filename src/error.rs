use std::fmt;

use jiff::civil::Date;

/// Why a query, a schedule or another date calculation could not run.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The billing periods go outside the years 0000 to 9999.
    BillingPeriodOutOfRange,
    /// A schedule was given both a day of the month and a day of the week to repeat on.
    DayAndWeekday,
    /// The date to work out a share for is not in any of the billing periods.
    DateOutsidePeriods(Date),
    /// The due date is outside the years 0000 to 9999.
    DueDateOutOfRange,
    /// The count of a schedule or of billing periods is 0.
    InvalidCount,
    /// The date to count from, to find the next date after, to work out a share from, or on an
    /// invoice, is not a date that exists.
    InvalidDate,
    /// The text is not a day of the week, `"weekday"` or `"weekend"`.
    InvalidDay(String),
    /// The day of the month is not from 1 to 31.
    InvalidDayOfMonth(u8),
    /// The id for the events of a calendar file is blank.
    InvalidId,
    /// The text is not an interval, such as `"month"` or `"2 weeks"`.
    InvalidInterval(String),
    /// The start of a financial year is not a month, such as `"apr"` or `"April"`, or a day that
    /// every year has, such as `"6 april"`.
    InvalidMonth(String),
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
    /// The start of a schedule or of billing periods is not a date that exists.
    InvalidStart,
    /// The text is not payment terms, such as `"30 days"` or `"30 days from month end"`.
    InvalidTerms(String),
    /// The title for the events of a calendar file is blank.
    InvalidTitle,
    /// The text is not a day of the week in a month, such as `"last fri"` or `"2nd tue"`.
    InvalidWeekday(String),
    /// The weekend is empty or takes up the whole week.
    InvalidWeekend,
    /// Every day in the month of this date is a weekend or holiday, so it can't move within it.
    NoWorkingDayInMonth(Date),
    /// The schedule goes outside the years 0000 to 9999. One that skips every date does too.
    ScheduleOutOfRange,
    /// The first and last day of a share are in different billing periods.
    ShareAcrossPeriods,
    /// The schedule starts on another day of the month than the one it should repeat on.
    StartNotOnDay {
        /// The first date of the schedule.
        start: Date,
        /// The day of the month to repeat on.
        day: u8,
    },
    /// A day of the month was given to a schedule that repeats every few days or weeks.
    UnusedDayOfMonth,
    /// A day of the week in a month was given to a schedule that repeats every few days or weeks.
    UnusedWeekday,
    /// There is no such working day in the years 0000 to 9999.
    WorkingDayOutOfRange,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BillingPeriodOutOfRange => {
                f.write_str("billing periods go outside the years 0000 to 9999")
            }
            Self::DayAndWeekday => f.write_str("use day or on, not both"),
            Self::DateOutsidePeriods(date) => write!(
                f,
                "{date} is not in these billing periods, check start and count"
            ),
            Self::DueDateOutOfRange => {
                f.write_str("due date goes outside the years 0000 to 9999")
            }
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
            Self::InvalidId => f.write_str(r#"id should be text such as "order-1042""#),
            Self::InvalidInterval(interval) => write!(
                f,
                r#"invalid interval {interval:?}, use one such as "month" or "2 weeks""#
            ),
            Self::InvalidMonth(month) => write!(
                f,
                r#"invalid month {month:?}, use a name such as "apr" or "April", or a day such as "6 april""#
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
            Self::InvalidTerms(terms) => write!(
                f,
                r#"invalid terms {terms:?}, use "30 days" or "30 days from month end""#
            ),
            Self::InvalidTitle => f.write_str("title should be the text to show on each event"),
            Self::InvalidWeekday(weekday) => write!(
                f,
                r#"invalid day {weekday:?}, use "first", "second", "third", "fourth" or "last" and a day, such as "last fri""#
            ),
            Self::InvalidWeekend => {
                f.write_str("weekend should have at least one day and leave at least one weekday")
            }
            Self::NoWorkingDayInMonth(due) => {
                write!(f, "no working day in the same month as {due}")
            }
            Self::ScheduleOutOfRange => f.write_str(
                "schedule goes outside the years 0000 to 9999, check that it can land on a working day",
            ),
            Self::ShareAcrossPeriods => {
                f.write_str("from and to should be in the same billing period")
            }
            Self::StartNotOnDay { start, day } => write!(
                f,
                "start {start} should fall on day {day}, or on the last day of a shorter month"
            ),
            Self::UnusedDayOfMonth => f.write_str("day only works with months and years"),
            Self::UnusedWeekday => f.write_str("on only works with months and years"),
            Self::WorkingDayOutOfRange => {
                f.write_str("no such working day in the years 0000 to 9999")
            }
        }
    }
}

impl std::error::Error for Error {}
