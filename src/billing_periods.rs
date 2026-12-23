use jiff::civil::Date;

use crate::error::Error;
use crate::period::Period;
use crate::repeat::{Interval, Repeat};

/// One billing period.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct BillingPeriod {
    /// The first day.
    pub start: Date,
    /// The last day. The next period starts on the day after.
    pub end: Date,
    /// The number of days, including the first and last.
    pub days: u32,
}

/// Billing periods that follow each other without gaps. Finish them with [`list`](Self::list).
///
/// Invalid input, such as a misspelled interval, is returned as an error by `list`.
#[derive(Clone, Debug)]
#[must_use = "billing periods do nothing until `list` is called"]
pub struct BillingPeriods {
    repeat: Result<Repeat, Error>,
    count: usize,
}

impl BillingPeriods {
    pub(crate) fn new(start: Period, every: Interval, count: usize) -> Self {
        Self {
            repeat: Repeat::new(start, every),
            count,
        }
    }

    /// Start periods on this day of the month, from 1 to 31, when the first month is too short to
    /// have it. Without it, every period starts on the same day as the first.
    ///
    /// ```
    /// let periods = dates_query::billing_periods("2027-02-28", "month", 2).day(31).list()?;
    /// assert_eq!(periods[1].start.to_string(), "2027-03-31");
    /// # Ok::<(), dates_query::Error>(())
    /// ```
    pub fn day(&self, day: u8) -> Self {
        let repeat = self.repeat.clone().and_then(|mut repeat| {
            repeat.set_day(day)?;
            Ok(repeat)
        });
        Self {
            repeat,
            count: self.count,
        }
    }

    /// Every period, in order.
    pub fn list(&self) -> Result<Vec<BillingPeriod>, Error> {
        let repeat = self.repeat.as_ref().map_err(Error::clone)?;
        if self.count == 0 {
            return Err(Error::InvalidCount);
        }

        let out_of_range = Error::BillingPeriodOutOfRange;
        let start_of = |index| repeat.date(index).ok_or(out_of_range.clone());
        let mut periods = Vec::new();
        let mut start = start_of(0)?;

        for index in 1.. {
            let next = start_of(index)?;
            let length = start.until(next).map_err(|_| out_of_range.clone())?;
            periods.push(BillingPeriod {
                start,
                end: next.yesterday().map_err(|_| out_of_range.clone())?,
                days: length.get_days().unsigned_abs(),
            });
            if periods.len() == self.count {
                break;
            }
            start = next;
        }
        Ok(periods)
    }
}
