//! Helpers of the rows: hours and days as spans, a day-zero instant, short constructors.
//!
//! Pattern: Test fixture (builders only).

#![allow(dead_code)]

use fs_plannings::{Dependency, Edge, EdgeKind, Instant, Item, Relation, Span, TaskUid};

pub const HOUR: i64 = 3_600_000;
pub const DAY: i64 = 24 * HOUR;

/// The id of a task in the rows; the rows use only valid ones.
pub fn u(text: &str) -> TaskUid {
    TaskUid::parse(text).expect("a valid task id")
}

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
        from: u(from),
        to: u(to),
        kind,
        gap: Span::ZERO,
    }
}

pub fn item(uid: &str, hours_long: i64, fixed: Option<i64>) -> Item {
    Item {
        uid: u(uid),
        duration: hours(hours_long),
        fixed_start: fixed.map(at),
    }
}

pub fn row(holder: &str, other: &str, relation: Relation) -> Dependency {
    Dependency {
        holder: u(holder),
        other: u(other),
        relation,
        gap: Span::ZERO,
    }
}
