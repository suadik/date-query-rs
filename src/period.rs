use jiff::civil::Date;

use crate::error::Error;
use crate::financial_year::Year;
use crate::names::{month_number, part_of_year};
use crate::yearly_date::YearlyDate;

/// The first and last date of a period.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Span {
    pub(crate) first: Date,
    pub(crate) last: Date,
}

impl Span {
    pub(crate) fn contains(self, date: Date) -> bool {
        self.first <= date && date <= self.last
    }
}

/// Dates to avoid.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Exclusion {
    Span(Span),
    Yearly(YearlyDate),
}

impl Exclusion {
    pub(crate) fn matches(self, date: Date) -> bool {
        match self {
            Self::Span(span) => span.contains(date),
            Self::Yearly(yearly) => yearly.matches(date),
        }
    }
}

/// A year, a half-year, a quarter, a month or a single date.
///
/// You don't need to make this type yourself, because the queries accept a year (`2020` or
/// `"2020"`), a half-year (`"h1 2020"`), a quarter (`"q1 2020"`), a month (`"mar 2020"` or
/// `"March 2020"`), a date (`"2020-03-10"`) or a [`Date`].
///
/// To leave out dates or add holidays, you can also use a day that comes back every year
/// (`"25 dec"`), or `"maundy thursday"`, `"good friday"`, `"easter sunday"`, `"easter monday"`,
/// `"ascension day"`, `"whit monday"` or `"corpus christi"`.
#[derive(Clone, Debug)]
pub struct Period(Result<Parsed, Error>);

#[derive(Clone, Debug)]
enum Parsed {
    /// A date or a named month, which are the same in every financial year.
    Fixed(Span),
    /// A year, a half-year or a quarter, whose dates depend on when the year starts.
    PartOfYear {
        text: String,
        year: i16,
        /// The first and last month, counted from 1 for the first month of the year.
        months: (i8, i8),
    },
    /// A day that comes back every year, which only works as a date to avoid.
    Yearly { text: String, date: YearlyDate },
}

impl Period {
    /// The first and last date. `financial_year` sets when years, half-years and quarters start.
    pub(crate) fn span(self, financial_year: Year) -> Result<Span, Error> {
        match self.0? {
            Parsed::Fixed(span) => Ok(span),
            Parsed::PartOfYear {
                text,
                year,
                months: (first, last),
            } => financial_year
                .months(year, first, last)
                .ok_or(Error::InvalidPeriod(text)),
            Parsed::Yearly { text, .. } => Err(Error::InvalidPeriod(text)),
        }
    }

    /// The dates that this stands for when it is left out or is a holiday.
    fn exclusion(self, financial_year: Year) -> Result<Exclusion, Error> {
        match self.0 {
            Ok(Parsed::Yearly { date, .. }) => Ok(Exclusion::Yearly(date)),
            _ => self.span(financial_year).map(Exclusion::Span),
        }
    }

    /// The date, or `None` when this is a month, a year or not recognised.
    pub(crate) fn date(self) -> Option<Date> {
        match self.0.ok()? {
            Parsed::Fixed(span) if span.first == span.last => Some(span.first),
            _ => None,
        }
    }
}

/// The date that a caller passed.
pub(crate) fn read_date(date: impl Into<Period>) -> Result<Date, Error> {
    date.into().date().ok_or(Error::InvalidDate)
}

fn parse(text: &str) -> Option<Parsed> {
    if let Some(date) = YearlyDate::parse(text) {
        return Some(Parsed::Yearly {
            text: text.to_owned(),
            date,
        });
    }

    let part_of = |year, months| Parsed::PartOfYear {
        text: text.to_owned(),
        year,
        months,
    };
    let mut words = text.split_whitespace();

    match (words.next(), words.next(), words.next()) {
        (Some(word), None, None) if word.contains('-') => {
            let date = parse_date(word)?;
            Some(Parsed::Fixed(Span {
                first: date,
                last: date,
            }))
        }
        (Some(year), None, None) => Some(part_of(parse_number(year, 4)?, (1, 12))),
        (Some(name), Some(year), None) => {
            let year = parse_number(year, 4)?;
            match month_number(name) {
                Some(month) => Year::CALENDAR.months(year, month, month).map(Parsed::Fixed),
                None => part_of_year(name).map(|months| part_of(year, months)),
            }
        }
        _ => None,
    }
}

