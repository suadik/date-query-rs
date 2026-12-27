use jiff::ToSpan;
use jiff::civil::Date;

use crate::names::month_number;

/// A day that comes back every year.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DayOfYear {
    /// The month (1 = January).
    pub(crate) month: i8,
    pub(crate) day: i8,
}

impl DayOfYear {
    /// Parse a day and a month (`"25 dec"`). A day that no year has, such as `"31 apr"`, is
    /// rejected.
    pub(crate) fn parse(text: &str) -> Option<Self> {
        let mut words = text.split_whitespace();
        let (Some(day), Some(month), None) = (words.next(), words.next(), words.next()) else {
            return None;
        };
        if day.len() > 2 || !day.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        let day = day.parse().ok()?;
        let month = month_number(month)?;
        // 2000 is a leap year, so "29 feb" is accepted.
        Date::new(2000, month, day).ok()?;
        Some(Self { month, day })
    }
}

/// A holiday that comes back every year.
#[derive(Clone, Copy, Debug)]
pub(crate) enum YearlyDate {
    /// The same day each year.
    Fixed(DayOfYear),
    /// A number of days after Easter Sunday.
    FromEaster(i32),
}

impl YearlyDate {
    /// Parse a day (`"25 dec"`) or a holiday that moves with Easter (`"good friday"`).
    pub(crate) fn parse(text: &str) -> Option<Self> {
        let words: Vec<_> = text.split_whitespace().collect();
        let days_after_easter = match words.join(" ").to_ascii_lowercase().as_str() {
            "maundy thursday" => -3,
            "good friday" => -2,
            "easter" | "easter sunday" => 0,
            "easter monday" => 1,
            "ascension day" => 39,
            "whit monday" => 50,
            "corpus christi" => 60,
            _ => return DayOfYear::parse(text).map(Self::Fixed),
        };
        Some(Self::FromEaster(days_after_easter))
    }

    pub(crate) fn matches(self, date: Date) -> bool {
        match self {
            Self::Fixed(DayOfYear { month, day }) => date.month() == month && date.day() == day,
            Self::FromEaster(days) => {
                easter_sunday(date.year()).and_then(|easter| easter.checked_add(days.days()).ok())
                    == Some(date)
            }
        }
    }
}

/// Easter Sunday in Western churches, by the anonymous Gregorian algorithm.
fn easter_sunday(year: i16) -> Option<Date> {
    let year_number = i32::from(year);
    let century = year_number / 100;
    let year_of_century = year_number % 100;
    let moon_cycle = year_number % 19;
    let moon_drift = (century - (century + 8) / 25 + 1) / 3;
    let full_moon = (19 * moon_cycle + century - century / 4 - moon_drift + 15) % 30;
    let to_sunday =
        (32 + 2 * (century % 4) + 2 * (year_of_century / 4) - full_moon - year_of_century % 4) % 7;
    let correction = (moon_cycle + 11 * full_moon + 22 * to_sunday) / 451;
    // Counted in days from 22 March, the earliest that Easter can be.
    let days = full_moon + to_sunday - 7 * correction;
    Date::new(year, 3, 22).ok()?.checked_add(days.days()).ok()
}
