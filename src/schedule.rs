use jiff::civil::Date;

use crate::calendar::{Calendar, Move, WorkingDay};
use crate::days::DaySet;
use crate::error::Error;
use crate::period::{Period, Periods};
use crate::repeat::{Interval, Repeat};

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
    Move(Move),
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
    repeat: Repeat,
    count: usize,
    calendar: Calendar,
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
        self.change(|plan| plan.repeat.set_day(day))
    }

    /// Repeat on a day of the week in each month: `"last fri"`, `"2nd tue"` or `"first weekday"`.
    ///
    /// Use `"first"`, `"second"`, `"third"`, `"fourth"` or `"last"`, or `"1st"` to `"4th"`. The
    /// schedule begins on the first such day that is not before its start.
    ///
    /// ```
    /// let paydays = dates_query::schedule("2027-01-01", "month", 3).on("last fri").list()?;
    /// assert_eq!(paydays[0].date.to_string(), "2027-01-29");
    /// # Ok::<(), dates_query::Error>(())
    /// ```
    pub fn on(&self, weekday: impl AsRef<str>) -> Self {
        self.change(|plan| {
            let weekend = plan.calendar.weekend();
            plan.repeat.set_weekday(weekday.as_ref(), weekend)
        })
    }

    /// Add holidays. Whole months and years work too. They matter once the schedule moves or
    /// skips dates.
    pub fn holidays(&self, periods: impl Into<Periods>) -> Self {
        self.change(|plan| plan.calendar.add_holidays(periods.into()))
    }

    /// Move dates that fall on a weekend or holiday.
    pub fn move_to(&self, day: WorkingDay) -> Self {
        self.on_days_off(DaysOff::Move(Move {
            to: day,
            same_month: false,
        }))
    }

    /// Move dates that fall on a weekend or holiday, but keep them in the same month. A date that
    /// would leave its month moves the other way.
    pub fn move_within_month(&self, day: WorkingDay) -> Self {
        self.on_days_off(DaysOff::Move(Move {
            to: day,
            same_month: true,
        }))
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
        let repeat = Repeat::new(start, every)?;
        if count == 0 {
            return Err(Error::InvalidCount);
        }

        Ok(Self {
            repeat,
            count,
            calendar: Calendar::new(weekend),
            days_off: DaysOff::Keep,
        })
    }

    fn dates(&self) -> Result<Vec<ScheduledDate>, Error> {
        let mut dates = Vec::new();
        let mut index = 0;

        while dates.len() < self.count {
            let due = self.repeat.date(index).ok_or(Error::ScheduleOutOfRange)?;
            if let Some(date) = self.adjust(due)? {
                dates.push(ScheduledDate { due, date });
            }
            index += 1;
        }
        Ok(dates)
    }

    /// The date to use for a due date, or `None` to skip it.
    fn adjust(&self, due: Date) -> Result<Option<Date>, Error> {
        match self.days_off {
            DaysOff::Skip if self.calendar.is_day_off(due) => Ok(None),
            DaysOff::SkipHolidays if self.calendar.is_holiday(due) => Ok(None),
            DaysOff::Keep | DaysOff::Skip | DaysOff::SkipHolidays => Ok(Some(due)),
            DaysOff::Move(move_to) => move_to
                .apply(due, &self.calendar, Error::ScheduleOutOfRange)
                .map(Some),
        }
    }
}
