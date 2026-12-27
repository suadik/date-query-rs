use jiff::civil::Date;

use crate::calendar::{Calendar, Move, WorkingDay};
use crate::error::Error;
use crate::ics::CalendarEvent;
use crate::period::{Period, Periods, read_date};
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

/// A date that repeats. Finish it with [`list`](Self::list), [`next`](Self::next) or
/// [`to_calendar`](Self::to_calendar).
///
/// Each step makes a new schedule and doesn't change the original. Invalid input to an earlier
/// step, such as a misspelled interval, is returned as an error by the one that finishes it.
#[derive(Clone, Debug)]
#[must_use = "a schedule does nothing until `list`, `next` or `to_calendar` is called"]
pub struct Schedule(Result<Plan, Error>);

#[derive(Clone, Debug)]
struct Plan {
    repeat: Repeat,
    count: usize,
    calendar: Calendar,
    days_off: DaysOff,
}

impl Schedule {
    pub(crate) fn new(start: Period, every: Interval, count: usize, calendar: Calendar) -> Self {
        Self(Plan::new(start, every, count, calendar))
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

    /// Add holidays, such as `"2026-12-25"`. Use `"25 dec"` or `"good friday"` for one that comes
    /// back every year. Whole months and years work too. They matter once the schedule moves or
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
        self.plan()?.dates().collect()
    }

    /// The first date to use that is after a date, or `None` when the schedule has ended by then.
    ///
    /// ```
    /// let payments = dates_query::schedule("2027-01-31", "month", 12);
    /// let next = payments.next("2027-05-10")?;
    /// assert_eq!(next.unwrap().date.to_string(), "2027-05-31");
    /// # Ok::<(), dates_query::Error>(())
    /// ```
    pub fn next(&self, date: impl Into<Period>) -> Result<Option<ScheduledDate>, Error> {
        let plan = self.plan()?;
        let after = read_date(date)?;
        // Moving dates never changes their order, so the first match is the next one.
        plan.dates()
            .find(
                |scheduled| !matches!(scheduled, Ok(ScheduledDate { date, .. }) if *date <= after),
            )
            .transpose()
    }

    /// Every date as the text of an .ics file, which calendar apps can open. Each is an all-day
    /// event.
    ///
    /// Pass the title of the events, where `{n}` becomes the number of the event and `{count}` how
    /// many there are. Pass a [`CalendarEvent`] to add a reminder or an id.
    ///
    /// The file says when it was made, so this reads the system clock.
    ///
    /// ```
    /// let file = dates_query::schedule("2027-01-31", "month", 3)
    ///     .move_to(dates_query::WorkingDay::Next)
    ///     .to_calendar("Installment {n} of {count}")?;
    /// assert!(file.contains("DTSTART;VALUE=DATE:20270201\r\nSUMMARY:Installment 1 of 3\r\n"));
    /// # Ok::<(), dates_query::Error>(())
    /// ```
    pub fn to_calendar(&self, event: impl Into<CalendarEvent>) -> Result<String, Error> {
        event.into().format(&self.list()?)
    }

    fn plan(&self) -> Result<&Plan, Error> {
        self.0.as_ref().map_err(Error::clone)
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
    fn new(
        start: Period,
        every: Interval,
        count: usize,
        calendar: Calendar,
    ) -> Result<Self, Error> {
        let repeat = Repeat::new(start, every)?;
        if count == 0 {
            return Err(Error::InvalidCount);
        }

        Ok(Self {
            repeat,
            count,
            calendar,
            days_off: DaysOff::Keep,
        })
    }

    /// Works out the dates one at a time, in order.
    fn dates(&self) -> impl Iterator<Item = Result<ScheduledDate, Error>> {
        (0..)
            .map(|index| {
                let due = self.repeat.date(index).ok_or(Error::ScheduleOutOfRange)?;
                let date = self.adjust(due)?;
                Ok(date.map(|date| ScheduledDate { due, date }))
            })
            .filter_map(Result::transpose)
            .take(self.count)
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
