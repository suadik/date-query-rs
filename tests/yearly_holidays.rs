use dates_query as dq;
use dq::{Date, Error, Periods, WorkingDay};

const EVERY_DAY: [&str; 2] = ["weekday", "weekend"];

fn date(text: &str) -> Date {
    text.parse().unwrap()
}

/// The dates in a range of years that are left out.
fn left_out(holidays: impl Into<Periods>, from: i32, to: i32) -> Vec<String> {
    let every_day = dq::all(EVERY_DAY);
    let kept = every_day.except(holidays).from(from).to(to).unwrap();
    let all = every_day.from(from).to(to).unwrap();
    all.iter()
        .filter(|date| kept.binary_search(date).is_err())
        .map(Date::to_string)
        .collect()
}

#[test]
fn leaves_out_days_that_come_back_every_year() {
    assert_eq!(
        left_out("25 dec", 2026, 2028),
        ["2026-12-25", "2027-12-25", "2028-12-25"]
    );
    for text in ["1 jan", "01 January", " 1  JAN "] {
        assert_eq!(left_out(text, 2026, 2027), ["2026-01-01", "2027-01-01"]);
    }
    assert_eq!(left_out("29 feb", 2023, 2028), ["2024-02-29", "2028-02-29"]);
    assert_eq!(
        left_out(["25 dec", "2026-12-28", "dec 2027"], 2026, 2027).len(),
        33
    );
    let easter = [
        "maundy thursday",
        "Good Friday",
        "easter",
        "EASTER MONDAY",
        "ascension day",
        "whit  monday",
        "corpus christi",
    ];
    assert_eq!(
        left_out(easter, 2027, 2027),
        [
            "2027-03-25",
            "2027-03-26",
            "2027-03-28",
            "2027-03-29",
            "2027-05-06",
            "2027-05-17",
            "2027-05-27",
        ]
    );
}

#[test]
fn finds_easter_in_any_year() {
    let easters = [
        "1818-03-22",
        "1943-04-25",
        "1961-04-02",
        "2000-04-23",
        "2008-03-23",
        "2019-04-21",
        "2024-03-31",
        "2025-04-20",
        "2026-04-05",
        "2027-03-28",
        "2028-04-16",
        "2038-04-25",
        "2049-04-18",
        "2076-04-19",
        "2285-03-22",
        "4089-04-10",
    ];
    for easter in easters {
        let year = i32::from(date(easter).year());
        assert_eq!(left_out("easter", year, year), [easter]);
        assert_eq!(left_out("Easter Sunday", year, year), [easter]);
    }
}

#[test]
fn works_in_schedules_due_dates_and_working_days() {
    let holidays = ["25 dec", "1 jan", "good friday", "easter monday"];

    let payments = dq::schedule("2026-12-25", "year", 3)
        .holidays(holidays)
        .move_to(WorkingDay::Next)
        .list()
        .unwrap();
    let dates: Vec<_> = payments.iter().map(|payment| payment.date).collect();
    assert_eq!(dates, ["2026-12-28", "2027-12-27", "2028-12-26"].map(date));

    let work = dq::working_days().holidays(holidays);
    assert_eq!(work.next("2027-03-25"), Ok(date("2027-03-30")));
    assert_eq!(work.is_working_day("2030-12-25"), Ok(false));

    let terms = dq::payment_terms("30 days")
        .holidays(holidays)
        .move_to(WorkingDay::Next);
    assert_eq!(terms.due_date("2027-02-24"), Ok(date("2027-03-30")));
}

#[test]
fn rejects_days_that_no_year_has() {
    for text in [
        "31 apr",
        "30 feb",
        "0 jan",
        "32 dec",
        "dec 25",
        "25",
        "25 dez",
        "25th dec",
        "+5 dec",
        "easter friday",
    ] {
        let error = Error::InvalidPeriod(text.into());
        assert_eq!(
            dq::working_days().holidays(text).next("2027-01-01"),
            Err(error)
        );
    }
}

#[test]
fn only_takes_yearly_days_to_leave_out() {
    for text in ["25 dec", "good friday"] {
        let error = Error::InvalidPeriod(text.into());
        assert_eq!(dq::all("fri").within(text), Err(error.clone()));
        assert_eq!(dq::all("fri").from(text).to(2027), Err(error));
        assert_eq!(dq::working_days().next(text), Err(Error::InvalidDate));
        assert_eq!(
            dq::schedule(text, "month", 1).list(),
            Err(Error::InvalidStart)
        );
    }
}
