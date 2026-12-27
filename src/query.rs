use std::fmt;
use std::iter;
use std::sync::Arc;

use jiff::civil::Date;

use crate::days::DaySet;
use crate::error::Error;
use crate::financial_year::Year;
use crate::period::{Exclusion, Period, Periods, Span};

/// Turns the matching dates into the result of a query.
type Pick<T> = Arc<dyn Fn(&mut dyn Iterator<Item = Date>) -> T + Send + Sync>;

/// Which dates to look for. Finish it with [`within`](Self::within), or with
/// [`from`](Self::from) and [`to`](RangeQuery::to).
///
/// A query can be used more than once. Invalid input to an earlier step, such as a misspelled day,
/// is returned as an error by the last step.
#[must_use = "a query does nothing until `within`, or `from` and `to`, are called"]
pub struct DayQuery<T>(Result<Search<T>, Error>);

struct Search<T> {
    days: DaySet,
    year: Year,
    exclusions: Vec<Exclusion>,
    pick: Pick<T>,
}

impl<T> DayQuery<T> {
    pub(crate) fn new(
        days: Result<DaySet, Error>,
        year: Year,
        pick: impl Fn(&mut dyn Iterator<Item = Date>) -> T + Send + Sync + 'static,
    ) -> Self {
        Self(days.map(|days| Search {
            days,
            year,
            exclusions: Vec::new(),
            pick: Arc::new(pick),
        }))
    }

    pub(crate) fn invalid(error: Error) -> Self {
        Self(Err(error))
    }

    /// Search one year (`2020`), one half-year (`"h1 2020"`), one quarter (`"q1 2020"`), one month
    /// (`"mar 2020"`) or one date (`"2020-03-10"`).
    pub fn within(&self, period: impl Into<Period>) -> Result<T, Error> {
        let search = self.0.as_ref().map_err(Error::clone)?;
        Ok(search.run(period.into().span(search.year)?))
    }

    /// Start of the range, inclusive: a year (`2019`), a month (`"feb 2019"`) or a date
    /// (`"2019-02-10"`).
    pub fn from(&self, start: impl Into<Period>) -> RangeQuery<T> {
        RangeQuery {
            query: self.clone(),
            start: start.into(),
        }
    }

    /// Leave out dates, such as holidays. Use `"25 dec"` or `"good friday"` for one that comes back
    /// every year. Whole months and years can be left out too.
    ///
    /// This makes a new query and doesn't change the original.
    pub fn except(&self, periods: impl Into<Periods>) -> Self {
        let mut query = self.clone();
        if let Ok(search) = &mut query.0 {
            match periods.into().exclusions(search.year) {
                Ok(exclusions) => search.exclusions.extend(exclusions),
                Err(error) => return Self::invalid(error),
            }
        }
        query
    }
}

impl<T> Search<T> {
    fn run(&self, span: Span) -> T {
        let mut dates = iter::successors(Some(span.first), |date| date.tomorrow().ok())
            .take_while(|date| *date <= span.last)
            .filter(|date| self.days.contains(*date))
            .filter(|date| {
                !self
                    .exclusions
                    .iter()
                    .any(|exclusion| exclusion.matches(*date))
            });
        (self.pick)(&mut dates)
    }
}

// Derived versions of these traits would ask for them on `T` too.
impl<T> Clone for DayQuery<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<T> Clone for Search<T> {
    fn clone(&self) -> Self {
        Self {
            days: self.days,
            year: self.year,
            exclusions: self.exclusions.clone(),
            pick: Arc::clone(&self.pick),
        }
    }
}

impl<T> fmt::Debug for DayQuery<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0 {
            Ok(search) => f
                .debug_struct("DayQuery")
                .field("days", &search.days)
                .field("year", &search.year)
                .field("exclusions", &search.exclusions)
                .finish_non_exhaustive(),
            Err(error) => f.debug_tuple("DayQuery").field(error).finish(),
        }
    }
}

/// A query that has the start of its range. Finish it with [`to`](Self::to).
#[derive(Clone, Debug)]
#[must_use = "a query does nothing until `to` is called"]
pub struct RangeQuery<T> {
    query: DayQuery<T>,
    start: Period,
}

impl<T> RangeQuery<T> {
    /// End of the range, inclusive: a year (`2020`), a month (`"mar 2020"`) or a date
    /// (`"2020-03-10"`).
    pub fn to(self, end: impl Into<Period>) -> Result<T, Error> {
        let search = self.query.0?;
        let start = self.start.span(search.year)?.first;
        let end = end.into().span(search.year)?.last;

        if start > end {
            return Err(Error::InvalidRange { start, end });
        }
        Ok(search.run(Span {
            first: start,
            last: end,
        }))
    }
}
