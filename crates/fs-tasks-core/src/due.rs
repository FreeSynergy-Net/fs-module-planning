//! When a task is due, as a calendar shows it: a whole day, or a moment with its offset.
//!
//! Pattern: Value Object — made from the JSCalendar members `due`, `timeZone` and `showWithoutTime` (RFC 8984), written as RFC 3339
//! `full-date` or `date-time`. Nothing is guessed: a floating time with no zone of a viewer is only its day.

use std::fmt;

use chrono::{DateTime, FixedOffset, NaiveDate, SecondsFormat};

use crate::model::Task;
use crate::time::{Zone, parse_local};

/// The due time of one task.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DueTime {
    /// A whole day: the task has no time of day, or its floating time cannot be placed.
    Day(NaiveDate),
    /// A moment, with the offset of its zone.
    Moment(DateTime<FixedOffset>),
}

impl DueTime {
    /// The due time of `task`; a floating time (no `timeZone`) is placed in `viewer`. `None` without a `due` (or with one that is
    /// no time or zone: the repository validates on write, so that is a damaged task).
    pub fn of(task: &Task, viewer: Option<&Zone>) -> Option<Self> {
        let local = parse_local(task.due.as_deref()?).ok()?;
        if task.show_without_time == Some(true) {
            return Some(Self::Day(local.date()));
        }
        let zone = match task.time_zone.as_deref() {
            Some(name) => Zone::parse(name).ok()?,
            None => match viewer {
                Some(zone) => zone.clone(),
                None => return Some(Self::Day(local.date())),
            },
        };
        let utc = zone.to_utc(local);
        let east = (zone.to_local(utc) - utc.naive_utc()).num_seconds();
        let offset = FixedOffset::east_opt(i32::try_from(east).ok()?)?;
        Some(Self::Moment(utc.with_timezone(&offset)))
    }

    /// Whether it is a day without a time of day.
    pub fn is_all_day(self) -> bool {
        matches!(self, Self::Day(_))
    }
}

impl fmt::Display for DueTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Day(day) => write!(f, "{}", day.format("%Y-%m-%d")),
            Self::Moment(at) => f.write_str(&at.to_rfc3339_opts(SecondsFormat::Secs, false)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::DueTime;
    use crate::model::Task;
    use crate::time::Zone;

    fn shown(task: &Task, viewer: Option<&str>) -> Option<(String, bool)> {
        let zone = viewer.map(|z| Zone::parse(z).unwrap());
        DueTime::of(task, zone.as_ref()).map(|d| (d.to_string(), d.is_all_day()))
    }

    #[test]
    fn a_task_without_due_has_none() {
        assert_eq!(shown(&Task::new("t"), Some("Europe/Berlin")), None);
    }

    #[test]
    fn its_own_zone_wins_and_a_floating_time_is_placed_with_the_viewer() {
        let mut task = Task::new("t");
        task.due = Some("2026-07-01T09:30:00".into());
        let moment = |text: &str| Some((text.to_owned(), false));
        assert_eq!(
            shown(&task, Some("Europe/Berlin")),
            moment("2026-07-01T09:30:00+02:00")
        );
        task.time_zone = Some("America/New_York".into());
        assert_eq!(
            shown(&task, Some("Europe/Berlin")),
            moment("2026-07-01T09:30:00-04:00")
        );
    }

    #[test]
    fn without_a_time_of_day_or_a_zone_it_is_the_day() {
        let mut task = Task::new("t");
        task.due = Some("2026-12-03T00:00:00".into());
        let day = Some(("2026-12-03".to_owned(), true));
        assert_eq!(shown(&task, None), day);
        task.show_without_time = Some(true);
        task.time_zone = Some("Europe/Berlin".into());
        assert_eq!(shown(&task, Some("Europe/Berlin")), day);
    }
}
