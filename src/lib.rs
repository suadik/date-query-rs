//! # Date-Query
//!
//! Query dates in plain words, much like asking a database.
//!
//! ```rust
//! use dates_query as dq;
//!
//! fn main() -> Result<(), dq::Error> {
//!     let friday = dq::last("fri").within("dec 2026")?;
//!
//!     assert_eq!(friday.unwrap().to_string(), "2026-12-25");
//!     Ok(())
//! }
//! ```
//!
//! # Queries
//!
//! Every query starts with what to find and ends with where to look. It returns a `Result`, so one `?` at the end is enough.
//!
//! **Every matching date**
//!
//! ```rust
//! # use dates_query as dq;
//! let tuesdays = dq::all("tue").within("mar 2020")?;
//!
//! for date in &tuesdays {
//!     println!("{date}"); // 2020-03-03, 2020-03-10, 2020-03-17, 2020-03-24, 2020-03-31
//! }
//! # assert_eq!(tuesdays.len(), 5);
//! # Ok::<(), dq::Error>(())
//! ```
//!
//! Results are [`Date`] values from the [jiff](https://docs.rs/jiff) crate, so you can compare them and do date math. They print as YYYY-MM-DD.
//!
//! **A range**
//!
//! ```rust
//! # use dates_query as dq;
//! dq::all("tue").from(2019).to(2020)?;
//! dq::all("tue").from("feb 2019").to("jun 2020")?;
//! dq::all("tue").from("2020-03-10").to("2020-04-02")?;
//! # Ok::<(), dq::Error>(())
//! ```
//!
//! Both ends are included. You can mix dates, months and years.
//!
//! **First, last or nth date**
//!
//! ```rust
//! # use dates_query as dq;
//! # let text = |date: Option<dq::Date>| date.unwrap().to_string();
//! let first = dq::first("mon").within("sep 2026")?;     // 2026-09-07
//! let last = dq::last("fri").within("dec 2026")?;       // 2026-12-25
//! let second = dq::nth(2, "tue").within("mar 2026")?;   // 2026-03-10
//! # assert_eq!(text(first), "2026-09-07");
//! # assert_eq!(text(last), "2026-12-25");
//! # assert_eq!(text(second), "2026-03-10");
//! # Ok::<(), dq::Error>(())
//! ```
//!
//! These return `None` when there is no match, such as a fifth Tuesday in a month with four.
//!
//! **Several days**
//!
//! ```rust
//! # use dates_query as dq;
//! dq::all(["mon", "wed"]).within("mar 2026")?;
//! dq::all("weekday").within("mar 2026")?;   // Monday to Friday
//! dq::all("weekend").within("mar 2026")?;   // Saturday and Sunday
//! # Ok::<(), dq::Error>(())
//! ```
//!
//! **Choose the weekend days**
//!
//! ```rust
//! # use dates_query as dq;
//! let local = dq::with_weekend(["fri", "sat"])?;
//!
//! local.all("weekend").within("mar 2026")?;   // Friday and Saturday
//! local.all("weekday").within("mar 2026")?;   // Sunday to Thursday
//! # Ok::<(), dq::Error>(())
//! ```
//!
//! **Count dates**
//!
//! ```rust
//! # use dates_query as dq;
//! let fridays = dq::count("fri").within(2026)?;
//! assert_eq!(fridays, 52);
//! # Ok::<(), dq::Error>(())
//! ```
//!
//! **Leave out dates**
//!
//! ```rust
//! # use dates_query as dq;
//! let holidays = ["2026-12-24", "2026-12-25"];
//!
//! let working_days = dq::count("weekday").except(holidays).within("dec 2026")?;
//! assert_eq!(working_days, 21);
//! # Ok::<(), dq::Error>(())
//! ```
//!
//! `except` works with every query and also accepts months and years.
//!
//! # Accepted input
//!
//! | Input | Examples |
//! | --- | --- |
//! | Day | `"tue"`, `"Tue"`, `"Tuesday"`, `"weekday"`, `"weekend"`, or a list such as `["mon", "wed"]` |
//! | Year | `"2020"`, `2020` |
//! | Month | `"mar 2020"`, `"Mar 2020"`, `"March 2020"` |
//! | Date | `"2020-03-10"`, or a `Date` |
//!
//! Anything else returns an `Error` that says what is wrong.

