use jiff::civil::Date;

use crate::days::DaySet;
use crate::error::Error;
use crate::financial_year::Year;
use crate::period::{Exclusion, Periods};

/// Which dates are days off: the weekend and any holidays.
#[derive(Clone, Debug)]
pub(crate) struct Calendar {
    weekend: DaySet,
    year: Year,
    holidays: Vec<Exclusion>,
}

impl Calendar {
    pub(crate) fn new(weekend: DaySet, year: Year) -> Self {
        Self {
            weekend,
            year,
            holidays: Vec::new(),
        }
    }

    pub(crate) fn add_holidays(&mut self, periods: Periods) -> Result<(), Error> {
        self.holidays.extend(periods.exclusions(self.year)?);
        Ok(())
    }

    pub(crate) fn weekend(&self) -> DaySet {
        self.weekend
    }

    pub(crate) fn is_day_off(&self, date: Date) -> bool {
        self.weekend.contains(date) || self.is_holiday(date)
    }

    pub(crate) fn is_holiday(&self, date: Date) -> bool {
        self.holidays.iter().any(|holiday| holiday.matches(date))
    }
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

    /// The day after or before a date, or `None` outside the years 0000 to 9999.
    pub(crate) fn step(self, date: Date) -> Option<Date> {
        match self {
            Self::Next => date.tomorrow(),
            Self::Previous => date.yesterday(),
        }
        .ok()
        // Input has years from 0000, so results keep to them too.
        .filter(|date| date.year() >= 0)
    }
}

/// Moves dates that fall on a weekend or holiday.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Move {
    pub(crate) to: WorkingDay,
    pub(crate) same_month: bool,
}

impl Move {
    /// The date to use for a due date. `out_of_range` is the error for a move that never finds a
    /// working day in the calendar.
    pub(crate) fn apply(
        self,
        due: Date,
        calendar: &Calendar,
        out_of_range: Error,
    ) -> Result<Date, Error> {
        let find = |direction: WorkingDay| {
            let mut date = due;
            while calendar.is_day_off(date) {
                date = direction.step(date).ok_or_else(|| out_of_range.clone())?;
            }
            Ok(date)
        };
        let is_allowed =
            |date: &Date| !self.same_month || date.first_of_month() == due.first_of_month();

        let date = find(self.to)?;
        if is_allowed(&date) {
            return Ok(date);
        }
        let other = find(self.to.opposite())?;
        if is_allowed(&other) {
            Ok(other)
        } else {
            Err(Error::NoWorkingDayInMonth(due))
        }
    }
}
