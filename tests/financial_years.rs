use dates_query as dq;
use dq::{Date, DateQuery, Error, NamedAfter};

const EVERY_DAY: [&str; 2] = ["weekday", "weekend"];

fn date(text: &str) -> Date {
    text.parse().unwrap()
}

fn april() -> DateQuery {
    dq::financial_year("april", NamedAfter::Start).unwrap()
}

/// The first and last date of 2027.
fn year(start: &str, named_after: NamedAfter) -> (Date, Date) {
    let finance = dq::financial_year(start, named_after).unwrap();
    limits(&finance, "2027")
}

/// The first and last date of a period.
fn limits(finance: &DateQuery, period: &str) -> (Date, Date) {
    (
        finance.first(EVERY_DAY).within(period).unwrap().unwrap(),
        finance.last(EVERY_DAY).within(period).unwrap().unwrap(),
    )
}

#[test]
fn starts_in_another_month() {
    let april = april();
    let fridays = dq::all("fri");

    assert_eq!(
        april.last("fri").within("q1 2027"),
        Ok(Some(date("2027-06-25")))
    );
    assert_eq!(
        april.first("fri").within("Q4 2027"),
        Ok(Some(date("2028-01-07")))
    );
    assert_eq!(
        april.all("fri").within("h2 2027"),
        fridays.from("oct 2027").to("mar 2028")
    );
    assert_eq!(
        april.all("fri").within(2027),
        fridays.from("apr 2027").to("mar 2028")
    );
    assert_eq!(
        april.all("fri").from("q2 2027").to("2028"),
        fridays.from("jul 2027").to("mar 2029")
    );

    // Named months and dates stay where they are.
    assert_eq!(
        april.all("fri").within("jan 2027"),
        fridays.within("jan 2027")
    );
    assert_eq!(april.count("fri").within("2027-01-01"), Ok(1));
}

#[test]
fn is_named_after_the_year_it_starts_or_ends_in() {
    let names = [
        "January", "FEB", "mar", "apr", "May", "jun", "july", "aug", "sep", "October", "nov", "dec",
    ];
    for (month, name) in (1..).zip(names) {
        let from = |start: i16| {
            let first = Date::constant(start, month, 1);
            let next = Date::constant(start + 1, month, 1);
            (first, next.yesterday().unwrap())
        };
        assert_eq!(year(name, NamedAfter::Start), from(2027));
        let start = if month == 1 { 2027 } else { 2026 };
        assert_eq!(year(name, NamedAfter::End), from(start));
    }
}

#[test]
fn starts_on_any_day() {
    let uk = dq::financial_year("6 april", NamedAfter::Start).unwrap();
    let dates = |first, last| (date(first), date(last));

    for (period, first, last) in [
        ("2027", "2027-04-06", "2028-04-05"),
        ("q1 2027", "2027-04-06", "2027-07-05"),
        ("q2 2027", "2027-07-06", "2027-10-05"),
        ("q3 2027", "2027-10-06", "2028-01-05"),
        ("q4 2027", "2028-01-06", "2028-04-05"),
        ("h2 2027", "2027-10-06", "2028-04-05"),
        ("apr 2027", "2027-04-01", "2027-04-30"),
    ] {
        assert_eq!(limits(&uk, period), dates(first, last));
    }
    assert_eq!(
        uk.last("fri").within("q1 2027"),
        Ok(Some(date("2027-07-02")))
    );
    assert_eq!(
        uk.working_days().holidays("q1 2027").next("2027-04-05"),
        Ok(date("2027-07-06"))
    );

    let end = NamedAfter::End;
    assert_eq!(year("6 April", end), dates("2026-04-06", "2027-04-05"));
    assert_eq!(year("2 jan", end), dates("2026-01-02", "2027-01-01"));
    assert_eq!(year("1 jan", end), dates("2027-01-01", "2027-12-31"));
    assert_eq!(year("01 july", end), year("july", end));
}

