use dates_query as dq;
use dq::{Date, Error, WorkingDay, WorkingDays};

fn date(text: &str) -> Date {
    text.parse().unwrap()
}

#[test]
fn counts_in_working_days() {
    let work = dq::working_days().holidays(["2026-12-25"]);

    assert_eq!(work.add("2026-12-23", 5), Ok(date("2026-12-31")));
    assert_eq!(work.add("2026-12-31", -5), Ok(date("2026-12-23")));
    assert_eq!(work.next(date("2026-12-24")), Ok(date("2026-12-28")));
    assert_eq!(work.previous("2026-12-28"), Ok(date("2026-12-24")));
    assert_eq!(work.is_working_day("2026-12-24"), Ok(true));
    assert_eq!(work.is_working_day("2026-12-25"), Ok(false));
    assert_eq!(work.is_working_day("2026-12-26"), Ok(false));
}

#[test]
fn counts_from_a_day_off() {
    let work = dq::working_days();

    assert_eq!(work.add("2026-12-26", 1), Ok(date("2026-12-28")));
    assert_eq!(work.add("2026-12-26", -1), Ok(date("2026-12-25")));
    assert_eq!(work.add("2026-12-26", 0), Ok(date("2026-12-26")));
}

#[test]
fn uses_the_chosen_weekend() {
    let work = dq::with_weekend(["fri", "sat"]).unwrap().working_days();

    assert_eq!(work.next("2026-12-24"), Ok(date("2026-12-27")));
    assert_eq!(work.is_working_day("2026-12-27"), Ok(true));
    assert_eq!(work.is_working_day("2026-12-25"), Ok(false));
}

#[test]
fn adds_up_holidays_without_changing_the_original() {
    let base = dq::working_days();
    let some = base.holidays("2026-12-25");
    let next = |work: &WorkingDays, from: &str| work.next(from).unwrap().to_string();

    assert_eq!(
        next(&some.holidays(["2026-12-28"]), "2026-12-24"),
        "2026-12-29"
    );
    assert_eq!(next(&some, "2026-12-24"), "2026-12-28");
    assert_eq!(next(&base, "2026-12-24"), "2026-12-25");
    assert_eq!(
        next(&base.holidays(["q1 2027", "apr 2027"]), "2026-12-31"),
        "2027-05-03"
    );
}

#[test]
fn matches_the_calendar() {
    let holidays = ["2024-12-25", "2024-12-26", "2025-01-01", "2025-04-18"];
    // Every day from 2023 to 2025 and whether it is a working day. It counts days itself, so that
    // it doesn't depend on the date library.
    let mut calendar = vec![];
    let mut weekday = 0; // 2023-01-01 was a Sunday.
    for year in 2023..=2025 {
        let february = if year == 2024 { 29 } else { 28 };
        let lengths = [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
        for (month, length) in (1..).zip(lengths) {
            for day in 1..=length {
                let text = format!("{year}-{month:02}-{day:02}");
                let is_working = ![0, 6].contains(&weekday) && !holidays.contains(&text.as_str());
                calendar.push((text, is_working));
                weekday = (weekday + 1) % 7;
            }
        }
    }

    let work = dq::working_days().holidays(holidays);
    let working = |days: &[(String, bool)]| -> Vec<Date> {
        let days = days.iter().filter(|(_, is_working)| *is_working);
        days.map(|(text, _)| date(text)).collect()
    };
    for index in 365..365 + 366 + 31 {
        let (text, is_working) = &calendar[index];
        let after = working(&calendar[index + 1..]);
        let mut before = working(&calendar[..index]);
        before.reverse();

        assert_eq!(work.is_working_day(text), Ok(*is_working));
        assert_eq!(work.next(text), Ok(after[0]));
        assert_eq!(work.previous(text), Ok(before[0]));
        for days in [1, 2, 5, 10, 30] {
            assert_eq!(work.add(text, days), Ok(after[days as usize - 1]));
            assert_eq!(work.add(text, -days), Ok(before[days as usize - 1]));
        }
    }
}

#[test]
fn rejects_invalid_input() {
    let work = dq::working_days();

    for text in ["2027-02-29", "jan 2027", "2027", ""] {
        assert_eq!(work.add(text, 1), Err(Error::InvalidDate));
        assert_eq!(work.next(text), Err(Error::InvalidDate));
        assert_eq!(work.previous(text), Err(Error::InvalidDate));
        assert_eq!(work.is_working_day(text), Err(Error::InvalidDate));
    }

    let invalid = work.holidays("2027-02-30").holidays("2027-01-01");
    let error = Error::InvalidPeriod("2027-02-30".into());
    assert_eq!(invalid.next("2027-01-31"), Err(error.clone()));
    assert_eq!(invalid.is_working_day("2027-01-31"), Err(error));

    let out_of_range = Err(Error::WorkingDayOutOfRange);
    assert_eq!(work.next("9999-12-31"), out_of_range);
    assert_eq!(work.previous("0000-01-01"), out_of_range);
    assert_eq!(work.add("2027-01-31", i32::MAX), out_of_range);
    assert_eq!(work.add("2027-01-31", i32::MIN), out_of_range);
    assert_eq!(work.holidays(9999).next("9998-12-31"), out_of_range);
}

#[test]
fn schedules_accept_quarters_as_holidays() {
    let list = dq::schedule("2027-03-31", "month", 1)
        .holidays("h1 2027")
        .move_to(WorkingDay::Next)
        .list()
        .unwrap();
    assert_eq!(list[0].date, date("2027-07-01"));
}
