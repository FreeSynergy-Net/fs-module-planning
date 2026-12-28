//! The critical path: tasks without slack and the ties that hold them (pure, over `schedule`; the rows of the old planning core, ported).
//!
//! Pattern: Table of rows.

mod common;

use common::{DAY, at, days, edge, u};
use fs_plannings::{EdgeKind, Item, Span, critical_path, schedule};

fn item(uid: &str, long_days: i64, fixed: bool) -> Item {
    Item {
        uid: u(uid),
        duration: days(long_days),
        fixed_start: fixed.then(|| at(0)),
    }
}

#[test]
fn a_diamond_is_critical_along_its_long_branch_only() {
    // a(2) -> b(5) -> d(1) and a -> c(1) -> d: the branch through c has slack.
    let items = [
        item("a", 2, true),
        item("b", 5, false),
        item("c", 1, false),
        item("d", 1, false),
    ];
    let ties = [
        edge("a", "b", EdgeKind::FinishToStart),
        edge("a", "c", EdgeKind::FinishToStart),
        edge("b", "d", EdgeKind::FinishToStart),
        edge("c", "d", EdgeKind::FinishToStart),
    ];
    let planned = schedule(&items, &ties).expect("plan");
    let path = critical_path(&planned, &ties);
    assert_eq!(
        path.tasks().collect::<Vec<_>>(),
        [&u("a"), &u("b"), &u("d")]
    );
    assert!(path.has_edge(&ties[0]) && path.has_edge(&ties[2]));
    assert!(
        !path.has_edge(&ties[1]) && !path.has_edge(&ties[3]),
        "the short branch holds nothing"
    );
}

#[test]
fn a_gap_and_every_kind_of_tie_is_read_with_its_own_bound() {
    for kind in [
        EdgeKind::FinishToStart,
        EdgeKind::StartToStart,
        EdgeKind::FinishToFinish,
        EdgeKind::StartToFinish,
    ] {
        let items = [item("p", 4, true), item("s", 3, false)];
        let mut tie = edge("p", "s", kind);
        tie.gap = days(2);
        let planned = schedule(&items, &[tie.clone()]).expect("plan");
        if planned.len() == 2 {
            let path = critical_path(&planned, &[tie.clone()]);
            assert!(
                path.has_task(&u("p")) || path.has_task(&u("s")),
                "{kind:?}: something ends the plan"
            );
            let held = path.has_edge(&tie);
            let (p, s) = (&planned[0], &planned[1]);
            let two = Span::from_millis(2 * DAY);
            let expected = match kind {
                EdgeKind::FinishToStart => p.end.checked_add(two) == Some(s.start),
                EdgeKind::StartToStart => p.start.checked_add(two) == Some(s.start),
                EdgeKind::FinishToFinish => p.end.checked_add(two) == Some(s.end),
                EdgeKind::StartToFinish => p.start.checked_add(two) == Some(s.end),
            };
            assert_eq!(
                held,
                expected && path.has_task(&u("p")) && path.has_task(&u("s")),
                "{kind:?}"
            );
            if kind == EdgeKind::FinishToStart {
                // 4 days, then a 2 day lag: the successor starts on day 6.
                assert_eq!(s.start.since(at(0)), Some(days(6)));
                assert!(held, "a finish-to-start tie with a lag holds the plan");
            }
        }
    }
}

#[test]
fn a_lone_task_that_ends_the_plan_is_critical_and_holds_no_tie() {
    let items = [item("a", 2, true), item("long", 9, true)];
    let planned = schedule(&items, &[]).expect("plan");
    let path = critical_path(&planned, &[]);
    assert_eq!(path.tasks().collect::<Vec<_>>(), [&u("long")]);
    assert_eq!(path.edges().len(), 0);
}

#[test]
fn an_empty_plan_has_an_empty_path() {
    let path = critical_path(&[], &[]);
    assert_eq!(path.tasks().count(), 0);
}
