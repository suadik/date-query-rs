use jiff::civil::Date;
use jiff::{Span as Duration, ToSpan};

use crate::days::DaySet;
use crate::error::Error;
use crate::period::{Period, Periods, Span};

/// How often a schedule repeats: `"day"`, `"week"`, `"month"`, `"year"`, or several, such as
/// `"2 weeks"`.
///
/// You don't need to make this type yourself, because [`schedule`](crate::schedule()) accepts
/// strings.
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

    match unit.strip_suffix('s').unwrap_or(unit) {
        "day" => Some(Step::Days(amount)),
        "week" => Some(Step::Days(amount.saturating_mul(7))),
        "month" => Some(Step::Months(amount)),
        "year" => Some(Step::Months(amount.saturating_mul(12))),
        _ => None,
    }
}

fn parse_amount(text: &str) -> Option<i64> {
    if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    // A number too large for the type is also too large for the calendar, which `list` reports.
    let amount = text.parse().unwrap_or(i64::MAX);
    (amount >= 1).then_some(amount)
}

/// Which working day to move a date to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WorkingDay {
    /// The first working day after the date.
    Next,
    /// The last working day before the date.
    Previous,
}

impl WorkingDay {
    fn opposite(self) -> Self {
        match self {
            Self::Next => Self::Previous,
            Self::Previous => Self::Next,
        }
    }
}

/// One date of a schedule.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct ScheduledDate {
    /// The date by the repeat rule alone.
    pub due: Date,
    /// The date to use, after any move.
    pub date: Date,
}

impl ScheduledDate {
    /// Whether `date` is different from `due`.
    pub fn moved(&self) -> bool {
        self.date != self.due
    }
}

/// What to do with a date that falls on a weekend or holiday.
#[derive(Clone, Copy, Debug)]
enum DaysOff {
    Keep,
    Move { to: WorkingDay, same_month: bool },
    Skip,
    SkipHolidays,
}

/// A date that repeats. Finish it with [`list`](Self::list).
///
/// Each step makes a new schedule and doesn't change the original. Invalid input to an earlier
/// step, such as a misspelled interval, is returned as an error by `list`.
#[derive(Clone, Debug)]
#[must_use = "a schedule does nothing until `list` is called"]
pub struct Schedule(Result<Plan, Error>);

#[derive(Clone, Debug)]
struct Plan {
    start: Date,
    step: Step,
    count: usize,
    day_of_month: i8,
    weekend: DaySet,
    holidays: Vec<Span>,
    days_off: DaysOff,
}

impl Schedule {
    pub(crate) fn new(start: Period, every: Interval, count: usize, weekend: DaySet) -> Self {
        Self(Plan::new(start, every, count, weekend))
    }

    /// Repeat on this day of the month, from 1 to 31, when the schedule starts in a month too
    /// short to have it. Without it, the schedule repeats on the day it starts.
    ///
    /// ```
    /// let month_ends = dates_query::schedule("2027-02-28", "month", 3).day(31).list()?;
    /// assert_eq!(month_ends[1].date.to_string(), "2027-03-31");
    /// # Ok::<(), dates_query::Error>(())
    /// ```
    pub fn day(&self, day: u8) -> Self {
        self.change(|plan| plan.set_day(day))
    }

    /// Add holidays. Whole months and years work too. They matter once the schedule moves or
    /// skips dates.
    pub fn holidays(&self, periods: impl Into<Periods>) -> Self {
        self.change(|plan| {
            plan.holidays.extend(periods.into().spans()?);
            Ok(())
        })
    }

    /// Move dates that fall on a weekend or holiday.
    pub fn move_to(&self, day: WorkingDay) -> Self {
        self.on_days_off(DaysOff::Move {
            to: day,
            same_month: false,
        })
    }

    /// Move dates that fall on a weekend or holiday, but keep them in the same month. A date that
    /// would leave its month moves the other way.
    pub fn move_within_month(&self, day: WorkingDay) -> Self {
        self.on_days_off(DaysOff::Move {
            to: day,
            same_month: true,
        })
    }

    /// Drop dates that fall on a weekend or holiday, and add dates at the end to keep the count.
    pub fn skip_days_off(&self) -> Self {
        self.on_days_off(DaysOff::Skip)
    }

