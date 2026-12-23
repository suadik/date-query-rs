use jiff::civil::Date;

use crate::error::Error;
use crate::names::day_number;

/// Saturday and Sunday.
pub(crate) const DEFAULT_WEEKEND: DaySet = DaySet(0b100_0001);

/// A set of days of the week, one bit for each (bit 0 = Sunday).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DaySet(u8);

impl DaySet {
    const NONE: Self = Self(0);
    const ALL: Self = Self(0b111_1111);

    fn day(number: i8) -> Self {
        Self(1 << number)
    }

    fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    fn complement(self) -> Self {
        Self(!self.0 & Self::ALL.0)
    }

    pub(crate) fn contains(self, date: Date) -> bool {
        let day = Self::day(date.weekday().to_sunday_zero_offset());
        self.0 & day.0 != 0
    }
}

/// The days to look for: one name, or a list of them.
///
/// A name is a day (`"tue"`, `"Tuesday"`), `"weekday"` or `"weekend"`, in any case. You don't need
/// to make this type yourself, because the queries accept strings, arrays, slices and vectors.
#[derive(Clone, Debug)]
pub struct Days(Vec<String>);

impl Days {
    /// The days that the names stand for. A list without names matches nothing.
    pub(crate) fn resolve(&self, weekend: DaySet) -> Result<DaySet, Error> {
        self.union_of(|name| {
            if name.eq_ignore_ascii_case("weekend") {
                Ok(weekend)
            } else if name.eq_ignore_ascii_case("weekday") {
                Ok(weekend.complement())
            } else {
                parse_day(name)
            }
        })
    }

    /// The days that make up the weekend. Only names of single days are accepted.
    pub(crate) fn resolve_weekend(&self) -> Result<DaySet, Error> {
        match self.union_of(parse_day)? {
            DaySet::NONE | DaySet::ALL => Err(Error::InvalidWeekend),
            weekend => Ok(weekend),
        }
    }

    fn union_of(&self, parse: impl Fn(&str) -> Result<DaySet, Error>) -> Result<DaySet, Error> {
        self.0
            .iter()
            .try_fold(DaySet::NONE, |days, name| Ok(days.union(parse(name)?)))
    }
}

fn parse_day(name: &str) -> Result<DaySet, Error> {
    day_number(name)
        .map(DaySet::day)
        .ok_or_else(|| Error::InvalidDay(name.to_owned()))
}

impl From<&str> for Days {
    fn from(name: &str) -> Self {
        Self(vec![name.to_owned()])
    }
}

impl From<&String> for Days {
    fn from(name: &String) -> Self {
        Self::from(name.as_str())
    }
}

impl From<String> for Days {
    fn from(name: String) -> Self {
        Self(vec![name])
    }
}

impl<S: AsRef<str>> From<&[S]> for Days {
    fn from(names: &[S]) -> Self {
        Self(names.iter().map(|name| name.as_ref().to_owned()).collect())
    }
}

impl<S: AsRef<str>, const N: usize> From<&[S; N]> for Days {
    fn from(names: &[S; N]) -> Self {
        Self::from(names.as_slice())
    }
}

impl<S: AsRef<str>, const N: usize> From<[S; N]> for Days {
    fn from(names: [S; N]) -> Self {
        Self::from(names.as_slice())
    }
}

impl<S: AsRef<str>> From<&Vec<S>> for Days {
    fn from(names: &Vec<S>) -> Self {
        Self::from(names.as_slice())
    }
}

impl<S: AsRef<str>> From<Vec<S>> for Days {
    fn from(names: Vec<S>) -> Self {
        Self::from(names.as_slice())
    }
}
