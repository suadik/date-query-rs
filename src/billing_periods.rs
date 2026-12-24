use jiff::civil::Date;

use crate::error::Error;
use crate::period::{Period, read_date};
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

/// How much of a billing period is used.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct PeriodShare {
    /// The number of days used, including the first and last.
    pub days: u32,
    /// The number of days in the whole period.
    pub of: u32,
}

impl PeriodShare {
    /// `days` divided by `of`, to multiply the price by. It is not rounded.
    pub fn share(&self) -> f64 {
        f64::from(self.days) / f64::from(self.of)
    }
}

/// Billing periods that follow each other without gaps. Finish them with [`list`](Self::list),
/// or with [`share_from`](Self::share_from), [`share_to`](Self::share_to) or
/// [`share_between`](Self::share_between).
///
/// Invalid input, such as a misspelled interval, is returned as an error by the step that
/// finishes them.
#[derive(Clone, Debug)]
#[must_use = "billing periods do nothing until `list` or one of the `share` methods is called"]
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
        self.periods()?.collect()
    }

    /// How much of a period is used by a customer who joins on a date, from that day to the end of
    /// the period.
    ///
    /// ```
    /// let periods = dates_query::billing_periods("2027-01-01", "month", 3);
    /// let used = periods.share_from("2027-01-22")?;
    /// assert_eq!((used.days, used.of), (10, 31));
    /// # Ok::<(), dates_query::Error>(())
    /// ```
    pub fn share_from(&self, date: impl Into<Period>) -> Result<PeriodShare, Error> {
        let date = read_date(date)?;
        let period = self.period_of(date)?;
        period.share(date, period.end)
    }

    /// How much of a period is used by a customer who leaves on a date, from the start of the
    /// period to that day. The date is the last day used.
    ///
    /// ```
    /// let periods = dates_query::billing_periods("2027-01-01", "month", 3);
    /// let used = periods.share_to("2027-02-07")?;
    /// assert_eq!(used.share(), 0.25);
    /// # Ok::<(), dates_query::Error>(())
    /// ```
    pub fn share_to(&self, date: impl Into<Period>) -> Result<PeriodShare, Error> {
        let date = read_date(date)?;
        let period = self.period_of(date)?;
        period.share(period.start, date)
    }

    /// How much of a period is used by a customer who joins and leaves in it. Both days count as
    /// used.
    pub fn share_between(
        &self,
        from: impl Into<Period>,
        to: impl Into<Period>,
    ) -> Result<PeriodShare, Error> {
        let (start, end) = (read_date(from)?, read_date(to)?);
        if start > end {
            return Err(Error::InvalidRange { start, end });
        }
        let period = self.period_of(start)?;
        if end > period.end {
            return Err(Error::ShareAcrossPeriods);
        }
        period.share(start, end)
    }

    /// The period that a date is in.
    fn period_of(&self, date: Date) -> Result<BillingPeriod, Error> {
        for period in self.periods()? {
            let period = period?;
            if date < period.start {
                break;
            }
            if date <= period.end {
                return Ok(period);
            }
        }
        Err(Error::DateOutsidePeriods(date))
    }

    /// Works out the periods one at a time, in order.
    fn periods(&self) -> Result<impl Iterator<Item = Result<BillingPeriod, Error>>, Error> {
        let repeat = self.repeat.as_ref().map_err(Error::clone)?;
        if self.count == 0 {
            return Err(Error::InvalidCount);
        }

        let period = |index| {
            let start = repeat.date(index)?;
            let next = repeat.date(index + 1)?;
            Some(BillingPeriod {
                start,
                end: next.yesterday().ok()?,
                days: days_between(start, next)?,
            })
        };
        Ok((0..)
            .map(move |index| period(index).ok_or(Error::BillingPeriodOutOfRange))
            .take(self.count))
    }
}

impl BillingPeriod {
    /// The share from one date in the period to another, including both.
    fn share(self, first: Date, last: Date) -> Result<PeriodShare, Error> {
        let days = days_between(first, last).ok_or(Error::BillingPeriodOutOfRange)? + 1;
        Ok(PeriodShare {
            days,
            of: self.days,
        })
    }
}

/// The number of days from one date to a later one.
fn days_between(first: Date, last: Date) -> Option<u32> {
    let length = first.until(last).ok()?;
    Some(length.get_days().unsigned_abs())
}