    /// Drop dates that fall on a holiday, and add dates at the end to keep the count. Weekends
    /// stay.
    pub fn skip_holidays(&self) -> Self {
        self.on_days_off(DaysOff::SkipHolidays)
    }

    /// Every date in the schedule.
    pub fn list(&self) -> Result<Vec<ScheduledDate>, Error> {
        let plan = self.0.as_ref().map_err(Error::clone)?;
        plan.dates()
    }

    fn on_days_off(&self, days_off: DaysOff) -> Self {
        self.change(|plan| {
            plan.days_off = days_off;
            Ok(())
        })
    }

    fn change(&self, change: impl FnOnce(&mut Plan) -> Result<(), Error>) -> Self {
        Self(self.0.clone().and_then(|mut plan| {
            change(&mut plan)?;
            Ok(plan)
        }))
    }
}

impl Plan {
    fn new(start: Period, every: Interval, count: usize, weekend: DaySet) -> Result<Self, Error> {
        let start = start.date().ok_or(Error::InvalidStart)?;
        let step = every.0?;
        if count == 0 {
            return Err(Error::InvalidCount);
        }

        Ok(Self {
            start,
            step,
            count,
            day_of_month: start.day(),
            weekend,
            holidays: Vec::new(),
            days_off: DaysOff::Keep,
        })
    }

    fn set_day(&mut self, day: u8) -> Result<(), Error> {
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

        self.day_of_month = day_of_month;
        Ok(())
    }

    fn dates(&self) -> Result<Vec<ScheduledDate>, Error> {
        let mut dates = Vec::new();
        let mut index = 0;

        while dates.len() < self.count {
            let due = self.due_date(index).ok_or(Error::ScheduleOutOfRange)?;
            if let Some(date) = self.adjust(due)? {
                dates.push(ScheduledDate { due, date });
            }
            index += 1;
        }
        Ok(dates)
    }

    /// The due date at a position, counting from 0, or `None` when it is outside the calendar.
    fn due_date(&self, index: i64) -> Option<Date> {
        match self.step {
            Step::Days(days) => {
                let days = Duration::new().try_days(index.checked_mul(days)?).ok()?;
                self.start.checked_add(days).ok()
            }
            Step::Months(months) => {
                // Counting from the start each time keeps the 31st after a shorter month.
                let months = Duration::new()
                    .try_months(index.checked_mul(months)?)
                    .ok()?;
                let first = self.start.first_of_month().checked_add(months).ok()?;
                let day = self.day_of_month.min(first.days_in_month());
                first.checked_add((day - 1).days()).ok()
            }
        }
    }

    /// The date to use for a due date, or `None` to skip it.
    fn adjust(&self, due: Date) -> Result<Option<Date>, Error> {
        match self.days_off {
            DaysOff::Skip if self.is_day_off(due) => Ok(None),
            DaysOff::SkipHolidays if self.is_holiday(due) => Ok(None),
            DaysOff::Keep | DaysOff::Skip | DaysOff::SkipHolidays => Ok(Some(due)),
            DaysOff::Move { to, same_month } => {
                let is_allowed =
                    |date: &Date| !same_month || date.first_of_month() == due.first_of_month();

                let date = self.find_working_day(due, to)?;
                if is_allowed(&date) {
                    return Ok(Some(date));
                }
                let other = self.find_working_day(due, to.opposite())?;
                if is_allowed(&other) {
                    Ok(Some(other))
                } else {
                    Err(Error::NoWorkingDayInMonth(due))
                }
            }
        }
    }

    /// The date itself when it is a working day, or else the nearest one in a direction.
    fn find_working_day(&self, mut date: Date, direction: WorkingDay) -> Result<Date, Error> {
        while self.is_day_off(date) {
            date = match direction {
                WorkingDay::Next => date.tomorrow(),
                WorkingDay::Previous => date.yesterday(),
            }
            .ok()
            // Input has years from 0000, so moved dates keep to them too.
            .filter(|date| date.year() >= 0)
            .ok_or(Error::ScheduleOutOfRange)?;
        }
        Ok(date)
    }

    fn is_day_off(&self, date: Date) -> bool {
        self.weekend.contains(date) || self.is_holiday(date)
    }

    fn is_holiday(&self, date: Date) -> bool {
        self.holidays.iter().any(|span| span.contains(date))
    }
}
