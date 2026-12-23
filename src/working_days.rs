use jiff::civil::Date;

use crate::calendar::Calendar;
use crate::days::DaySet;
use crate::error::Error;
use crate::period::{Period, Periods};
use crate::schedule::WorkingDay;

/// Counts in working days, which leave out weekends and any holidays you add. Make one with
/// [`working_days`](crate::working_days()).
///
/// Dates can be text (`"2026-12-23"`) or a [`Date`]. An invalid holiday is returned as an error by
/// the methods that take a date.
#[derive(Clone, Debug)]
pub struct WorkingDays(Result<Calendar, Error>);

impl WorkingDays {
    pub(crate) fn new(weekend: DaySet) -> Self {
        Self(Ok(Calendar::new(weekend)))
    }

    /// Add holidays. Whole months, quarters and years work too.
    ///
    /// This makes a new value and doesn't change the original.
    #[must_use = "this makes a new value and doesn't change the original"]
    pub fn holidays(&self, periods: impl Into<Periods>) -> Self {
        Self(self.0.clone().and_then(|mut calendar| {
            calendar.add_holidays(periods.into())?;
            Ok(calendar)
        }))
    }

    /// The date a number of working days after a date, or before it when the number is negative.
    ///
    /// Counting starts on the day after, and 0 returns the date itself.
    pub fn add(&self, date: impl Into<Period>, days: i32) -> Result<Date, Error> {
        let calendar = self.calendar()?;
        let mut date = read_date(date)?;
        let direction = if days < 0 {
            WorkingDay::Previous
        } else {
            WorkingDay::Next
        };

        let mut left = days.unsigned_abs();
        while left > 0 {
            date = direction.step(date).ok_or(Error::WorkingDayOutOfRange)?;
            if !calendar.is_day_off(date) {
                left -= 1;
            }
        }
        Ok(date)
    }

    /// The first working day after a date.
    pub fn next(&self, date: impl Into<Period>) -> Result<Date, Error> {
        self.add(date, 1)
    }

    /// The last working day before a date.
    pub fn previous(&self, date: impl Into<Period>) -> Result<Date, Error> {
        self.add(date, -1)
    }

    /// Whether a date is not on a weekend or holiday.
    pub fn is_working_day(&self, date: impl Into<Period>) -> Result<bool, Error> {
        let calendar = self.calendar()?;
        Ok(!calendar.is_day_off(read_date(date)?))
    }

    fn calendar(&self) -> Result<&Calendar, Error> {
        self.0.as_ref().map_err(Error::clone)
    }
}

fn read_date(date: impl Into<Period>) -> Result<Date, Error> {
    date.into().date().ok_or(Error::InvalidDate)
}
