use jiff::civil::Date;

use crate::days::DaySet;
use crate::error::Error;
use crate::period::{Periods, Span};

/// Which dates are days off: the weekend and any holidays.
#[derive(Clone, Debug)]
pub(crate) struct Calendar {
    weekend: DaySet,
    holidays: Vec<Span>,
}

impl Calendar {
    pub(crate) fn new(weekend: DaySet) -> Self {
        Self {
            weekend,
            holidays: Vec::new(),
        }
    }

    pub(crate) fn add_holidays(&mut self, periods: Periods) -> Result<(), Error> {
        self.holidays.extend(periods.spans()?);
        Ok(())
    }

    pub(crate) fn is_day_off(&self, date: Date) -> bool {
        self.weekend.contains(date) || self.is_holiday(date)
    }

    pub(crate) fn is_holiday(&self, date: Date) -> bool {
        self.holidays.iter().any(|span| span.contains(date))
    }
}
