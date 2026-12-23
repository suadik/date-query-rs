use dates_query as dq;
use dq::{Date, Error};

const DAYS: [&str; 7] = ["sun", "mon", "tue", "wed", "thu", "fri", "sat"];
const MONTHS: [&str; 12] = [
    "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
];

fn date(text: &str) -> Date {
    text.parse().unwrap()
}

fn dates(texts: &[&str]) -> Vec<Date> {
    texts.iter().map(|text| date(text)).collect()
}

/// Every date from 2015 to 2026 as (year, month, day, day of the week). Months are numbered from 0.
/// It counts days itself, so that it doesn't depend on the date library.
fn calendar() -> Vec<(i32, usize, i32, usize)> {
    let mut calendar = Vec::new();
    let mut weekday = 4; // 2015-01-01 was a Thursday.
    for year in 2015..2027 {
        let february = if year % 4 == 0 { 29 } else { 28 };
        let lengths = [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
        for (month, length) in lengths.into_iter().enumerate() {
            for day in 1..=length {
                calendar.push((year, month, day, weekday));
                weekday = (weekday + 1) % 7;
            }
        }
    }
    calendar
}

/// The dates on some days of the week, from one month to another, as text.
fn expected(days: &[&str], start: (i32, usize), end: (i32, usize)) -> Vec<String> {
    calendar()
        .into_iter()
        .filter(|&(year, month, _, _)| (year, month) >= start && (year, month) <= end)
        .filter(|&(_, _, _, weekday)| days.contains(&DAYS[weekday]))
        .map(|(year, month, day, _)| format!("{year}-{:02}-{day:02}", month + 1))
        .collect()
}

fn texts(dates: Vec<Date>) -> Vec<String> {
    dates.iter().map(Date::to_string).collect()
}

#[test]
fn months_and_years_match_the_calendar() {
    for day in DAYS {
        for year in 2015..2027 {
            assert_eq!(
                texts(dq::all(day).within(year).unwrap()),
                expected(&[day], (year, 0), (year, 11))
            );

            for (m, name) in MONTHS.into_iter().enumerate() {
                let month = format!("{name} {year}");
                let dates = expected(&[day], (year, m), (year, m));

                assert_eq!(texts(dq::all(day).within(&month).unwrap()), dates);
                assert_eq!(dq::count(day).within(&month).unwrap(), dates.len());
                assert_eq!(
                    dq::first(day).within(&month).unwrap(),
                    dates.first().map(|text| date(text))
                );
                assert_eq!(
                    dq::last(day).within(&month).unwrap(),
                    dates.last().map(|text| date(text))
                );
                for n in 1..=6 {
                    assert_eq!(
                        dq::nth(n, day).within(&month).unwrap(),
                        dates.get(n - 1).map(|text| date(text))
                    );
                }
            }
        }
    }
}

#[test]
fn quarters_and_half_years_match_the_calendar() {
    let periods = [
        ("q1", 0, 2),
        ("q2", 3, 5),
        ("q3", 6, 8),
        ("q4", 9, 11),
        ("h1", 0, 5),
        ("h2", 6, 11),
    ];
    for year in [2024, 2026] {
        for (name, first, last) in periods {
            for day in DAYS {
                let dates = expected(&[day], (year, first), (year, last));
                for name in [name.to_owned(), name.to_uppercase()] {
                    let found = dq::all(day).within(format!("{name} {year}")).unwrap();
                    assert_eq!(texts(found), dates);
                }
            }
        }
    }

    let mondays = dq::all("mon");
    assert_eq!(
        mondays.from("q4 2026").to("h1 2027"),
        mondays.from("oct 2026").to("jun 2027")
    );
    assert_eq!(
        mondays.except("q1 2027").within("h1 2027"),
        mondays.within("q2 2027")
    );
}

#[test]
fn ranges_match_the_calendar() {
    let query = dq::all("tue");

    for (m, start) in MONTHS.into_iter().enumerate() {
        let start = format!("{start} 2019");
        assert_eq!(
            texts(query.from(&start).to(2020).unwrap()),
            expected(&["tue"], (2019, m), (2020, 11))
        );

        for (n, end) in MONTHS.into_iter().enumerate() {
            let end = format!("{end} 2020");
            assert_eq!(
                texts(query.from(&start).to(&end).unwrap()),
                expected(&["tue"], (2019, m), (2020, n))
            );
        }
    }
}

#[test]
fn exact_dates_include_both_ends() {
    let query = dq::all("tue");

    assert_eq!(
        query.from("2020-03-10").to("2020-03-24"),
        Ok(dates(&["2020-03-10", "2020-03-17", "2020-03-24"]))
    );
    assert_eq!(
        query.from("2020-03-11").to("2020-03-23"),
        Ok(dates(&["2020-03-17"]))
    );
    assert_eq!(query.within("2020-03-10"), Ok(dates(&["2020-03-10"])));
    assert_eq!(query.within("2020-03-11"), Ok(vec![]));
}

#[test]
fn mixes_dates_months_and_years() {
    assert_eq!(
        dq::all("tue").from("2020-03-18").to("Mar 2020"),
        Ok(dates(&["2020-03-24", "2020-03-31"]))
    );
    assert_eq!(
        dq::all("tue").from(2020).to(date("2020-01-14")),
        Ok(dates(&["2020-01-07", "2020-01-14"]))
    );
}

#[test]
fn reaches_the_first_and_last_supported_dates() {
    assert_eq!(dq::count(DAYS).within("0000"), Ok(366));
    assert_eq!(dq::last(DAYS).within(9999), Ok(Some(date("9999-12-31"))));
}

#[test]
fn accepts_names_in_any_case() {
    let full_days = [
        "Sunday",
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
    ];
    let full_months = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];

    for (full_day, day) in full_days.into_iter().zip(DAYS) {
        for (full_month, month) in full_months.into_iter().zip(MONTHS) {
            let expected = dq::all(day).within(format!("{month} 2020"));
            assert!(expected.is_ok());
            assert_eq!(
                dq::all(full_day).within(format!("{full_month} 2020")),
                expected
            );
            assert_eq!(
                dq::all(full_day.to_uppercase())
                    .within(format!("  {}   2020 ", full_month.to_uppercase())),
                expected
            );
        }
    }
}

