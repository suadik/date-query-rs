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
