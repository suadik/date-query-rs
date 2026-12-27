use jiff::civil::Date;

use crate::error::Error;
use crate::names::month_number;
use crate::period::Span;
use crate::yearly_date::DayOfYear;

/// Which calendar year gives a financial year its name.
///
/// A year from July 2026 to June 2027 is 2026 by its start and 2027 by its end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NamedAfter {
    /// The calendar year that the financial year starts in.
    Start,
    /// The calendar year that the financial year ends in.
    End,
}

/// Which 12 months a year stands for.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Year {
    /// The month it starts in (1 = January).
    first_month: i8,
    /// The day of the month it starts on.
    first_day: i8,
    /// What to add to the year in its name to get the calendar year it starts in.
    offset: i16,
}

impl Year {
    pub(crate) const CALENDAR: Self = Self {
        first_month: 1,
        first_day: 1,
        offset: 0,
    };

    /// `start` is a month (`"april"`) or a day that every year has (`"6 april"`).
    pub(crate) fn new(start: &str, named_after: NamedAfter) -> Result<Self, Error> {
        let DayOfYear { month, day } = month_number(start)
            .map(|month| DayOfYear { month, day: 1 })
            .or_else(|| DayOfYear::parse(start))
            // Most years don't have a 29 February to start on.
            .filter(|start| (start.month, start.day) != (2, 29))
            .ok_or_else(|| Error::InvalidMonth(start.to_owned()))?;
        Ok(Self {
            first_month: month,
            first_day: day,
            offset: match named_after {
                // A year that starts on 1 January also ends in the year it starts in.
                NamedAfter::End if (month, day) != (1, 1) => -1,
                NamedAfter::Start | NamedAfter::End => 0,
            },
        })
    }

    /// The dates from one month of a year to another, counted from 1 for the first month of the
    /// year. Returns `None` when they are outside the years 0000 to 9999.
    pub(crate) fn months(self, year: i16, first: i8, last: i8) -> Option<Span> {
        let month = |number: i8| {
            let index = self.first_month - 1 + number - 1;
            let year = year + self.offset + i16::from(index / 12);
            Date::new(year, index % 12 + 1, 1).ok()
        };
        // The day that a month starts on, or the last day of a shorter calendar month.
        let start = |number: i8| {
            let month = month(number)?;
            let day = self.first_day.min(month.days_in_month());
            month.with().day(day).build().ok()
        };

        let first = start(first).filter(|date| date.year() >= 0)?;
        let last = if self.first_day == 1 {
            // The day after can be in the year 10000, which a date can't hold.
            month(last)?.last_of_month()
        } else {
            start(last + 1)?.yesterday().ok()?
        };
        Some(Span { first, last })
    }
}