#[test]
fn accepts_every_kind_of_list() {
    let expected = dq::all(["mon", "wed"]).within(2026);
    let days = vec!["mon".to_string(), "wed".to_string()];
    let array = ["mon", "wed"];
    assert_eq!(dq::all(array.as_slice()).within(2026), expected);
    assert_eq!(dq::all(&days).within(2026), expected);
    assert_eq!(dq::all(days.as_slice()).within(2026), expected);
    assert_eq!(dq::all(days).within(2026), expected);

    let mondays = dq::all("mon");
    let expected = mondays.except(["2026-12-07", "2026-12-28"]).within(2026);
    let holidays = vec![date("2026-12-07"), date("2026-12-28")];
    assert_eq!(mondays.except(&holidays).within(2026), expected);
    assert_eq!(mondays.except(holidays.as_slice()).within(2026), expected);
    assert_eq!(mondays.except(holidays).within(2026), expected);
}

#[test]
fn combines_days_and_groups_without_duplicates() {
    assert_eq!(
        dq::all(["Weekend", "Monday", "mon", "SUN"])
            .from("2026-12-21")
            .to("2026-12-28"),
        Ok(dates(&[
            "2026-12-21",
            "2026-12-26",
            "2026-12-27",
            "2026-12-28"
        ]))
    );
    assert_eq!(
        texts(dq::all("weekday").within(2026).unwrap()),
        expected(&["mon", "tue", "wed", "thu", "fri"], (2026, 0), (2026, 11))
    );
    assert_eq!(dq::all(Vec::<String>::new()).within(2026), Ok(vec![]));
}

#[test]
fn leaves_out_dates_months_and_years() {
    let mondays = dq::all("mon");

    assert_eq!(
        mondays.except("2026-12-28").within("dec 2026"),
        Ok(dates(&["2026-12-07", "2026-12-14", "2026-12-21"]))
    );
    assert_eq!(
        mondays.except("dec 2026").from("nov 2026").to("dec 2026"),
        mondays.within("nov 2026")
    );
    assert_eq!(
        mondays.except(2026).from(2026).to(2027),
        mondays.within(2027)
    );
}

#[test]
fn adds_up_exceptions_without_changing_the_original_query() {
    let mondays = dq::all("mon");
    let some = mondays.except("2026-12-07");

    assert_eq!(
        some.except("2026-12-28").within("dec 2026"),
        Ok(dates(&["2026-12-14", "2026-12-21"]))
    );
    assert_eq!(some.within("dec 2026").unwrap().len(), 3);
    assert_eq!(mondays.within("dec 2026").unwrap().len(), 4);
}

