use jiff::civil::Date;

use crate::calendar::{Calendar, Move, WorkingDay};
use crate::error::Error;
use crate::period::{Period, Periods, read_date};
use crate::repeat::{add_days, parse_amount};

/// How long a customer has to pay an invoice. Make it with
/// [`payment_terms`](crate::payment_terms()), and finish it with [`due_date`](Self::due_date).
///
/// Each step makes new terms and doesn't change the original. Invalid input to an earlier step,
/// such as misspelled terms, is returned as an error by `due_date`.
#[derive(Clone, Debug)]
#[must_use = "payment terms do nothing until `due_date` is called"]
pub struct PaymentTerms(Result<Terms, Error>);

#[derive(Clone, Debug)]
struct Terms {
    days: i64,
    from_month_end: bool,
    calendar: Calendar,
    move_to: Option<Move>,
}

impl PaymentTerms {
    pub(crate) fn new(terms: &str, calendar: Calendar) -> Self {
        let terms = parse_terms(terms)
            .map(|(days, from_month_end)| Terms {
                days,
                from_month_end,
                calendar,
                move_to: None,
            })
            .ok_or_else(|| Error::InvalidTerms(terms.to_owned()));
        Self(terms)
    }

    /// Add holidays, such as `"2026-12-25"`. Use `"25 dec"` or `"good friday"` for one that comes
    /// back every year. Whole months, quarters and years work too. They matter once you move due
    /// dates.
    pub fn holidays(&self, periods: impl Into<Periods>) -> Self {
        self.change(|terms| terms.calendar.add_holidays(periods.into()))
    }

    /// Move due dates that fall on a weekend or holiday.
    pub fn move_to(&self, day: WorkingDay) -> Self {
        self.set_move(Move {
            to: day,
            same_month: false,
        })
    }

    /// Move due dates that fall on a weekend or holiday, but keep them in the same month. A date
    /// that would leave its month moves the other way.
    pub fn move_within_month(&self, day: WorkingDay) -> Self {
        self.set_move(Move {
            to: day,
            same_month: true,
        })
    }

    /// The date to pay an invoice by, from the date on the invoice.
    pub fn due_date(&self, invoice_date: impl Into<Period>) -> Result<Date, Error> {
        let terms = self.0.as_ref().map_err(Error::clone)?;
        let invoice_date = read_date(invoice_date)?;
        let from = if terms.from_month_end {
            invoice_date.last_of_month()
        } else {
            invoice_date
        };

        let due = add_days(from, terms.days).ok_or(Error::DueDateOutOfRange)?;
        match terms.move_to {
            Some(move_to) => move_to.apply(due, &terms.calendar, Error::DueDateOutOfRange),
            None => Ok(due),
        }
    }

    fn set_move(&self, move_to: Move) -> Self {
        self.change(|terms| {
            terms.move_to = Some(move_to);
            Ok(())
        })
    }

    fn change(&self, change: impl FnOnce(&mut Terms) -> Result<(), Error>) -> Self {
        Self(self.0.clone().and_then(|mut terms| {
            change(&mut terms)?;
            Ok(terms)
        }))
    }
}

/// The number of days, and whether they are counted from the end of the month.
fn parse_terms(text: &str) -> Option<(i64, bool)> {
    let (days, from_month_end) = match text.strip_suffix(" from month end") {
        Some(days) => (days, true),
        None => (text, false),
    };
    let (amount, unit) = days.split_once(' ')?;
    matches!(unit, "day" | "days").then_some((parse_amount(amount)?, from_month_end))
}
