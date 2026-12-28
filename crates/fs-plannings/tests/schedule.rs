//! Schedule: earliest and latest start, slack, gaps, refusals (duplicate ids, cycles, moments out of range, an infeasible plan).
//!
//! Pattern: Table of rows.

mod common;

use common::{at, days, edge, hours, item, u};
use fs_plannings::{EdgeKind, Instant, Item, ScheduleError, Span, schedule};

#[test]
fn schedule_places_a_chain_and_finds_the_slack() {
    // a(2h) -> b(3h) -> d(1h); a -> c(1h) -> d: c has 2h of slack.
    let items = [
        item("a", 2, Some(0)),
        item("b", 3, None),
        item("c", 1, None),
        item("d", 1, None),
    ];
    let edges = [
        edge("a", "b", EdgeKind::FinishToStart),
        edge("a", "c", EdgeKind::FinishToStart),
        edge("b", "d", EdgeKind::FinishToStart),
        edge("c", "d", EdgeKind::FinishToStart),
    ];
    let plan = schedule(&items, &edges).unwrap();
    let get = |t: &str| plan.iter().find(|p| p.uid == u(t)).unwrap().clone();
    assert_eq!((get("b").start, get("b").end), (at(2), at(5)));
    assert_eq!(get("d").start, at(5));
    assert_eq!(get("b").slack, Span::ZERO);
    assert_eq!(get("c").slack, hours(2));
    assert_eq!(get("d").end, at(6));
}

#[test]
fn schedule_knows_the_other_three_ties() {
    let items = [item("a", 4, Some(0)), item("b", 2, None)];
    let start = |kind| {
        let plan = schedule(&items, &[edge("a", "b", kind)]).unwrap();
        plan.iter().find(|p| p.uid == u("b")).unwrap().start
    };
    assert_eq!(start(EdgeKind::StartToStart), at(0));
    assert_eq!(start(EdgeKind::FinishToFinish), at(2));
    assert_eq!(start(EdgeKind::StartToFinish), at(-2));
}

#[test]
fn schedule_does_not_place_what_has_no_anchor_and_refuses_cycles() {
    let items = [item("a", 1, None), item("b", 1, None)];
    assert_eq!(
        schedule(&items, &[edge("a", "b", EdgeKind::FinishToStart)]).unwrap(),
        []
    );
    assert_eq!(
        schedule(
            &items,
            &[
                edge("a", "b", EdgeKind::FinishToStart),
                edge("b", "a", EdgeKind::FinishToStart)
            ]
        ),
        Err(ScheduleError::Cycle(vec![u("a"), u("b")]))
    );
}

#[test]
fn a_gap_moves_the_successor_and_a_lead_pulls_it_forward() {
    let items = [item("a", 4, Some(0)), item("b", 2, None)];
    let with = |gap_hours: i64| {
        let mut tie = edge("a", "b", EdgeKind::FinishToStart);
        tie.gap = hours(gap_hours);
        let plan = schedule(&items, &[tie]).unwrap();
        plan.iter().find(|p| p.uid == u("b")).unwrap().start
    };
    assert_eq!(with(0), at(4));
    assert_eq!(with(24), at(28), "lag of one day");
    assert_eq!(with(-1), at(3), "lead of one hour");
    assert_eq!(days(1), hours(24));
}

#[test]
fn durations_that_leave_the_range_of_moments_are_an_error_not_a_panic() {
    let huge = Span::from_millis(i64::MAX / 2 + 1);
    let items = [
        Item {
            uid: u("a"),
            duration: huge,
            fixed_start: Some(Instant::from_millis(0)),
        },
        Item {
            uid: u("b"),
            duration: huge,
            fixed_start: None,
        },
    ];
    assert_eq!(
        schedule(&items, &[edge("a", "b", EdgeKind::FinishToStart)]),
        Err(ScheduleError::OutOfRange)
    );
}

#[test]
fn two_items_with_one_id_are_refused_and_named() {
    let items = [
        item("a", 1, Some(0)),
        item("b", 1, Some(1)),
        item("a", 2, Some(5)),
    ];
    assert_eq!(
        schedule(&items, &[]),
        Err(ScheduleError::DuplicateUid(u("a")))
    );
}
