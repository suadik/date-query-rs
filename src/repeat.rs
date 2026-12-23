use jiff::civil::Date;
use jiff::{Span as Duration, ToSpan};

use crate::days::{DaySet, Days};
use crate::error::Error;
use crate::period::Period;

/// How often a date repeats: `"day"`, `"week"`, `"month"`, `"year"`, or several, such as
/// `"2 weeks"`.
///
/// You don't need to make this type yourself, because [`schedule`](crate::schedule()) and
/// [`billing_periods`](crate::billing_periods()) accept strings.
#[derive(Clone, Debug)]
pub struct Interval(Result<Step, Error>);

#[derive(Clone, Copy, Debug)]
enum Step {
    Days(i64),
    Months(i64),
}

impl From<&str> for Interval {
    fn from(text: &str) -> Self {
        Self(parse_step(text).ok_or_else(|| Error::InvalidInterval(text.to_owned())))
    }
}

impl From<&String> for Interval {
    fn from(text: &String) -> Self {
        Self::from(text.as_str())
    }
}

impl From<String> for Interval {
    fn from(text: String) -> Self {
        Self::from(text.as_str())
    }
}

fn parse_step(text: &str) -> Option<Step> {
    let (amount, unit) = match text.split_once(' ') {
        Some((amount, unit)) => (parse_amount(amount)?, unit),
        None => (1, text),
    };
    if amount == 0 {
        return None;
    }

    match unit.strip_suffix('s').unwrap_or(unit) {
        "day" => Some(Step::Days(amount)),
        "week" => Some(Step::Days(amount.saturating_mul(7))),
        "month" => Some(Step::Months(amount)),
        "year" => Some(Step::Months(amount.saturating_mul(12))),
        _ => None,
    }
}

/// Parse a number that is written in digits only.
pub(crate) fn parse_amount(text: &str) -> Option<i64> {
    if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    // A number too large for the type is also too large for the calendar, which is reported later.
    Some(text.parse().unwrap_or(i64::MAX))
}

/// The date a number of days later, or `None` when it is outside the calendar.
pub(crate) fn add_days(date: Date, days: i64) -> Option<Date> {
    let days = Duration::new().try_days(days).ok()?;
    date.checked_add(days).ok()
}

/// A date that repeats.
#[derive(Clone, Debug)]
pub(crate) struct Repeat {
    start: Date,
    step: Step,
    on: On,
}

/// The day to repeat on in each month.
#[derive(Clone, Copy, Debug)]
enum On {
    /// The day of the month that the start falls on.
    StartDay,
    /// A day of the month, from 1 to 31.
    Day(i8),
    /// A day of the week. `skip_first` is set when it is before the start in the first month.
    Weekday {
        position: Position,
        days: DaySet,
        skip_first: bool,
    },
}

#[derive(Clone, Copy, Debug)]
enum Position {
    /// Counted from the start of the month, from 0.
    FromStart(usize),
    Last,
}

impl Position {
    fn parse(text: &str) -> Option<Self> {
        match text.to_ascii_lowercase().as_str() {
            "first" | "1st" => Some(Self::FromStart(0)),
            "second" | "2nd" => Some(Self::FromStart(1)),
            "third" | "3rd" => Some(Self::FromStart(2)),
            "fourth" | "4th" => Some(Self::FromStart(3)),
            "last" => Some(Self::Last),
            _ => None,
        }
    }

    /// Find the day in the month that starts on a date.
    fn find(self, days: DaySet, month: Date) -> Option<Date> {
        let mut matches = (0..month.days_in_month())
            .filter_map(|day| month.checked_add(day.days()).ok())
            .filter(|date| days.contains(*date));
        match self {
            Self::FromStart(index) => matches.nth(index),
            Self::Last => matches.next_back(),
        }
    }
}

impl Repeat {
    pub(crate) fn new(start: Period, every: Interval) -> Result<Self, Error> {
        Ok(Self {
            start: start.date().ok_or(Error::InvalidStart)?,
            step: every.0?,
            on: On::StartDay,
        })
    }

    pub(crate) fn set_day(&mut self, day: u8) -> Result<(), Error> {
        if matches!(self.on, On::Weekday { .. }) {
            return Err(Error::DayAndWeekday);
        }
        if matches!(self.step, Step::Days(_)) {
            return Err(Error::UnusedDayOfMonth);
        }
        let day_of_month = i8::try_from(day)
            .ok()
            .filter(|day| (1..=31).contains(day))
            .ok_or(Error::InvalidDayOfMonth(day))?;
        if self.start.day() != day_of_month.min(self.start.days_in_month()) {
            return Err(Error::StartNotOnDay {
                start: self.start,
                day,
            });
        }

        self.on = On::Day(day_of_month);
        Ok(())
    }

    /// Repeat on a day of the week in each month, such as `"last fri"`.
    pub(crate) fn set_weekday(&mut self, text: &str, weekend: DaySet) -> Result<(), Error> {
        if matches!(self.on, On::Day(_)) {
            return Err(Error::DayAndWeekday);
        }
        if matches!(self.step, Step::Days(_)) {
            return Err(Error::UnusedWeekday);
        }

        let words: Vec<_> = text.split_whitespace().collect();
        let invalid = || Error::InvalidWeekday(text.to_owned());
        let [position, day] = words[..] else {
            return Err(invalid());
        };
        let position = Position::parse(position).ok_or_else(invalid)?;
        let days = Days::from(day).resolve(weekend)?;

        let first = position.find(days, self.start.first_of_month());
        self.on = On::Weekday {
            position,
            days,
            skip_first: first < Some(self.start),
        };
        Ok(())
    }

    /// The date at a position, counting from 0, or `None` when it is outside the calendar.
    pub(crate) fn date(&self, index: i64) -> Option<Date> {
        let months = match self.step {
            Step::Days(days) => return add_days(self.start, index.checked_mul(days)?),
            Step::Months(months) => months,
        };

        match self.on {
            On::StartDay => self.day_in_month(index, months, self.start.day()),
            On::Day(day) => self.day_in_month(index, months, day),
            On::Weekday {
                position,
                days,
                skip_first,
            } => {
                let index = index + i64::from(skip_first);
                position.find(days, self.month(index, months)?)
            }
        }
    }

    /// A day of the month, or the last day of a shorter month.
    fn day_in_month(&self, index: i64, months: i64, day: i8) -> Option<Date> {
        let month = self.month(index, months)?;
        let day = day.min(month.days_in_month());
        month.checked_add((day - 1).days()).ok()
    }

    /// The first day of the month at a position. Counting from the start each time keeps the 31st
    /// after a shorter month.
    fn month(&self, index: i64, months: i64) -> Option<Date> {
        let months = Duration::new()
            .try_months(index.checked_mul(months)?)
            .ok()?;
        self.start.first_of_month().checked_add(months).ok()
    }
}
