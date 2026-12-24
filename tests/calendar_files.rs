use dates_query as dq;
use dq::{CalendarEvent, Date, Error, Schedule, WorkingDay};

fn installments() -> Schedule {
    dq::schedule("2027-01-31", "month", 3).move_to(WorkingDay::Next)
}

/// The value of each line with this name. Folded lines are joined first.
fn values(file: &str, name: &str) -> Vec<String> {
    let unfolded = file.replace("\r\n ", "");
    unfolded
        .split("\r\n")
        .filter_map(|line| line.strip_prefix(name)?.strip_prefix(':'))
        .map(str::to_owned)
        .collect()
}

#[test]
fn writes_each_date_as_an_all_day_event() {
    let file = installments()
        .to_calendar("Installment {n} of {count}")
        .unwrap();

    let created = values(&file, "DTSTAMP").remove(0);
    assert_eq!(created.len(), "20261224T120000Z".len());

    // The npm package has the same file in its tests.
    let expected = "\
BEGIN:VCALENDAR
VERSION:2.0
PRODID:-//dates-query//dates-query//EN
BEGIN:VEVENT
UID:2027-01-31-1-e73989f2@dates-query
DTSTAMP:NOW
DTSTART;VALUE=DATE:20270201
SUMMARY:Installment 1 of 3
DESCRIPTION:Due 31 Jan 2027\\, moved to the next working day
TRANSP:TRANSPARENT
END:VEVENT
BEGIN:VEVENT
UID:2027-02-28-2-e73989f2@dates-query
DTSTAMP:NOW
DTSTART;VALUE=DATE:20270301
SUMMARY:Installment 2 of 3
DESCRIPTION:Due 28 Feb 2027\\, moved to the next working day
TRANSP:TRANSPARENT
END:VEVENT
BEGIN:VEVENT
UID:2027-03-31-3-e73989f2@dates-query
DTSTAMP:NOW
DTSTART;VALUE=DATE:20270331
SUMMARY:Installment 3 of 3
TRANSP:TRANSPARENT
END:VEVENT
END:VCALENDAR
";
    assert_eq!(
        file.replace(&created, "NOW"),
        expected.replace('\n', "\r\n")
    );
}

#[test]
fn says_which_way_a_date_moved() {
    let schedule = dq::schedule("2027-05-01", "month", 1);
    let description = |schedule: Schedule| {
        let file = schedule.to_calendar("Rent").unwrap();
        values(&file, "DESCRIPTION")
    };

    assert_eq!(
        description(schedule.move_to(WorkingDay::Previous)),
        [r"Due 1 May 2027\, moved to the previous working day"]
    );
    assert_eq!(
        description(schedule.move_within_month(WorkingDay::Previous)),
        [r"Due 1 May 2027\, moved to the next working day"]
    );
    assert!(description(schedule).is_empty());
}

#[test]
fn reminds_at_nine_in_the_morning() {
    for (days, trigger) in [(0, "PT9H"), (1, "-PT15H"), (2, "-P1DT15H"), (7, "-P6DT15H")] {
        let event = CalendarEvent::new("Rent").reminder(days);
        let file = installments().to_calendar(event).unwrap();
        assert_eq!(values(&file, "TRIGGER"), [trigger; 3]);
    }
}

#[test]
fn gives_each_schedule_its_own_event_ids() {
    let ids = |event: CalendarEvent| values(&installments().to_calendar(event).unwrap(), "UID");

    assert_eq!(ids("Rent".into()), ids("Rent".into()));
    assert_ne!(ids("Rent".into()), ids("Car".into()));
    assert_eq!(
        ids("Prêt 🏠".into())[0],
        "2027-01-31-1-159e8d41@dates-query"
    );
    assert_eq!(
        ids(CalendarEvent::new("Rent").id("order-1042"))[0],
        "2027-01-31-1-order-1042@dates-query"
    );
}

