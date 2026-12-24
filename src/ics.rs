use std::time::{SystemTime, UNIX_EPOCH};

use jiff::Timestamp;
use jiff::tz::Offset;

use crate::error::Error;
use crate::schedule::ScheduledDate;

const REMINDER_HOUR: u16 = 9;

/// What the events of a calendar file look like, for [`to_calendar`](crate::Schedule::to_calendar).
///
/// Text makes one with that title, so you only need this type to add a reminder or an id.
///
/// ```
/// let event = dates_query::CalendarEvent::new("Installment {n} of {count}")
///     .reminder(1)
///     .id("order-1042");
/// let file = dates_query::schedule("2027-01-31", "month", 3).to_calendar(event)?;
/// assert!(file.contains("SUMMARY:Installment 1 of 3"));
/// # Ok::<(), dates_query::Error>(())
/// ```
#[derive(Clone, Debug)]
#[must_use = "an event does nothing until it is passed to `to_calendar`"]
pub struct CalendarEvent {
    title: String,
    reminder: Option<u16>,
    id: Option<String>,
}

impl CalendarEvent {
    /// Set the title. `{n}` becomes the number of the event, counting from 1, and `{count}` how
    /// many there are.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            reminder: None,
            id: None,
        }
    }

    /// Remind this many days before each date, at 9 in the morning. 0 is the day itself.
    pub fn reminder(mut self, days_before: u16) -> Self {
        self.reminder = Some(days_before);
        self
    }

    /// Set your own name for the schedule, such as `"order-1042"`.
    ///
    /// Calendars use it to tell events apart, so give each schedule its own when several go in one
    /// calendar. Without it, it comes from the title.
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Write dates as the text of an iCalendar (.ics) file, with an all-day event for each.
    pub(crate) fn format(&self, dates: &[ScheduledDate]) -> Result<String, Error> {
        if self.title.trim().is_empty() {
            return Err(Error::InvalidTitle);
        }
        let schedule = match &self.id {
            Some(id) if id.trim().is_empty() => return Err(Error::InvalidId),
            Some(id) => escape_text(id),
            None => hash(&self.title),
        };
        let created = Offset::UTC
            .to_datetime(now())
            .strftime("%Y%m%dT%H%M%SZ")
            .to_string();
        let count = dates.len().to_string();

        let mut file = CalendarFile::default();
        file.line("BEGIN:VCALENDAR");
        file.line("VERSION:2.0");
        file.line("PRODID:-//dates-query//dates-query//EN");
        for (index, scheduled) in dates.iter().enumerate() {
            let ScheduledDate { due, date } = scheduled;
            let number = (index + 1).to_string();
            let title = self
                .title
                .replace("{n}", &number)
                .replace("{count}", &count);
            let title = escape_text(&title);

            file.line("BEGIN:VEVENT");
            file.line(&format!("UID:{due}-{number}-{schedule}@dates-query"));
            file.line(&format!("DTSTAMP:{created}"));
            file.line(&format!("DTSTART;VALUE=DATE:{}", date.strftime("%Y%m%d")));
            file.line(&format!("SUMMARY:{title}"));
            if scheduled.moved() {
                let direction = if date > due { "next" } else { "previous" };
                let due = due.strftime("%-d %b %Y");
                let text = format!("Due {due}, moved to the {direction} working day");
                file.line(&format!("DESCRIPTION:{}", escape_text(&text)));
            }
            // A payment doesn't make the whole day busy.
            file.line("TRANSP:TRANSPARENT");
            if let Some(days) = self.reminder {
                file.line("BEGIN:VALARM");
                file.line("ACTION:DISPLAY");
                file.line(&format!("DESCRIPTION:{title}"));
                file.line(&format!("TRIGGER:{}", trigger(days)));
                file.line("END:VALARM");
            }
            file.line("END:VEVENT");
        }
        file.line("END:VCALENDAR");
        Ok(file.0)
    }
}

impl From<&str> for CalendarEvent {
    fn from(title: &str) -> Self {
        Self::new(title)
    }
}

impl From<&String> for CalendarEvent {
    fn from(title: &String) -> Self {
        Self::new(title)
    }
}

impl From<String> for CalendarEvent {
    fn from(title: String) -> Self {
        Self::new(title)
    }
}

#[derive(Default)]
struct CalendarFile(String);

impl CalendarFile {
    /// Add a line, split at 75 bytes as the format asks. The lines after the first start with a
    /// space.
    fn line(&mut self, line: &str) {
        let mut length = 0;
        for character in line.chars() {
            if length + character.len_utf8() > 75 {
                self.0.push_str("\r\n ");
                length = 1;
            }
            self.0.push(character);
            length += character.len_utf8();
        }
        self.0.push_str("\r\n");
    }
}

/// Escape text, so that a comma or a new line in it can't end the value.
fn escape_text(text: &str) -> String {
    let text = text.replace("\r\n", "\n");
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '\\' | ';' | ',' => escaped.extend(['\\', character]),
            '\r' | '\n' => escaped.push_str("\\n"),
            _ => escaped.push(character),
        }
    }
    escaped
}

/// A short code for a text (FNV-1a). The npm package gives the same one.
fn hash(text: &str) -> String {
    let code = text.chars().fold(0x811c_9dc5_u32, |code, character| {
        (code ^ u32::from(character)).wrapping_mul(0x0100_0193)
    });
    format!("{code:08x}")
}

/// When to remind, counted from the midnight that the event starts.
fn trigger(days_before: u16) -> String {
    let Some(whole_days) = days_before.checked_sub(1) else {
        return format!("PT{REMINDER_HOUR}H");
    };
    let hours = 24 - REMINDER_HOUR;
    match whole_days {
        0 => format!("-PT{hours}H"),
        _ => format!("-P{whole_days}DT{hours}H"),
    }
}

/// The current time, or 1970 for a clock that is set outside the calendar.
fn now() -> Timestamp {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|elapsed| i64::try_from(elapsed.as_secs()).ok())
        .and_then(|seconds| Timestamp::from_second(seconds).ok())
        .unwrap_or(Timestamp::UNIX_EPOCH)
}
