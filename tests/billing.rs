use dates_query as dq;
use dq::{BillingPeriods, Date, Error, PaymentTerms, PeriodShare, Schedule, WorkingDay};

const DAYS: [&str; 7] = ["sun", "mon", "tue", "wed", "thu", "fri", "sat"];

fn date(text: &str) -> Date {
    text.parse().unwrap()
}

/// The dates to use, as text.
fn dates(schedule: &Schedule) -> Vec<String> {
    let list = schedule.list().unwrap();
    list.iter().map(|item| item.date.to_string()).collect()
}

/// The first day, the last day and the number of days.
fn rows(periods: &BillingPeriods) -> Vec<(String, String, u32)> {
    let list = periods.list().unwrap();
    list.iter()
        .map(|period| {
            (
                period.start.to_string(),
                period.end.to_string(),
                period.days,
            )
        })
        .collect()
}

fn row(start: &str, end: &str, days: u32) -> (String, String, u32) {
    (start.into(), end.into(), days)
}

#[test]
fn repeats_on_a_day_of_the_week_in_each_month() {
    let on = |weekday: &str| dates(&dq::schedule("2027-01-01", "month", 3).on(weekday));

    assert_eq!(on("last fri"), ["2027-01-29", "2027-02-26", "2027-03-26"]);
    assert_eq!(on("2nd tue"), ["2027-01-12", "2027-02-09", "2027-03-09"]);
    assert_eq!(on("Second Tuesday"), on("2nd tue"));
    assert_eq!(
        on("first weekday"),
        ["2027-01-01", "2027-02-01", "2027-03-01"]
    );
    assert_eq!(
        on("last weekday"),
        ["2027-01-29", "2027-02-26", "2027-03-31"]
    );
    assert_eq!(
        dates(&dq::schedule("2027-11-01", "year", 3).on("4th thu")),
        ["2027-11-25", "2028-11-23", "2029-11-22"]
    );
}

#[test]
fn starts_on_the_first_weekday_that_is_not_before_the_start() {
    let on = |start: &str, every: &str| dates(&dq::schedule(start, every, 2).on("last fri"));

    assert_eq!(on("2027-01-29", "month"), ["2027-01-29", "2027-02-26"]);
    assert_eq!(on("2027-01-30", "month"), ["2027-02-26", "2027-03-26"]);
    // The start still sets which months are used.
    assert_eq!(on("2027-01-30", "3 months"), ["2027-04-30", "2027-07-30"]);
}

#[test]
fn moves_and_skips_dates_that_repeat_on_a_weekday() {
    let payroll = dq::schedule("2026-12-01", "month", 2)
        .on("last fri")
        .holidays("2026-12-25");

    assert_eq!(
        dates(&payroll.move_to(WorkingDay::Previous)),
        ["2026-12-24", "2027-01-29"]
    );
    assert_eq!(
        dates(&payroll.skip_days_off()),
        ["2027-01-29", "2027-02-26"]
    );
}

#[test]
fn uses_the_chosen_weekend() {
    let local = dq::with_weekend(["fri", "sat"]).unwrap();
    let on = |weekday: &str| dates(&local.schedule("2027-04-01", "month", 2).on(weekday));

    assert_eq!(on("last weekday"), ["2027-04-29", "2027-05-31"]);
    assert_eq!(on("first weekend"), ["2027-04-02", "2027-05-01"]);

    let terms = local.payment_terms("0 days").move_to(WorkingDay::Next);
    assert_eq!(terms.due_date("2027-01-01"), Ok(date("2027-01-03")));
    assert_eq!(terms.due_date("2027-01-03"), Ok(date("2027-01-03")));
    assert_eq!(
        rows(&local.billing_periods("2027-01-01", "week", 1)),
        [row("2027-01-01", "2027-01-07", 7)]
    );
}

