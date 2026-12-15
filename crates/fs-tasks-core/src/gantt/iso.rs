//! Pattern: Value Object (spelling) - how a time, a length and a flag are written in the `gantt` vocabulary: exact text,
//! never a float.

use chrono::{DateTime, Duration, SecondsFormat, Utc};

/// The one place that spells values for the contract.
pub(super) struct Spelling;

impl Spelling {
    /// A UTC time as RFC 3339 text (`2026-01-05T00:00:00Z`).
    pub(super) fn instant(at: DateTime<Utc>) -> String {
        at.to_rfc3339_opts(SecondsFormat::Secs, true)
    }

    /// A length as an ISO 8601 duration (`P2D`, `-PT4H`, `PT0S`); a negative one is a lead.
    pub(super) fn duration(length: Duration) -> String {
        let seconds = length.num_seconds();
        let sign = if seconds < 0 { "-" } else { "" };
        let total = seconds.unsigned_abs();
        let (days, rest) = (total / 86_400, total % 86_400);
        let (hours, minutes, secs) = (rest / 3_600, rest % 3_600 / 60, rest % 60);
        let mut text = format!("{sign}P");
        if days > 0 {
            text += &days.to_string();
            text.push('D');
        }
        if rest > 0 {
            text.push('T');
            for (n, unit) in [(hours, 'H'), (minutes, 'M'), (secs, 'S')] {
                if n > 0 {
                    text += &n.to_string();
                    text.push(unit);
                }
            }
        } else if days == 0 {
            text.push_str("T0S");
        }
        text
    }

    /// A flag as `true` or `false`.
    pub(super) fn flag(on: bool) -> String {
        on.to_string()
    }
}