#[test]
fn keeps_text_inside_its_line() {
    let event = CalendarEvent::new("Rent, flat 2; a\\b\r\nEND:VEVENT\nx\ry").id("a\nb");
    let file = installments().to_calendar(event).unwrap();

    assert_eq!(
        values(&file, "SUMMARY")[0],
        r"Rent\, flat 2\; a\\b\nEND:VEVENT\nx\ny"
    );
    assert_eq!(values(&file, "UID")[0], r"2027-01-31-1-a\nb@dates-query");
    assert_eq!(file.matches("\r\nEND:VEVENT\r\n").count(), 3);
}

#[test]
fn splits_long_lines_at_75_bytes() {
    for title in ["é", "🏠", "a🏠é日"] {
        let title = title.repeat(60);
        let file = installments().to_calendar(&title).unwrap();
        assert!(file.split("\r\n").all(|line| line.len() <= 75));
        assert_eq!(values(&file, "SUMMARY"), [title.as_str(); 3]);
    }
}

#[test]
fn rejects_invalid_calendar_files() {
    let rejects = |event: CalendarEvent, error: Error| {
        assert_eq!(installments().to_calendar(event), Err(error));
    };
    rejects(" ".into(), Error::InvalidTitle);
    rejects(CalendarEvent::new("Rent").id(""), Error::InvalidId);
    assert_eq!(
        dq::schedule("2027-01-31", "fortnight", 3).to_calendar("Rent"),
        Err(Error::InvalidInterval("fortnight".into()))
    );
}

/// The date to use for the next payment, as text.
fn next(schedule: &Schedule, after: &str) -> Option<String> {
    let next = schedule.next(after).unwrap();
    next.map(|scheduled| scheduled.date.to_string())
}

#[test]
fn finds_the_next_date() {
    let payments = installments();
    let next = |after| next(&payments, after);

    assert_eq!(next("2020-01-01").as_deref(), Some("2027-02-01"));
    // The date that a payment moved to counts, not the date it was due.
    assert_eq!(next("2027-01-31").as_deref(), Some("2027-02-01"));
    assert_eq!(next("2027-02-01").as_deref(), Some("2027-03-01"));
    assert_eq!(next("2027-03-30").as_deref(), Some("2027-03-31"));
    assert_eq!(next("2027-03-31"), None);

    let moved = payments.next("2027-02-10").unwrap().unwrap();
    assert_eq!(moved.due.to_string(), "2027-02-28");
    assert!(moved.moved());
}

#[test]
fn finds_the_same_next_date_as_the_list() {
    let base = dq::schedule("2027-01-30", "day", 60).holidays(["2027-02-01", "2027-03-26"]);
    let first: Date = "2027-01-20".parse().unwrap();

    for schedule in [
        base.clone(),
        base.move_to(WorkingDay::Next),
        base.move_to(WorkingDay::Previous),
        base.move_within_month(WorkingDay::Next),
        base.move_within_month(WorkingDay::Previous),
        base.skip_days_off(),
        base.skip_holidays(),
    ] {
        let list = schedule.list().unwrap();
        for after in first.series(jiff::ToSpan::days(1)).take(100) {
            let later = list.iter().filter(|scheduled| scheduled.date > after);
            let expected = later.map(|scheduled| scheduled.date).min();
            let next = schedule.next(after).unwrap();
            assert_eq!(next.map(|scheduled| scheduled.date), expected);
        }
    }
}

#[test]
fn rejects_an_invalid_date_to_look_after() {
    for date in ["feb 2027", "2027-02-30", ""] {
        assert_eq!(installments().next(date), Err(Error::InvalidDate));
    }
    // A schedule that ends outside the calendar still has a next date before that.
    let last = dq::schedule("9999-12-30", "day", 5);
    assert_eq!(next(&last, "9999-12-30").as_deref(), Some("9999-12-31"));
    assert_eq!(last.next("9999-12-31"), Err(Error::ScheduleOutOfRange));
}
