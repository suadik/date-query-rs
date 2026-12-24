use dates_query as dq;
use dq::{Date, Error, Schedule, WorkingDay};

fn date(text: &str) -> Date {
    text.parse().unwrap()
}

/// The dates to use, as text.
fn dates(schedule: &Schedule) -> Vec<String> {
    let list = schedule.list().unwrap();
    list.iter().map(|item| item.date.to_string()).collect()
}

/// The due date, the date to use and whether it moved.
fn rows(schedule: &Schedule) -> Vec<(String, String, bool)> {
    let list = schedule.list().unwrap();
    list.iter()
        .map(|item| (item.due.to_string(), item.date.to_string(), item.moved()))
        .collect()
}

fn row(due: &str, date: &str, moved: bool) -> (String, String, bool) {
    (due.into(), date.into(), moved)
}

#[test]
fn moves_installments_to_the_next_working_day() {
    let installments = dq::schedule("2027-01-31", "month", 6)
        .holidays(["2027-05-31"])
        .move_to(WorkingDay::Next);

    assert_eq!(
        rows(&installments),
        [
            row("2027-01-31", "2027-02-01", true),
            row("2027-02-28", "2027-03-01", true),
            row("2027-03-31", "2027-03-31", false),
            row("2027-04-30", "2027-04-30", false),
            row("2027-05-31", "2027-06-01", true),
            row("2027-06-30", "2027-06-30", false),
        ]
    );
}

#[test]
fn leaves_dates_where_they_fall_until_told_to_move_or_skip_them() {
    let installments = dq::schedule("2027-01-31", "month", 2).holidays("2027-02-28");

    assert_eq!(
        rows(&installments),
        [
            row("2027-01-31", "2027-01-31", false),
            row("2027-02-28", "2027-02-28", false),
        ]
    );
}

#[test]
fn moves_back_over_a_weekend_and_holidays() {
    let payroll = dq::schedule("2027-04-25", "month", 3)
        .holidays(["2027-04-23", "2027-05-25"])
        .move_to(WorkingDay::Previous);

    assert_eq!(dates(&payroll), ["2027-04-22", "2027-05-24", "2027-06-25"]);
}

#[test]
fn keeps_moved_dates_in_the_same_month() {
    let last = dq::schedule("2027-01-31", "month", 2);
    assert_eq!(
        dates(&last.move_within_month(WorkingDay::Next)),
        ["2027-01-29", "2027-02-26"]
    );

    let first = dq::schedule("2027-05-01", "month", 1);
    assert_eq!(dates(&first.move_to(WorkingDay::Previous)), ["2027-04-30"]);
    assert_eq!(
        dates(&first.move_within_month(WorkingDay::Previous)),
        ["2027-05-03"]
    );

    assert_eq!(
        first
            .holidays("may 2027")
            .move_within_month(WorkingDay::Next)
            .list(),
        Err(Error::NoWorkingDayInMonth(date("2027-05-01")))
    );
}

#[test]
fn skips_dates_and_adds_others_to_keep_the_count() {
    let daily = dq::schedule("2027-05-28", "day", 3).holidays("2027-05-31");
    assert_eq!(
        dates(&daily.skip_days_off()),
        ["2027-05-28", "2027-06-01", "2027-06-02"]
    );

    let saturdays = dq::schedule("2027-07-24", "week", 3).holidays("aug 2027");
    assert_eq!(
        dates(&saturdays.skip_holidays()),
        ["2027-07-24", "2027-07-31", "2027-09-04"]
    );
    assert_eq!(
        saturdays.skip_days_off().list(),
        Err(Error::ScheduleOutOfRange)
    );
}

#[test]
fn repeats_every_few_days_weeks_months_or_years() {
    let from = |start: &str, every: &str| dates(&dq::schedule(start, every, 3));

    assert_eq!(
        from("2027-01-08", "2 weeks"),
        ["2027-01-08", "2027-01-22", "2027-02-05"]
    );
    assert_eq!(
        from("2027-12-30", "1 day"),
        ["2027-12-30", "2027-12-31", "2028-01-01"]
    );
    assert_eq!(
        from("2027-08-31", "3 months"),
        ["2027-08-31", "2027-11-30", "2028-02-29"]
    );
    assert_eq!(
        from("2028-02-29", "2 years"),
        ["2028-02-29", "2030-02-28", "2032-02-29"]
    );
}

#[test]
fn repeats_on_a_day_that_the_first_month_does_not_have() {
    let schedule = dq::schedule("2027-02-28", "month", 3);

    assert_eq!(dates(&schedule), ["2027-02-28", "2027-03-28", "2027-04-28"]);
    assert_eq!(
        dates(&schedule.day(31)),
        ["2027-02-28", "2027-03-31", "2027-04-30"]
    );
    assert_eq!(
        dates(&schedule.day(30)),
        ["2027-02-28", "2027-03-30", "2027-04-30"]
    );
    assert_eq!(
        dq::schedule("2027-03-28", "month", 3).day(31).list(),
        Err(Error::StartNotOnDay {
            start: date("2027-03-28"),
            day: 31,
        })
    );
}

#[test]
fn uses_the_chosen_weekend() {
    let local = dq::with_weekend(["fri", "sat"]).unwrap();
    let fridays = local.schedule("2027-01-01", "week", 2);

    assert_eq!(
        dates(&fridays.move_to(WorkingDay::Next)),
        ["2027-01-03", "2027-01-10"]
    );
}