#[test]
fn splits_time_into_billing_periods() {
    assert_eq!(
        rows(&dq::billing_periods("2027-01-15", "month", 3)),
        [
            row("2027-01-15", "2027-02-14", 31),
            row("2027-02-15", "2027-03-14", 28),
            row("2027-03-15", "2027-04-14", 31),
        ]
    );
    assert_eq!(
        rows(&dq::billing_periods(date("2027-01-31"), "month", 3)),
        [
            row("2027-01-31", "2027-02-27", 28),
            row("2027-02-28", "2027-03-30", 31),
            row("2027-03-31", "2027-04-29", 30),
        ]
    );
    assert_eq!(
        rows(&dq::billing_periods("2027-02-28", "month", 2).day(31)),
        [
            row("2027-02-28", "2027-03-30", 31),
            row("2027-03-31", "2027-04-29", 30),
        ]
    );
    assert_eq!(
        rows(&dq::billing_periods("2028-01-01", "year", 1)),
        [row("2028-01-01", "2028-12-31", 366)]
    );
    assert_eq!(
        rows(&dq::billing_periods("2027-01-01", "day", 1)),
        [row("2027-01-01", "2027-01-01", 1)]
    );
}

#[test]
fn works_out_when_invoices_are_due() {
    let due = |terms: &PaymentTerms, invoice: &str| terms.due_date(invoice).unwrap().to_string();

    let net30 = dq::payment_terms("30 days");
    let next = net30.move_to(WorkingDay::Next);
    let previous = net30.move_to(WorkingDay::Previous);
    assert_eq!(due(&net30, "2027-01-15"), "2027-02-14");
    assert_eq!(due(&next, "2027-01-15"), "2027-02-15");
    assert_eq!(due(&previous, "2027-01-15"), "2027-02-12");
    assert_eq!(
        due(&next.holidays("2027-02-15"), "2027-01-15"),
        "2027-02-16"
    );
    assert_eq!(
        due(&net30.holidays("2027-02-14"), "2027-01-15"),
        "2027-02-14"
    );

    let month_end = dq::payment_terms("30 days from month end");
    assert_eq!(due(&month_end, "2027-01-15"), "2027-03-02");
    assert_eq!(due(&month_end, "2027-01-31"), "2027-03-02");
    assert_eq!(due(&dq::payment_terms("1 day"), "2027-12-31"), "2028-01-01");

    let this_month = dq::payment_terms("0 days from month end");
    assert_eq!(due(&this_month, "2028-02-10"), "2028-02-29");
    assert_eq!(
        due(&this_month.move_to(WorkingDay::Next), "2027-01-10"),
        "2027-02-01"
    );
    assert_eq!(
        due(
            &this_month.move_within_month(WorkingDay::Next),
            "2027-01-10"
        ),
        "2027-01-29"
    );
}

