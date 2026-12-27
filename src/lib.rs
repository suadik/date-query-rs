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
//! Both ends are included. You can mix dates, months, quarters and years.
//!
//! **A quarter or half-year**
//!
//! ```rust
//! # use dates_query as dq;
//! let friday = dq::last("fri").within("q1 2027")?;    // 2027-03-26
//! let mondays = dq::count("mon").within("h1 2027")?;  // 26
//! # assert_eq!(friday.unwrap().to_string(), "2027-03-26");
//! # assert_eq!(mondays, 26);
//! # Ok::<(), dq::Error>(())
//! ```
//!
//! Quarters and half-years follow the calendar, so `q1` is January to March, unless you use a financial year.
//!
//! **A financial year**
//!
//! ```rust
//! # use dates_query as dq;
//! let finance = dq::financial_year("april", dq::NamedAfter::Start)?;
//!
//! let friday = finance.last("fri").within("q1 2027")?;   // 2027-06-25
//! let fridays = finance.count("fri").within(2027)?;      // 53, from April 2027 to March 2028
//! # assert_eq!(friday.unwrap().to_string(), "2027-06-25");
//! # assert_eq!(fridays, 53);
//! # Ok::<(), dq::Error>(())
//! ```
//!
//! Years, half-years and quarters then start in that month, also in `.except()` and `.holidays()`. Named months, such as `"mar 2027"`, stay in their calendar year.
//!
//! Use `NamedAfter::End` when 2027 is the year that ends in 2027, such as July 2026 to June 2027.
//!
//! For a year that starts on another day, such as the UK tax year, give the day:
//!
//! ```rust
//! # use dates_query as dq;
//! let uk = dq::financial_year("6 april", dq::NamedAfter::Start)?;
//!
//! let friday = uk.last("fri").within("q1 2027")?;   // 2027-07-02, in 6 April to 5 July
//! # assert_eq!(friday.unwrap().to_string(), "2027-07-02");
//! # Ok::<(), dq::Error>(())
//! ```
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
//! `except` works with every query and also accepts months, quarters, half-years and years.
//!
//! **Holidays that come back every year**
//!
//! ```rust
//! # use dates_query as dq;
//! let holidays = ["25 dec", "1 jan", "good friday", "easter monday"];
//!
//! let weekdays = dq::count("weekday").except(holidays).within(2027)?;         // 258
//! let next = dq::working_days().holidays(holidays).next("2027-03-25")?;       // 2027-03-30
//! # assert_eq!(weekdays, 258);
//! # assert_eq!(next.to_string(), "2027-03-30");
//! # Ok::<(), dq::Error>(())
//! ```
//!
//! Leave out the year to repeat a day every year. Holidays that move with Easter work by name: `"maundy thursday"`, `"good friday"`, `"easter sunday"`, `"easter monday"`, `"ascension day"`, `"whit monday"` and `"corpus christi"`. They follow the Western date of Easter, not the Orthodox one.
//!
//! These work in `.except()` and everywhere you add `.holidays()`. A holiday that falls on a weekend is not moved to a weekday, so add the replacement day yourself if your country has one.
//!
//! # Schedules
//!
//! Repeat a date for installments, payroll or subscriptions, and choose what happens on weekends and holidays. Give the first date, how often it repeats and how many dates you want.
//!
//! ```rust
//! # use dates_query as dq;
//! use dq::WorkingDay;
//!
//! let payments = dq::schedule("2027-01-31", "month", 6)
//!     .holidays(["2027-05-31"])
//!     .move_to(WorkingDay::Next)
//!     .list()?;
//!
//! for payment in &payments {
//!     println!("{}", payment.date); // 2027-02-01, 2027-03-01, 2027-03-31, 2027-04-30, 2027-06-01, 2027-06-30
//! }
//! # let dates: Vec<_> = payments.iter().map(|payment| payment.date.to_string()).collect();
//! # assert_eq!(dates, ["2027-02-01", "2027-03-01", "2027-03-31", "2027-04-30", "2027-06-01", "2027-06-30"]);
//! # Ok::<(), dq::Error>(())
//! ```
//!
//! Each result has the date by the rule (`due`), the date to use (`date`), and `moved()`, which tells whether they differ.
//!
//! - The interval is `"day"`, `"week"`, `"month"`, `"year"`, or several, such as `"2 weeks"`. A month without the day uses its last day.
//! - `.move_to(WorkingDay::Previous)` moves dates back instead. `.move_within_month()` does the same as `.move_to()`, but a date that would leave its month moves the other way.
//! - `.skip_days_off()` drops weekends and holidays and adds dates at the end to keep the count. `.skip_holidays()` drops only holidays.
//! - With none of these, dates stay where they fall.
//! - A schedule repeats on the day it starts. Add `.day(31)` to one that starts on 28 February when you mean the end of every month.
//! - Schedules use the weekend set by `with_weekend`: `local.schedule("2027-01-01", "month", 12)`.
//!
//! To repeat on a day of the week in each month, such as payday, use `.on()`:
//!
//! ```rust
//! # use dates_query as dq;
//! let paydays = dq::schedule("2027-01-01", "month", 3).on("last fri").list()?;
//! // due 2027-01-29, 2027-02-26 and 2027-03-26
//! # let dates: Vec<_> = paydays.iter().map(|payday| payday.date.to_string()).collect();
//! # assert_eq!(dates, ["2027-01-29", "2027-02-26", "2027-03-26"]);
//! # Ok::<(), dq::Error>(())
//! ```
//!
//! `.on()` takes `first`, `second`, `third`, `fourth` or `last`, then a day, `weekday` or `weekend`. The schedule begins on the first such day that is not before its start.
//!
//! To find the next payment, use `.next()`. It returns the first one after a date, or `None` when the schedule has ended:
//!
//! ```rust
//! # use dates_query as dq;
//! # use dq::WorkingDay;
//! let payments = dq::schedule("2027-01-31", "month", 12).move_to(WorkingDay::Next);
//!
//! payments.next("2027-02-10")?;   // due 2027-02-28, moved to 2027-03-01
//! # assert_eq!(payments.next("2027-02-10")?.unwrap().date.to_string(), "2027-03-01");
//! # Ok::<(), dq::Error>(())
//! ```
//!
//! # Calendar files
//!
//! Save a schedule as an `.ics` file, which opens in Google Calendar, Outlook and Apple Calendar. Each date is an all-day event.
//!
//! ```rust,no_run
//! # use dates_query as dq;
//! # use dq::WorkingDay;
//! let file = dq::schedule("2027-01-31", "month", 3)
//!     .move_to(WorkingDay::Next)
//!     .to_calendar("Installment {n} of {count}")?;
//!
//! std::fs::write("installments.ics", file)?;
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! To add a reminder or your own id, pass a [`CalendarEvent`]:
//!
//! ```rust
//! # use dates_query as dq;
//! let event = dq::CalendarEvent::new("Installment {n} of {count}")
//!     .reminder(1)          // 1 day before, at 9 in the morning
//!     .id("order-1042");    // tells the events of each schedule apart
//! # assert!(dq::schedule("2027-01-31", "month", 3).to_calendar(event).is_ok());
//! ```
//!
//! - Give each schedule its own id when several go in one calendar. Otherwise a calendar can take two with the same title and dates for one.
//! - Some calendar apps ignore reminders in files you import.
//! - The file is a snapshot. If the schedule changes, make a new one.
//!
//! # Billing periods
//!
//! Get the start, end and number of days of each period, for subscriptions and part-month charges.
//!
//! ```rust
//! # use dates_query as dq;
//! let periods = dq::billing_periods("2027-01-15", "month", 3).list()?;
//!
//! for period in &periods {
//!     println!("{} to {}, {} days", period.start, period.end, period.days);
//! }
//! // 2027-01-15 to 2027-02-14, 31 days
//! // 2027-02-15 to 2027-03-14, 28 days
//! // 2027-03-15 to 2027-04-14, 31 days
//! # assert_eq!(periods[2].end.to_string(), "2027-04-14");
//! # assert_eq!(periods[1].days, 28);
//! # Ok::<(), dq::Error>(())
//! ```
//!
//! To charge for part of a period, use `.share_from()` when a customer joins and `.share_to()` when they leave:
//!
//! ```rust
//! # use dates_query as dq;
//! let monthly = dq::billing_periods("2027-01-01", "month", 3);
//!
//! let joined = monthly.share_from("2027-01-22")?;   // 10 of 31 days
//! let charge = 50.0 * joined.share();               // 16.129...
//!
//! let left = monthly.share_to("2027-02-07")?;       // 7 of 28 days
//! let charge = 50.0 * left.share();                 // 12.5
//! # assert_eq!((joined.days, joined.of), (10, 31));
//! # assert_eq!((left.days, left.of), (7, 28));
//! # assert_eq!(charge, 12.5);
//! # Ok::<(), dq::Error>(())
//! ```
//!
//! - The date you pass counts as a day used, so `.share_to()` takes the customer's last day.
//! - `.share_between()` takes both dates, for a customer who joins and leaves in the same period.
//! - `.share()` is not rounded. Round the charge, not the share.
//! - A date outside the periods returns an error.
//!
//! # Invoice due dates
//!
//! Set your payment terms once, then ask for the due date of each invoice.
//!
//! ```rust
//! # use dates_query as dq;
//! let terms = dq::payment_terms("30 days")
//!     .holidays(["2027-02-15"])
//!     .move_to(dq::WorkingDay::Next);
//!
//! terms.due_date("2027-01-15")?;   // 2027-02-16
//! # assert_eq!(terms.due_date("2027-01-15")?.to_string(), "2027-02-16");
//! # Ok::<(), dq::Error>(())
//! ```
//!
//! Use `"30 days from month end"` to count from the end of the month the invoice is in. Without `.move_to()`, due dates stay where they fall.
//!
//! # Working days
//!
//! Count in working days for deliveries and support deadlines.
//!
//! ```rust
//! # use dates_query as dq;
//! let work = dq::working_days().holidays(["2026-12-25"]);
//!
//! work.add("2026-12-23", 5)?;           // 2026-12-31
//! work.add("2026-12-31", -5)?;          // 2026-12-23
//! work.next("2026-12-24")?;             // 2026-12-28
//! work.previous("2026-12-28")?;         // 2026-12-24
//! work.is_working_day("2026-12-25")?;   // false
//! # assert_eq!(work.add("2026-12-23", 5)?.to_string(), "2026-12-31");
//! # assert_eq!(work.add("2026-12-31", -5)?.to_string(), "2026-12-23");
//! # assert_eq!(work.next("2026-12-24")?.to_string(), "2026-12-28");
//! # assert_eq!(work.previous("2026-12-28")?.to_string(), "2026-12-24");
//! # assert!(!work.is_working_day("2026-12-25")?);
//! # Ok::<(), dq::Error>(())
//! ```
//!
//! Counting starts on the day after the date you pass. Working days use the weekend set by `with_weekend`: `local.working_days()`.
//!
//! # Accepted input
//!
//! | Input | Examples |
//! | --- | --- |
//! | Day | `"tue"`, `"Tue"`, `"Tuesday"`, `"weekday"`, `"weekend"`, or a list such as `["mon", "wed"]` |
//! | Year | `"2020"`, `2020` |
//! | Half-year | `"h1 2020"`, `"H2 2020"` |
//! | Quarter | `"q1 2020"`, `"Q4 2020"` |
//! | Month | `"mar 2020"`, `"Mar 2020"`, `"March 2020"` |
//! | Date | `"2020-03-10"`, or a `Date` |
//! | Yearly holiday, only in `.except()` and `.holidays()` | `"25 dec"`, `"25 December"`, `"good friday"` |
//!
//! Anything else returns an `Error` that says what is wrong.

