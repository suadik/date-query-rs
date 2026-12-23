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

The crate is not on crates.io yet. Until then, add it from GitHub:

```sh
cargo add dates-query --git https://github.com/suadik/date-query-rs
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

Both ends are included. You can mix dates, months and years.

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

`except` works with every query and also accepts months and years.

# Accepted input

| Input | Examples |
| --- | --- |
| Day | `"tue"`, `"Tue"`, `"Tuesday"`, `"weekday"`, `"weekend"`, or a list such as `["mon", "wed"]` |
| Year | `"2020"`, `2020` |
| Month | `"mar 2020"`, `"Mar 2020"`, `"March 2020"` |
| Date | `"2020-03-10"`, or a `Date` |

Anything else returns an `Error` that says what is wrong.

# Differences from the npm package

- `in` is a reserved word in Rust, so `.in("dec 2026")` is `.within("dec 2026")`.
- There is no `get`: `dq.get.all("tue")` is `dq::all("tue")`.
- Results are `Date` values instead of strings.
- A month, year or date that is not recognised returns an error. In the npm package it matches nothing.

# Development

`cargo test` runs the tests, including the examples in the crate documentation.