#[test]
fn changes_a_schedule_without_changing_the_original() {
    let base = dq::schedule(date("2027-05-29"), "week", 1);
    let moved = base.move_to(WorkingDay::Next);

    assert_eq!(
        dates(&moved.holidays("2027-05-31").holidays([date("2027-06-01")])),
        ["2027-06-02"]
    );
    assert_eq!(dates(&moved), ["2027-05-31"]);
    assert_eq!(dates(&moved.move_to(WorkingDay::Previous)), ["2027-05-28"]);
    assert_eq!(dates(&base), ["2027-05-29"]);
}

#[test]
fn monthly_schedules_match_the_calendar() {
    let holidays = [
        "2024-12-25",
        "2024-12-26",
        "2025-01-01",
        "2025-04-18",
        "2025-04-21",
    ];
    // Every day from 2023-12-25 as (date, day of the month, is a working day). It counts days
    // itself, so that it doesn't depend on the date library.
    let mut calendar = vec![];
    let mut weekday = 1; // 2023-12-25 was a Monday.
    for year in 2023..=2026 {
        let february = if year == 2024 { 29 } else { 28 };
        let lengths = [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
        for (month, length) in (1..).zip(lengths) {
            for day in 1..=length {
                let text = format!("{year}-{month:02}-{day:02}");
                if text.as_str() < "2023-12-25" {
                    continue;
                }
                let is_working = ![0, 6].contains(&weekday) && !holidays.contains(&text.as_str());
                calendar.push((text, day, is_working));
                weekday = (weekday + 1) % 7;
            }
        }
    }
    let text = |index: &usize| calendar[*index].0.clone();

    for start in 7..7 + 366 {
        // Keep the start's day, or the last day of a shorter month.
        let day = calendar[start].1;
        let due: Vec<usize> = (start..calendar.len() - 1)
            .filter(|&index| {
                let (_, today, _) = calendar[index];
                today == day || (today < day && calendar[index + 1].1 == 1)
            })
            .take(14)
            .collect();
        let next = |&index: &usize| (index..).find(|&index| calendar[index].2).unwrap();
        let previous = |&index: &usize| (0..=index).rfind(|&index| calendar[index].2).unwrap();

        let schedule = dq::schedule(text(&start), "month", 14).holidays(holidays);
        assert_eq!(dates(&schedule), due.iter().map(text).collect::<Vec<_>>());
        assert_eq!(
            dates(&schedule.move_to(WorkingDay::Next)),
            due.iter()
                .map(next)
                .map(|index| text(&index))
                .collect::<Vec<_>>()
        );
        assert_eq!(
            dates(&schedule.move_to(WorkingDay::Previous)),
            due.iter()
                .map(previous)
                .map(|index| text(&index))
                .collect::<Vec<_>>()
        );
        let kept: Vec<_> = due
            .iter()
            .filter(|&&index| calendar[index].2)
            .map(text)
            .collect();
        assert_eq!(dates(&schedule.skip_days_off())[..kept.len()], kept);
    }
}

#[test]
fn rejects_invalid_schedules() {
    for start in ["2027-02-29", "jan 2027", "2027", ""] {
        assert_eq!(
            dq::schedule(start, "month", 3).list(),
            Err(Error::InvalidStart)
        );
    }
    for every in [
        "",
        " ",
        "fortnight",
        "0 weeks",
        "1.5 months",
        "-1 days",
        "+1 days",
        "2  weeks",
        "2 ",
        "s",
        "months 2",
    ] {
        assert_eq!(
            dq::schedule("2027-01-31", every, 3).list(),
            Err(Error::InvalidInterval(every.into()))
        );
    }
    assert_eq!(
        dq::schedule("2027-01-31", "month", 0).list(),
        Err(Error::InvalidCount)
    );
    for day in [0, 32, 255] {
        assert_eq!(
            dq::schedule("2027-01-31", "month", 3).day(day).list(),
            Err(Error::InvalidDayOfMonth(day))
        );
    }
    assert_eq!(
        dq::schedule("2027-01-31", "week", 3).day(31).list(),
        Err(Error::UnusedDayOfMonth)
    );
    assert_eq!(
        dq::schedule("2027-01-31", "month", 3)
            .holidays("2027-02-30")
            .list(),
        Err(Error::InvalidPeriod("2027-02-30".into()))
    );
}

#[test]
fn rejects_schedules_outside_the_calendar() {
    let huge = "99999999999999999999 years";
    assert_eq!(dates(&dq::schedule("2027-01-31", huge, 1)), ["2027-01-31"]);

    for (start, every) in [
        ("9999-12-31", "day"),
        ("9999-12-31", "month"),
        ("2027-01-31", huge),
        ("2027-01-31", "99999999999999999999 days"),
    ] {
        assert_eq!(
            dq::schedule(start, every, 2).list(),
            Err(Error::ScheduleOutOfRange)
        );
    }

    // 0000-01-01 was a Saturday.
    assert_eq!(
        dq::schedule("0000-01-01", "day", 1)
            .move_to(WorkingDay::Previous)
            .list(),
        Err(Error::ScheduleOutOfRange)
    );
}

#[test]
fn errors_explain_what_is_wrong() {
    let message = |schedule: Schedule| schedule.list().unwrap_err().to_string();

    assert_eq!(
        message(dq::schedule("2027-01-31", "fortnight", 3)),
        r#"invalid interval "fortnight", use one such as "month" or "2 weeks""#
    );
    assert_eq!(
        message(dq::schedule("2027-03-28", "month", 3).day(31)),
        "start 2027-03-28 should fall on day 31, or on the last day of a shorter month"
    );
}
