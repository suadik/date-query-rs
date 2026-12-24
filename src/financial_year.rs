use jiff::civil::Date;

use crate::error::Error;
use crate::names::month_number;
use crate::period::Span;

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
    /// What to add to the year in its name to get the calendar year it starts in.
    offset: i16,
}

impl Year {
    pub(crate) const CALENDAR: Self = Self {
        first_month: 1,
        offset: 0,
    };

    pub(crate) fn new(starts_in: &str, named_after: NamedAfter) -> Result<Self, Error> {
        let first_month =
            month_number(starts_in).ok_or_else(|| Error::InvalidMonth(starts_in.to_owned()))?;
        Ok(Self {
            first_month,
            offset: match named_after {
                // A year that starts in January also ends in the year it starts in.
                NamedAfter::End if first_month > 1 => -1,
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
        let first = month(first).filter(|date| date.year() >= 0)?;
        Some(Span {
            first,
            last: month(last)?.last_of_month(),
        })
    }
}
