use jiff::civil::Date;

use crate::error::Error;
use crate::names::month_range;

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

/// A year, a half-year, a quarter, a month or a single date.
///
/// You don't need to make this type yourself, because the queries accept a year (`2020` or
/// `"2020"`), a half-year (`"h1 2020"`), a quarter (`"q1 2020"`), a month (`"mar 2020"` or
/// `"March 2020"`), a date (`"2020-03-10"`) or a [`Date`].
#[derive(Clone, Debug)]
pub struct Period(Result<Span, Error>);

impl Period {
    pub(crate) fn span(self) -> Result<Span, Error> {
        self.0
    }

    /// The date, or `None` when this is a month, a year or not recognised.
    pub(crate) fn date(self) -> Option<Date> {
        let span = self.0.ok()?;
        (span.first == span.last).then_some(span.first)
    }
}

fn parse(text: &str) -> Option<Span> {
    let mut words = text.split_whitespace();

    match (words.next(), words.next(), words.next()) {
        (Some(word), None, None) if word.contains('-') => {
            let date = parse_date(word)?;
            Some(Span {
                first: date,
                last: date,
            })
        }
        (Some(year), None, None) => {
            let year = parse_number(year, 4)?;
            Some(Span {
                first: Date::new(year, 1, 1).ok()?,
                last: Date::new(year, 12, 31).ok()?,
            })
        }
        (Some(month), Some(year), None) => {
            let year = parse_number(year, 4)?;
            let (first, last) = month_range(month)?;
            Some(Span {
                first: Date::new(year, first, 1).ok()?,
                last: Date::new(year, last, 1).ok()?.last_of_month(),
            })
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
        Self(Ok(Span {
            first: date,
            last: date,
        }))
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
    pub(crate) fn spans(self) -> Result<Vec<Span>, Error> {
        self.0.into_iter().map(Period::span).collect()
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