#![warn(missing_docs)]

mod days;
mod error;
mod names;
mod period;
mod query;

pub use days::Days;
pub use error::Error;
pub use jiff::civil::Date;
pub use period::{Period, Periods};
pub use query::{DayQuery, RangeQuery};

use days::{DEFAULT_WEEKEND, DaySet};

/// Starts queries that use chosen weekend days. Make one with [`with_weekend`].
///
/// The default uses Saturday and Sunday, the same as the functions of this crate.
#[derive(Clone, Copy, Debug)]
pub struct DateQuery {
    weekend: DaySet,
}

impl Default for DateQuery {
    fn default() -> Self {
        Self {
            weekend: DEFAULT_WEEKEND,
        }
    }
}

impl DateQuery {
    /// Find every matching date, in order.
    pub fn all(&self, days: impl Into<Days>) -> DayQuery<Vec<Date>> {
        self.query(days, |dates| dates.collect())
    }

    /// Find the first matching date, or `None` when there is none.
    pub fn first(&self, days: impl Into<Days>) -> DayQuery<Option<Date>> {
        self.query(days, |dates| dates.next())
    }

    /// Find the last matching date, or `None` when there is none.
    pub fn last(&self, days: impl Into<Days>) -> DayQuery<Option<Date>> {
        self.query(days, |dates| dates.last())
    }

    /// Find the nth matching date, counting from 1, or `None` when there are fewer.
    ///
    /// The query returns [`Error::InvalidNth`] when `n` is 0.
    pub fn nth(&self, n: usize, days: impl Into<Days>) -> DayQuery<Option<Date>> {
        match n.checked_sub(1) {
            Some(index) => self.query(days, move |dates| dates.nth(index)),
            None => DayQuery::invalid(Error::InvalidNth),
        }
    }

    /// Count the matching dates.
    pub fn count(&self, days: impl Into<Days>) -> DayQuery<usize> {
        self.query(days, |dates| dates.count())
    }

    fn query<T>(
        &self,
        days: impl Into<Days>,
        pick: impl Fn(&mut dyn Iterator<Item = Date>) -> T + Send + Sync + 'static,
    ) -> DayQuery<T> {
        DayQuery::new(days.into().resolve(self.weekend), pick)
    }
}

/// Find every matching date, in order.
///
/// ```
/// let tuesdays = dates_query::all("tue").within("mar 2020")?;
/// assert_eq!(tuesdays.len(), 5);
/// assert_eq!(tuesdays[0].to_string(), "2020-03-03");
/// # Ok::<(), dates_query::Error>(())
/// ```
pub fn all(days: impl Into<Days>) -> DayQuery<Vec<Date>> {
    DateQuery::default().all(days)
}

/// Find the first matching date, or `None` when there is none.
pub fn first(days: impl Into<Days>) -> DayQuery<Option<Date>> {
    DateQuery::default().first(days)
}

/// Find the last matching date, or `None` when there is none.
pub fn last(days: impl Into<Days>) -> DayQuery<Option<Date>> {
    DateQuery::default().last(days)
}

/// Find the nth matching date, counting from 1, or `None` when there are fewer.
///
/// The query returns [`Error::InvalidNth`] when `n` is 0.
pub fn nth(n: usize, days: impl Into<Days>) -> DayQuery<Option<Date>> {
    DateQuery::default().nth(n, days)
}

/// Count the matching dates.
pub fn count(days: impl Into<Days>) -> DayQuery<usize> {
    DateQuery::default().count(days)
}

/// Use other weekend days, such as `["fri", "sat"]`. `"weekday"` becomes every other day.
///
/// Returns an error when a day is not recognised, or when the days are none or all of the week.
///
/// ```
/// let local = dates_query::with_weekend(["fri", "sat"])?;
/// assert_eq!(local.count("weekend").within("mar 2026")?, 8);
/// # Ok::<(), dates_query::Error>(())
/// ```
pub fn with_weekend(days: impl Into<Days>) -> Result<DateQuery, Error> {
    let weekend = days.into().resolve_weekend()?;
    Ok(DateQuery { weekend })
}