#[test]
fn matches_the_calendar() {
    let holidays = ["2024-12-25", "2024-12-26", "2025-01-01", "2025-04-18"];
    // Every day from 2024 to 2025 as (date, day of the week), and where each month begins. It
    // counts days itself, so that it doesn't depend on the date library.
    let mut calendar = vec![];
    let mut months = vec![];
    let mut weekday = 1; // 2024-01-01 was a Monday.
    for year in 2024..=2025 {
        let february = if year == 2024 { 29 } else { 28 };
        let lengths = [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
        for (month, length) in (1..).zip(lengths) {
            months.push(calendar.len()..calendar.len() + length);
            for day in 1..=length {
                calendar.push((format!("{year}-{month:02}-{day:02}"), weekday));
                weekday = (weekday + 1) % 7;
            }
        }
    }
    let is_working = |index: usize| {
        let (text, weekday) = &calendar[index];
        ![0, 6].contains(weekday) && !holidays.contains(&text.as_str())
    };

    for start in 0..366 {
        let text = &calendar[start].0;

        for (number, name) in DAYS.iter().enumerate() {
            for (position, nth) in [
                ("first", 0),
                ("2nd", 1),
                ("third", 2),
                ("4th", 3),
                ("last", 9),
            ] {
                let expected: Vec<_> = months
                    .iter()
                    .map(|month| {
                        let matches: Vec<_> = month
                            .clone()
                            .filter(|&day| calendar[day].1 == number)
                            .collect();
                        matches[nth.min(matches.len() - 1)]
                    })
                    .filter(|&day| day >= start)
                    .take(3)
                    .map(|day| calendar[day].0.clone())
                    .collect();
                let schedule = dq::schedule(text, "month", 3).on(format!("{position} {name}"));
                assert_eq!(dates(&schedule), expected);
            }
        }

        let starts = dates(&dq::schedule(text, "month", 7));
        let periods = rows(&dq::billing_periods(text, "month", 6));
        for (index, (from, end, days)) in periods.iter().enumerate() {
            let inside: Vec<_> = calendar
                .iter()
                .filter(|(day, _)| *day >= starts[index] && *day < starts[index + 1])
                .collect();
            assert_eq!(*from, starts[index]);
            assert_eq!(*end, inside.last().unwrap().0);
            assert_eq!(*days as usize, inside.len());
        }

        let month = months.iter().find(|month| month.contains(&start)).unwrap();
        for days in [0, 1, 14, 30, 60, 90] {
            let plain = dq::payment_terms(format!("{days} days"));
            assert_eq!(plain.due_date(text), Ok(date(&calendar[start + days].0)));

            let month_end = dq::payment_terms(format!("{days} days from month end"))
                .holidays(holidays)
                .move_to(WorkingDay::Next);
            let due = (month.end - 1 + days..)
                .find(|&day| is_working(day))
                .unwrap();
            assert_eq!(month_end.due_date(text), Ok(date(&calendar[due].0)));
        }
    }
}

#[test]
fn rejects_an_invalid_weekday() {
    let schedule = dq::schedule("2027-01-01", "month", 3);

    for text in ["fri", "last", "fifth fri", "5th fri", "last fri mar", ""] {
        assert_eq!(
            schedule.on(text).list(),
            Err(Error::InvalidWeekday(text.into()))
        );
    }
    assert_eq!(
        schedule.on("last fry").list(),
        Err(Error::InvalidDay("fry".into()))
    );
    assert_eq!(
        dq::schedule("2027-01-01", "2 weeks", 3)
            .on("last fri")
            .list(),
        Err(Error::UnusedWeekday)
    );

    let month_end = dq::schedule("2027-01-31", "month", 3);
    assert_eq!(
        month_end.day(31).on("last fri").list(),
        Err(Error::DayAndWeekday)
    );
    assert_eq!(
        month_end.on("last fri").day(31).list(),
        Err(Error::DayAndWeekday)
    );
    assert_eq!(
        dq::schedule("9999-12-31", "month", 1).on("last thu").list(),
        Err(Error::ScheduleOutOfRange)
    );
}

#[test]
fn rejects_invalid_billing_periods() {
    let list = |start: &str, every: &str, count| dq::billing_periods(start, every, count).list();

    assert_eq!(list("jan 2027", "month", 3), Err(Error::InvalidStart));
    assert_eq!(
        list("2027-01-31", "fortnight", 3),
        Err(Error::InvalidInterval("fortnight".into()))
    );
    assert_eq!(list("2027-01-31", "month", 0), Err(Error::InvalidCount));
    assert_eq!(
        dq::billing_periods("2027-01-31", "week", 3).day(31).list(),
        Err(Error::UnusedDayOfMonth)
    );
    assert_eq!(
        list("9999-12-01", "month", 1),
        Err(Error::BillingPeriodOutOfRange)
    );
}

#[test]
fn rejects_invalid_payment_terms() {
    for text in [
        "net 30",
        "30",
        "-1 days",
        "1.5 days",
        "30 dayss",
        "30 days from month",
        "month end",
        "",
    ] {
        assert_eq!(
            dq::payment_terms(text).due_date("2027-01-01"),
            Err(Error::InvalidTerms(text.into()))
        );
    }

    let terms = dq::payment_terms("30 days");
    for text in ["2027-02-29", "jan 2027", "2027", ""] {
        assert_eq!(terms.due_date(text), Err(Error::InvalidDate));
    }
    assert_eq!(
        terms.holidays("2027-02-30").due_date("2027-01-01"),
        Err(Error::InvalidPeriod("2027-02-30".into()))
    );

    let out_of_range = Err(Error::DueDateOutOfRange);
    assert_eq!(terms.due_date("9999-12-31"), out_of_range);
    assert_eq!(
        dq::payment_terms("99999999999999999999 days").due_date("2027-01-01"),
        out_of_range
    );
    assert_eq!(
        terms
            .holidays(9999)
            .move_to(WorkingDay::Next)
            .due_date("9998-12-31"),
        out_of_range
    );
}

#[test]
fn works_out_the_share_of_a_billing_period_that_is_used() {
    let days = |share: Result<PeriodShare, Error>| share.map(|share| (share.days, share.of));
    let monthly = dq::billing_periods("2027-01-01", "month", 3);

    assert_eq!(days(monthly.share_from("2027-01-22")), Ok((10, 31)));
    assert_eq!(days(monthly.share_to(date("2027-02-07"))), Ok((7, 28)));
    assert_eq!(monthly.share_to("2027-02-07").unwrap().share(), 0.25);
    assert_eq!(
        monthly.share_from("2027-01-22").unwrap().share(),
        10.0 / 31.0
    );
    assert_eq!(
        days(monthly.share_between("2027-03-10", "2027-03-10")),
        Ok((1, 31))
    );
    assert_eq!(days(monthly.share_from("2027-01-01")), Ok((31, 31)));
    assert_eq!(days(monthly.share_to("2027-03-31")), Ok((31, 31)));

    let from_the_31st = dq::billing_periods("2027-01-31", "month", 2);
    assert_eq!(days(from_the_31st.share_from("2027-02-27")), Ok((1, 28)));
    assert_eq!(days(from_the_31st.share_to("2027-02-28")), Ok((1, 31)));
}

#[test]
fn shares_match_the_days_in_each_period() {
    for every in ["week", "month", "3 months", "year"] {
        let periods = dq::billing_periods("2027-01-31", every, 4);
        for period in periods.list().unwrap() {
            let mut day = period.start;
            for used in 1..=period.days {
                let to = periods.share_to(day).unwrap();
                assert_eq!((to.days, to.of), (used, period.days));
                let from = periods.share_from(day).unwrap();
                assert_eq!((from.days, from.of), (period.days - used + 1, period.days));
                assert_eq!(periods.share_between(period.start, day), Ok(to));
                assert_eq!(periods.share_between(day, period.end), Ok(from));
                day = day.tomorrow().unwrap();
            }
        }
    }
}

#[test]
fn rejects_a_share_of_days_outside_one_period() {
    let periods = dq::billing_periods("2027-01-15", "month", 2);

    for text in ["2027-01-14", "2027-03-15"] {
        let error = Error::DateOutsidePeriods(date(text));
        assert_eq!(periods.share_from(text), Err(error.clone()));
        assert_eq!(periods.share_to(text), Err(error.clone()));
        assert_eq!(periods.share_between(text, text), Err(error));
    }
    for (from, to) in [("2027-01-20", "2027-02-15"), ("2027-03-14", "2027-03-15")] {
        assert_eq!(
            periods.share_between(from, to),
            Err(Error::ShareAcrossPeriods)
        );
    }
    assert_eq!(
        periods.share_between("2027-01-20", "2027-01-19"),
        Err(Error::InvalidRange {
            start: date("2027-01-20"),
            end: date("2027-01-19"),
        })
    );
    assert_eq!(periods.share_from("jan 2027"), Err(Error::InvalidDate));
    assert_eq!(periods.share_to("2027-02-30"), Err(Error::InvalidDate));

    // Mistakes in the periods come first.
    assert_eq!(
        dq::billing_periods("2027-01-15", "month", 0).share_from("2027-01-20"),
        Err(Error::InvalidCount)
    );
    assert_eq!(
        dq::billing_periods("2027-01-15", "fortnight", 1).share_from("2027-01-20"),
        Err(Error::InvalidInterval("fortnight".into()))
    );
    assert_eq!(
        Error::DateOutsidePeriods(date("2027-01-14")).to_string(),
        "2027-01-14 is not in these billing periods, check start and count"
    );
}
