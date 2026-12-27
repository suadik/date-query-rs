# Date-Query for Rust

Query dates in plain words, much like asking a database. This is the Rust version of the [dates-query](https://github.com/suadik/date-query) npm package.

```rust
use dates_query as dq;

fn main() -> Result<(), dq::Error> {
    let friday = dq::last("fri").within("dec 2026")?;

    assert_eq!(friday.unwrap().to_string(), "2026-12-25");
    Ok(())
}
```

# Installation

```sh
cargo add dates-query
```

It needs Rust 1.85 or later.

# Queries

Every query starts with what to find and ends with where to look. It returns a `Result`, so one `?` at the end is enough.

**Every matching date**

```rust
let tuesdays = dq::all("tue").within("mar 2020")?;

for date in &tuesdays {
    println!("{date}"); // 2020-03-03, 2020-03-10, 2020-03-17, 2020-03-24, 2020-03-31
}
```

Results are [`Date`](https://docs.rs/jiff/latest/jiff/civil/struct.Date.html) values from the [jiff](https://docs.rs/jiff) crate, so you can compare them and do date math. They print as YYYY-MM-DD.

**A range**

```rust
dq::all("tue").from(2019).to(2020)?;
dq::all("tue").from("feb 2019").to("jun 2020")?;
dq::all("tue").from("2020-03-10").to("2020-04-02")?;
```

Both ends are included. You can mix dates, months, quarters and years.

**A quarter or half-year**

```rust
let friday = dq::last("fri").within("q1 2027")?;    // 2027-03-26
let mondays = dq::count("mon").within("h1 2027")?;  // 26
```

Quarters and half-years follow the calendar, so `q1` is January to March, unless you use a financial year.

**A financial year**

```rust
let finance = dq::financial_year("april", dq::NamedAfter::Start)?;

let friday = finance.last("fri").within("q1 2027")?;   // 2027-06-25
let fridays = finance.count("fri").within(2027)?;      // 53, from April 2027 to March 2028
```

Years, half-years and quarters then start in that month, also in `.except()` and `.holidays()`. Named months, such as `"mar 2027"`, stay in their calendar year.

Use `NamedAfter::End` when 2027 is the year that ends in 2027, such as July 2026 to June 2027.

For a year that starts on another day, such as the UK tax year, give the day:

```rust
let uk = dq::financial_year("6 april", dq::NamedAfter::Start)?;

let friday = uk.last("fri").within("q1 2027")?;   // 2027-07-02, in 6 April to 5 July
```

**First, last or nth date**

```rust
let first = dq::first("mon").within("sep 2026")?;     // 2026-09-07
let last = dq::last("fri").within("dec 2026")?;       // 2026-12-25
let second = dq::nth(2, "tue").within("mar 2026")?;   // 2026-03-10
```

These return `None` when there is no match, such as a fifth Tuesday in a month with four.

**Several days**

```rust
dq::all(["mon", "wed"]).within("mar 2026")?;
dq::all("weekday").within("mar 2026")?;   // Monday to Friday
dq::all("weekend").within("mar 2026")?;   // Saturday and Sunday
```

**Choose the weekend days**

```rust
let local = dq::with_weekend(["fri", "sat"])?;

local.all("weekend").within("mar 2026")?;   // Friday and Saturday
local.all("weekday").within("mar 2026")?;   // Sunday to Thursday
```

**Count dates**

```rust
let fridays = dq::count("fri").within(2026)?;
assert_eq!(fridays, 52);
```

**Leave out dates**

```rust
let holidays = ["2026-12-24", "2026-12-25"];

let working_days = dq::count("weekday").except(holidays).within("dec 2026")?;
assert_eq!(working_days, 21);
```

`except` works with every query and also accepts months, quarters, half-years and years.

**Holidays that come back every year**

```rust
let holidays = ["25 dec", "1 jan", "good friday", "easter monday"];

let weekdays = dq::count("weekday").except(holidays).within(2027)?;         // 258
let next = dq::working_days().holidays(holidays).next("2027-03-25")?;       // 2027-03-30
```

Leave out the year to repeat a day every year. Holidays that move with Easter work by name: `"maundy thursday"`, `"good friday"`, `"easter sunday"`, `"easter monday"`, `"ascension day"`, `"whit monday"` and `"corpus christi"`. They follow the Western date of Easter, not the Orthodox one.

These work in `.except()` and everywhere you add `.holidays()`. A holiday that falls on a weekend is not moved to a weekday, so add the replacement day yourself if your country has one.

# Schedules

Repeat a date for installments, payroll or subscriptions, and choose what happens on weekends and holidays. Give the first date, how often it repeats and how many dates you want.

```rust
use dq::WorkingDay;

let payments = dq::schedule("2027-01-31", "month", 6)
    .holidays(["2027-05-31"])
    .move_to(WorkingDay::Next)
    .list()?;

for payment in &payments {
    println!("{}", payment.date); // 2027-02-01, 2027-03-01, 2027-03-31, 2027-04-30, 2027-06-01, 2027-06-30
}
```

Each result has the date by the rule (`due`), the date to use (`date`), and `moved()`, which tells whether they differ.

- The interval is `"day"`, `"week"`, `"month"`, `"year"`, or several, such as `"2 weeks"`. A month without the day uses its last day.
- `.move_to(WorkingDay::Previous)` moves dates back instead. `.move_within_month()` does the same as `.move_to()`, but a date that would leave its month moves the other way.
- `.skip_days_off()` drops weekends and holidays and adds dates at the end to keep the count. `.skip_holidays()` drops only holidays.
- With none of these, dates stay where they fall.
- A schedule repeats on the day it starts. Add `.day(31)` to one that starts on 28 February when you mean the end of every month.
- Schedules use the weekend set by `with_weekend`: `local.schedule("2027-01-01", "month", 12)`.

To repeat on a day of the week in each month, such as payday, use `.on()`:

```rust
let paydays = dq::schedule("2027-01-01", "month", 3).on("last fri").list()?;
// due 2027-01-29, 2027-02-26 and 2027-03-26
```

`.on()` takes `first`, `second`, `third`, `fourth` or `last`, then a day, `weekday` or `weekend`. The schedule begins on the first such day that is not before its start.

To find the next payment, use `.next()`. It returns the first one after a date, or `None` when the schedule has ended:

```rust
let payments = dq::schedule("2027-01-31", "month", 12).move_to(WorkingDay::Next);

payments.next("2027-02-10")?;   // due 2027-02-28, moved to 2027-03-01
```

# Calendar files

Save a schedule as an `.ics` file, which opens in Google Calendar, Outlook and Apple Calendar. Each date is an all-day event.

```rust
let file = dq::schedule("2027-01-31", "month", 3)
    .move_to(WorkingDay::Next)
    .to_calendar("Installment {n} of {count}")?;

std::fs::write("installments.ics", file)?;
```

To add a reminder or your own id, pass a `CalendarEvent`:

```rust
let event = dq::CalendarEvent::new("Installment {n} of {count}")
    .reminder(1)          // 1 day before, at 9 in the morning
    .id("order-1042");    // tells the events of each schedule apart
```

- Give each schedule its own id when several go in one calendar. Otherwise a calendar can take two with the same title and dates for one.
- Some calendar apps ignore reminders in files you import.
- The file is a snapshot. If the schedule changes, make a new one.

# Billing periods

Get the start, end and number of days of each period, for subscriptions and part-month charges.

```rust
let periods = dq::billing_periods("2027-01-15", "month", 3).list()?;

for period in &periods {
    println!("{} to {}, {} days", period.start, period.end, period.days);
}
// 2027-01-15 to 2027-02-14, 31 days
// 2027-02-15 to 2027-03-14, 28 days
// 2027-03-15 to 2027-04-14, 31 days
```

To charge for part of a period, use `.share_from()` when a customer joins and `.share_to()` when they leave:

```rust
let monthly = dq::billing_periods("2027-01-01", "month", 3);

let joined = monthly.share_from("2027-01-22")?;   // 10 of 31 days
let charge = 50.0 * joined.share();               // 16.129...

let left = monthly.share_to("2027-02-07")?;       // 7 of 28 days
let charge = 50.0 * left.share();                 // 12.5
```

- The date you pass counts as a day used, so `.share_to()` takes the customer's last day.
- `.share_between()` takes both dates, for a customer who joins and leaves in the same period.
- `.share()` is not rounded. Round the charge, not the share.
- A date outside the periods returns an error.

# Invoice due dates

Set your payment terms once, then ask for the due date of each invoice.

```rust
let terms = dq::payment_terms("30 days")
    .holidays(["2027-02-15"])
    .move_to(dq::WorkingDay::Next);

terms.due_date("2027-01-15")?;   // 2027-02-16
```

Use `"30 days from month end"` to count from the end of the month the invoice is in. Without `.move_to()`, due dates stay where they fall.

# Working days

Count in working days for deliveries and support deadlines.

```rust
let work = dq::working_days().holidays(["2026-12-25"]);

work.add("2026-12-23", 5)?;           // 2026-12-31
work.add("2026-12-31", -5)?;          // 2026-12-23
work.next("2026-12-24")?;             // 2026-12-28
work.previous("2026-12-28")?;         // 2026-12-24
work.is_working_day("2026-12-25")?;   // false
```

Counting starts on the day after the date you pass. Working days use the weekend set by `with_weekend`: `local.working_days()`.

# Accepted input

| Input | Examples |
| --- | --- |
| Day | `"tue"`, `"Tue"`, `"Tuesday"`, `"weekday"`, `"weekend"`, or a list such as `["mon", "wed"]` |
| Year | `"2020"`, `2020` |
| Half-year | `"h1 2020"`, `"H2 2020"` |
| Quarter | `"q1 2020"`, `"Q4 2020"` |
| Month | `"mar 2020"`, `"Mar 2020"`, `"March 2020"` |
| Date | `"2020-03-10"`, or a `Date` |
| Yearly holiday, only in `.except()` and `.holidays()` | `"25 dec"`, `"25 December"`, `"good friday"` |

Anything else returns an `Error` that says what is wrong.

# Differences from the npm package

- `in` is a reserved word in Rust, so `.in("dec 2026")` is `.within("dec 2026")`.
- There is no `get`: `dq.get.all("tue")` is `dq::all("tue")`.
- Results are `Date` values instead of strings.
- A period that is not recognised returns an error. In the npm package it matches nothing.
- `dq.schedule({ start, every, count })` is `dq::schedule(start, every, count)`, and its `day` option is `.day(31)`.
- Its `on` option is `.on("last fri")`.
- `dq.billingPeriods({ start, every, count })` is `dq::billing_periods(start, every, count)`.
- `.share({ from })` is `.share_from(date)`, `.share({ to })` is `.share_to(date)`, and with both it is `.share_between(from, to)`. In the result, `share` is a method, `share()`.
- `dq.financialYear({ startsIn, namedAfter })` is `dq::financial_year(starts_in, named_after)`, and always needs both.
- `dq.paymentTerms(terms).dueDate(date)` is `dq::payment_terms(terms).due_date(date)`.
- `.moveTo('next working day')` is `.move_to(WorkingDay::Next)`, and with `sameMonth` it is `.move_within_month(WorkingDay::Next)`.
- `.toCalendar({ title, reminder, id })` is `.to_calendar(title)`, or `.to_calendar(CalendarEvent::new(title).reminder(1).id(id))`.
- `moved` is a method, `moved()`.
- `.isWorkingDay()` is `.is_working_day()`, and an invalid working-day holiday is returned as an error by the method that takes a date.
- Invalid input to a schedule, billing periods or payment terms is returned as an error by the step that finishes it, such as `.list()` or `.due_date()`, instead of thrown by the step that has it.

# Development

`cargo test` runs the tests, including the examples in the crate documentation.
