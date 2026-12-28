//! Helpers of the rows: hours and days as spans, a day-zero instant, short constructors.
//!
//! Pattern: Test fixture (builders only).

#![allow(dead_code)]

use fs_plannings::{Dependency, Edge, EdgeKind, Instant, Item, Relation, Span};

pub const HOUR: i64 = 3_600_000;
pub const DAY: i64 = 24 * HOUR;

pub fn hours(n: i64) -> Span {
    Span::from_millis(n * HOUR)
}

pub fn days(n: i64) -> Span {
    Span::from_millis(n * DAY)
}

/// The moment `n` hours after the day zero of the rows.
pub fn at(n: i64) -> Instant {
    Instant::from_millis(1_793_000_000_000 + n * HOUR)
}

pub fn edge(from: &str, to: &str, kind: EdgeKind) -> Edge {
    Edge {
        from: from.into(),
        to: to.into(),
        kind,
        gap: Span::ZERO,
    }
}

pub fn item(uid: &str, hours_long: i64, fixed: Option<i64>) -> Item {
    Item {
        uid: uid.into(),
        duration: hours(hours_long),
        fixed_start: fixed.map(at),
    }
}

pub fn row(holder: &str, other: &str, relation: Relation) -> Dependency {
    Dependency {
        holder: holder.into(),
        other: other.into(),
        relation,
        gap: Span::ZERO,
    }
}
