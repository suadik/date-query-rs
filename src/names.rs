const DAYS: [&str; 7] = [
    "sunday",
    "monday",
    "tuesday",
    "wednesday",
    "thursday",
    "friday",
    "saturday",
];

const MONTHS: [&str; 12] = [
    "january",
    "february",
    "march",
    "april",
    "may",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
];

/// Match a full name or its first three letters, in any case.
fn position(names: &[&str], text: &str) -> Option<i8> {
    let index = names.iter().position(|name| {
        text.eq_ignore_ascii_case(name) || text.eq_ignore_ascii_case(&name[..3])
    })?;
    i8::try_from(index).ok()
}

/// The number of a day of the week (0 = Sunday).
pub(crate) fn day_number(text: &str) -> Option<i8> {
    position(&DAYS, text)
}

/// The number of a month (1 = January).
pub(crate) fn month_number(text: &str) -> Option<i8> {
    position(&MONTHS, text).map(|index| index + 1)
}

/// The numbers of the first and last month in a quarter (`"q1"`) or a half-year (`"h1"`), counted
/// from the start of the year.
pub(crate) fn part_of_year(text: &str) -> Option<(i8, i8)> {
    match text.to_ascii_lowercase().as_str() {
        "q1" => Some((1, 3)),
        "q2" => Some((4, 6)),
        "q3" => Some((7, 9)),
        "q4" => Some((10, 12)),
        "h1" => Some((1, 6)),
        "h2" => Some((7, 12)),
        _ => None,
    }
}