#![warn(missing_docs)]

mod billing_periods;
mod calendar;
mod days;
mod error;
mod financial_year;
mod ics;
mod names;
mod payment_terms;
mod period;
mod query;
mod repeat;
mod schedule;
mod working_days;
mod yearly_date;

pub use billing_periods::{BillingPeriod, BillingPeriods, PeriodShare};
pub use calendar::WorkingDay;
pub use days::Days;
pub use error::Error;
pub use financial_year::NamedAfter;
pub use ics::CalendarEvent;
pub use jiff::civil::Date;
pub use payment_terms::PaymentTerms;
pub use period::{Period, Periods};
pub use query::{DayQuery, RangeQuery};
pub use repeat::Interval;
pub use schedule::{Schedule, ScheduledDate};
pub use working_days::WorkingDays;

use calendar::Calendar;
use days::{DEFAULT_WEEKEND, DaySet};
use financial_year::Year;

/// Starts queries, schedules and the other calculations with chosen weekend days or a financial
/// year. Make one with [`with_weekend`] or [`financial_year`].
///
/// The default uses Saturday and Sunday, and years that start in January, the same as the functions of this crate.
#[derive(Clone, Copy, Debug)]
pub struct DateQuery {
    weekend: DaySet,
    year: Year,
}

impl Default for DateQuery {
    fn default() -> Self {
        Self {
            weekend: DEFAULT_WEEKEND,
            year: Year::CALENDAR,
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

    /// Repeat a date, such as a payment every month. Finish with [`list`](Schedule::list),
    /// [`next`](Schedule::next) or [`to_calendar`](Schedule::to_calendar).
    ///
    /// `start` is the first date, `every` is how often it repeats and `count` is how many dates to
    /// return.
    pub fn schedule(
        &self,
        start: impl Into<Period>,
        every: impl Into<Interval>,
        count: usize,
    ) -> Schedule {
        Schedule::new(start.into(), every.into(), count, self.calendar())
    }

    /// Split time into billing periods, such as a month each. Finish with
    /// [`list`](BillingPeriods::list), or [`share_from`](BillingPeriods::share_from) and the methods
    /// like it.
    ///
    /// `start` is the first day, `every` is how long each period is and `count` is how many to
    /// return. The weekend makes no difference to them.
    pub fn billing_periods(
        &self,
        start: impl Into<Period>,
        every: impl Into<Interval>,
        count: usize,
    ) -> BillingPeriods {
        BillingPeriods::new(start.into(), every.into(), count)
    }

    /// Work out when invoices are due, from `"30 days"` or `"30 days from month end"`. Finish with
    /// [`due_date`](PaymentTerms::due_date).
    pub fn payment_terms(&self, terms: impl AsRef<str>) -> PaymentTerms {
        PaymentTerms::new(terms.as_ref(), self.calendar())
    }

    /// Count forward or back in working days, which leave out weekends and any holidays you add.
    pub fn working_days(&self) -> WorkingDays {
        WorkingDays::new(self.calendar())
    }

    /// Make a copy that uses other weekend days, as [`with_weekend`] does.
    pub fn with_weekend(&self, days: impl Into<Days>) -> Result<Self, Error> {
        let weekend = days.into().resolve_weekend()?;
        Ok(Self { weekend, ..*self })
    }

    /// Make a copy whose years start in another month or on another day, as [`financial_year`]
    /// does.
    pub fn financial_year(
        &self,
        start: impl AsRef<str>,
        named_after: NamedAfter,
    ) -> Result<Self, Error> {
        let year = Year::new(start.as_ref(), named_after)?;
        Ok(Self { year, ..*self })
    }

    fn query<T>(
        &self,
        days: impl Into<Days>,
        pick: impl Fn(&mut dyn Iterator<Item = Date>) -> T + Send + Sync + 'static,
    ) -> DayQuery<T> {
        DayQuery::new(days.into().resolve(self.weekend), self.year, pick)
    }

    fn calendar(&self) -> Calendar {
        Calendar::new(self.weekend, self.year)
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

/// Repeat a date, such as a payment every month. Finish with [`list`](Schedule::list),
/// [`next`](Schedule::next) or [`to_calendar`](Schedule::to_calendar).
///
/// `start` is the first date, `every` is how often it repeats and `count` is how many dates to
/// return.
///
/// ```
/// use dates_query::WorkingDay;
///
/// let payments = dates_query::schedule("2027-01-31", "month", 12)
///     .move_to(WorkingDay::Next)
///     .list()?;
/// assert_eq!(payments[0].due.to_string(), "2027-01-31");
/// assert_eq!(payments[0].date.to_string(), "2027-02-01");
/// # Ok::<(), dates_query::Error>(())
/// ```
pub fn schedule(start: impl Into<Period>, every: impl Into<Interval>, count: usize) -> Schedule {
    DateQuery::default().schedule(start, every, count)
}

/// Split time into billing periods, such as a month each. Finish with
/// [`list`](BillingPeriods::list), or [`share_from`](BillingPeriods::share_from) and the methods
/// like it.
///
/// `start` is the first day, `every` is how long each period is and `count` is how many to return.
///
/// ```
/// let periods = dates_query::billing_periods("2027-01-15", "month", 12).list()?;
/// assert_eq!(periods[0].end.to_string(), "2027-02-14");
/// assert_eq!(periods[0].days, 31);
/// # Ok::<(), dates_query::Error>(())
/// ```
pub fn billing_periods(
    start: impl Into<Period>,
    every: impl Into<Interval>,
    count: usize,
) -> BillingPeriods {
    DateQuery::default().billing_periods(start, every, count)
}

/// Work out when invoices are due, from `"30 days"` or `"30 days from month end"`. Finish with
/// [`due_date`](PaymentTerms::due_date).
///
/// ```
/// let terms = dates_query::payment_terms("30 days").move_to(dates_query::WorkingDay::Next);
/// assert_eq!(terms.due_date("2027-01-15")?.to_string(), "2027-02-15");
/// # Ok::<(), dates_query::Error>(())
/// ```
pub fn payment_terms(terms: impl AsRef<str>) -> PaymentTerms {
    DateQuery::default().payment_terms(terms)
}

/// Count forward or back in working days, which leave out weekends and any holidays you add.
///
/// ```
/// let work = dates_query::working_days().holidays("2026-12-25");
/// assert_eq!(work.add("2026-12-23", 5)?.to_string(), "2026-12-31");
/// # Ok::<(), dates_query::Error>(())
/// ```
pub fn working_days() -> WorkingDays {
    DateQuery::default().working_days()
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
    DateQuery::default().with_weekend(days)
}

/// Start years, half-years and quarters in another month, so that `"q1 2027"` can be April to
/// June. Named months, such as `"mar 2027"`, stay in their calendar year.
///
/// `start` is a month, for a year that starts on its first day, or a day such as `"6 april"`.
/// Quarters and half-years then start on the same day of a month, or on the last day of a shorter
/// month. `named_after` says whether 2027 is the year that starts or ends in 2027.
///
/// Returns an error when the start is not recognised, or is 29 February.
///
/// ```
/// use dates_query::NamedAfter;
///
/// let finance = dates_query::financial_year("april", NamedAfter::Start)?;
/// let friday = finance.last("fri").within("q1 2027")?;
/// assert_eq!(friday.unwrap().to_string(), "2027-06-25");
/// # Ok::<(), dates_query::Error>(())
/// ```
pub fn financial_year(start: impl AsRef<str>, named_after: NamedAfter) -> Result<DateQuery, Error> {
    DateQuery::default().financial_year(start, named_after)
}