#[test]
fn covers_every_day_once_in_its_quarters() {
    for day in dq::all(EVERY_DAY).within(2027).unwrap() {
        let start = day.strftime("%-d %b").to_string();
        let finance = dq::financial_year(&start, NamedAfter::Start).unwrap();
        let every_day = finance.all(EVERY_DAY);
        let dates = |periods: &[&str]| -> Vec<Date> {
            let dates = periods.iter().map(|period| every_day.within(*period));
            dates.flat_map(Result::unwrap).collect()
        };

        let year = dates(&["2027"]);
        assert_eq!(year[0], day);
        let next = day.with().year(2028).build().unwrap();
        assert_eq!(year[year.len() - 1], next.yesterday().unwrap());
        assert_eq!(dates(&["q1 2027", "q2 2027", "q3 2027", "q4 2027"]), year);
        assert_eq!(dates(&["h1 2027", "h2 2027"]), year);
    }
}

#[test]
fn applies_to_dates_to_leave_out_and_holidays() {
    let april = april();

    assert_eq!(
        april.first("fri").except("q1 2027").within(2027),
        Ok(Some(date("2027-07-02")))
    );
    assert_eq!(
        april.working_days().holidays("q1 2027").next("2027-03-31"),
        Ok(date("2027-07-01"))
    );
    let schedule = april
        .schedule("2027-03-31", "month", 2)
        .holidays("q1 2027")
        .skip_holidays();
    assert_eq!(schedule.list().unwrap()[1].date, date("2027-07-31"));
    let terms = april
        .payment_terms("0 days")
        .holidays("q1 2027")
        .move_to(dq::WorkingDay::Next);
    assert_eq!(terms.due_date("2027-04-01"), Ok(date("2027-07-01")));
}

#[test]
fn combines_with_other_weekend_days() {
    let weekend = ["fri", "sat"];
    let copies = [
        dq::with_weekend(weekend)
            .unwrap()
            .financial_year("april", NamedAfter::Start)
            .unwrap(),
        april().with_weekend(weekend).unwrap(),
    ];
    for local in copies {
        assert_eq!(
            local.first("weekend").within("q1 2027"),
            Ok(Some(date("2027-04-02")))
        );
        assert_eq!(
            local.last("weekday").within("q1 2027"),
            Ok(Some(date("2027-06-30")))
        );
    }
}

#[test]
fn rejects_years_outside_the_calendar() {
    let start = april();
    let end = dq::financial_year("april", NamedAfter::End).unwrap();
    let invalid = |text: &str| Error::InvalidPeriod(text.into());

    assert_eq!(start.count("fri").within(9999), Err(invalid("9999")));
    assert_eq!(
        start.count("fri").within("q4 9999"),
        Err(invalid("q4 9999"))
    );
    assert_eq!(
        start.last("fri").within("q3 9999"),
        Ok(Some(date("9999-12-31")))
    );
    assert_eq!(end.count("fri").within("0000"), Err(invalid("0000")));
    assert_eq!(end.last("fri").within(9999), Ok(Some(date("9999-03-26"))));
    assert_eq!(
        start.working_days().holidays(9999).next("2027-01-01"),
        Err(invalid("9999"))
    );

    let uk = dq::financial_year("6 april", NamedAfter::Start).unwrap();
    assert_eq!(uk.count("fri").within("q3 9999"), Err(invalid("q3 9999")));
    assert_eq!(
        uk.last(EVERY_DAY).within("q2 9999"),
        Ok(Some(date("9999-10-05")))
    );
}

#[test]
fn rejects_an_invalid_month() {
    for month in [
        "",
        "q1",
        "4",
        "aprl",
        "april 2027",
        "31 april",
        "29 feb",
        "0 april",
        "april 6",
        "6 april 2027",
    ] {
        assert_eq!(
            dq::financial_year(month, NamedAfter::Start).err(),
            Some(Error::InvalidMonth(month.into()))
        );
    }
    assert_eq!(
        Error::InvalidMonth("aprl".into()).to_string(),
        r#"invalid month "aprl", use a name such as "apr" or "April", or a day such as "6 april""#
    );
}