/// Parse YYYY-MM-DD. Dates that do not exist, such as 2026-02-30, are rejected.
fn parse_date(text: &str) -> Option<Date> {
    let mut parts = text.splitn(3, '-');
    let year = parse_number(parts.next()?, 4)?;
    let month = parse_number(parts.next()?, 2)?;
    let day = parse_number(parts.next()?, 2)?;
    Date::new(year, month.try_into().ok()?, day.try_into().ok()?).ok()
}

/// Parse a number that is written with an exact number of digits.
fn parse_number(text: &str, digits: usize) -> Option<i16> {
    if text.len() == digits && text.bytes().all(|byte| byte.is_ascii_digit()) {
        text.parse().ok()
    } else {
        None
    }
}

impl From<&str> for Period {
    fn from(text: &str) -> Self {
        Self(parse(text).ok_or_else(|| Error::InvalidPeriod(text.to_owned())))
    }
}

impl From<&String> for Period {
    fn from(text: &String) -> Self {
        Self::from(text.as_str())
    }
}

impl From<String> for Period {
    fn from(text: String) -> Self {
        Self::from(text.as_str())
    }
}

/// A year. As in text, it must have four digits.
impl From<i32> for Period {
    fn from(year: i32) -> Self {
        Self::from(year.to_string())
    }
}

impl From<Date> for Period {
    fn from(date: Date) -> Self {
        Self(Ok(Parsed::Fixed(Span {
            first: date,
            last: date,
        })))
    }
}

/// One period, or a list of them, to leave out of a query or to add as holidays.
///
/// You don't need to make this type yourself, because [`except`](crate::DayQuery::except) and
/// [`holidays`](crate::Schedule::holidays) accept anything that a [`Period`] can be made from, and
/// arrays, slices and vectors of those.
#[derive(Clone, Debug)]
pub struct Periods(Vec<Period>);

impl Periods {
    pub(crate) fn exclusions(self, financial_year: Year) -> Result<Vec<Exclusion>, Error> {
        self.0
            .into_iter()
            .map(|period| period.exclusion(financial_year))
            .collect()
    }
}

impl From<&str> for Periods {
    fn from(period: &str) -> Self {
        Self(vec![period.into()])
    }
}

impl From<&String> for Periods {
    fn from(period: &String) -> Self {
        Self(vec![period.into()])
    }
}

impl From<String> for Periods {
    fn from(period: String) -> Self {
        Self(vec![period.into()])
    }
}

impl From<i32> for Periods {
    fn from(year: i32) -> Self {
        Self(vec![year.into()])
    }
}

impl From<Date> for Periods {
    fn from(date: Date) -> Self {
        Self(vec![date.into()])
    }
}

impl<P: Into<Period> + Clone> From<&[P]> for Periods {
    fn from(periods: &[P]) -> Self {
        Self(periods.iter().cloned().map(Into::into).collect())
    }
}

impl<P: Into<Period> + Clone, const N: usize> From<&[P; N]> for Periods {
    fn from(periods: &[P; N]) -> Self {
        Self::from(periods.as_slice())
    }
}

impl<P: Into<Period>, const N: usize> From<[P; N]> for Periods {
    fn from(periods: [P; N]) -> Self {
        Self(periods.into_iter().map(Into::into).collect())
    }
}

impl<P: Into<Period> + Clone> From<&Vec<P>> for Periods {
    fn from(periods: &Vec<P>) -> Self {
        Self::from(periods.as_slice())
    }
}

impl<P: Into<Period>> From<Vec<P>> for Periods {
    fn from(periods: Vec<P>) -> Self {
        Self(periods.into_iter().map(Into::into).collect())
    }
}