#[test]
fn applies_exceptions_before_picking_or_counting() {
    let month = "dec 2026";

    assert_eq!(
        dq::first("mon").except("2026-12-07").within(month),
        Ok(Some(date("2026-12-14")))
    );
    assert_eq!(
        dq::last("fri").except("2026-12-25").within(month),
        Ok(Some(date("2026-12-18")))
    );
    assert_eq!(
        dq::nth(2, "mon").except("2026-12-07").within(month),
        Ok(Some(date("2026-12-21")))
    );
    assert_eq!(
        dq::count("weekday")
            .except(["2026-12-24", "2026-12-25"])
            .within(month),
        Ok(21)
    );
}

#[test]
fn uses_the_chosen_weekend() {
    let local = dq::with_weekend(["fri", "Saturday"]).unwrap();

    assert_eq!(
        texts(local.all("weekend").within(2026).unwrap()),
        expected(&["fri", "sat"], (2026, 0), (2026, 11))
    );
    assert_eq!(
        texts(local.all("weekday").within(2026).unwrap()),
        expected(&["sun", "mon", "tue", "wed", "thu"], (2026, 0), (2026, 11))
    );
    assert_eq!(
        local.first("weekend").within("mar 2026"),
        Ok(Some(date("2026-03-06")))
    );
    assert_eq!(
        local.last("weekday").within("mar 2026"),
        Ok(Some(date("2026-03-31")))
    );
    assert_eq!(
        local.nth(2, "weekend").within("mar 2026"),
        Ok(Some(date("2026-03-07")))
    );
    assert_eq!(
        local
            .count("weekend")
            .except("2026-03-06")
            .within("mar 2026"),
        Ok(7)
    );

    let one_day = dq::with_weekend("fri").unwrap();
    assert_eq!(
        one_day.all("weekend").within(2026),
        dq::all("fri").within(2026)
    );
}

#[test]
fn rejects_an_invalid_weekend() {
    for days in [vec![], DAYS.to_vec()] {
        assert_eq!(dq::with_weekend(days).unwrap_err(), Error::InvalidWeekend);
    }
    assert_eq!(
        dq::with_weekend("weekend").unwrap_err(),
        Error::InvalidDay("weekend".into())
    );
}

#[test]
fn rejects_invalid_days() {
    for day in ["tues", "", " tue", "tüe"] {
        assert_eq!(
            dq::all(["mon", day]).within(2026),
            Err(Error::InvalidDay(day.into()))
        );
    }
    assert_eq!(dq::nth(0, "tue").within(2026), Err(Error::InvalidNth));
}

#[test]
fn rejects_invalid_periods() {
    let periods = [
        "",
        "hello",
        "sept 2020",
        "mar",
        "mar 20",
        "mar 2020 x",
        "202",
        "+202",
        "20200",
        "2020-03",
        "2020-3-1",
        "2020-02-30",
        "2021-02-29",
        "2020-13-01",
        "-2020-01-01",
        "2020-03-10-1",
        "２０２０",
        "q0 2020",
        "q5 2020",
        "h3 2020",
        "q 2020",
        "q1",
        "q1 20",
    ];
    for period in periods {
        let error = Error::InvalidPeriod(period.into());
        assert_eq!(dq::all("tue").within(period), Err(error.clone()));
        assert_eq!(dq::all("tue").from(period).to(2020), Err(error.clone()));
        assert_eq!(dq::all("tue").from(2020).to(period), Err(error.clone()));
        assert_eq!(dq::all("tue").except(period).within(2020), Err(error));
    }
    for year in [-2020, 0, 999, 10_000] {
        assert_eq!(
            dq::all("tue").within(year),
            Err(Error::InvalidPeriod(year.to_string()))
        );
    }
}

#[test]
fn rejects_a_range_that_ends_before_it_starts() {
    assert_eq!(
        dq::all("tue").from("mar 2020").to("feb 2020"),
        Err(Error::InvalidRange {
            start: date("2020-03-01"),
            end: date("2020-02-29"),
        })
    );
}

#[test]
fn errors_explain_what_is_wrong() {
    let message = |result: Result<Vec<Date>, Error>| result.unwrap_err().to_string();

    assert_eq!(
        message(dq::all("tues").within(2026)),
        r#"invalid day "tues", use a name such as "tue" or "Tuesday""#
    );
    assert_eq!(
        message(dq::all("tue").from("2020-03-10").to("2020-03-09")),
        "invalid date range, 2020-03-09 is before the start date 2020-03-10"
    );
}

#[test]
fn queries_can_be_shared_between_threads() {
    fn check<T: Send + Sync + Clone>(_: &T) {}
    check(&dq::all("tue"));
    check(&dq::nth(2, "tue").from(2020));
}
