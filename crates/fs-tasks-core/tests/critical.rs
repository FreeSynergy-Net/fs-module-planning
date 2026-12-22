//! The critical path: tasks without slack and the ties that hold them (pure, over `schedule`).

use chrono::{DateTime, Duration, TimeZone, Utc};
use fs_module_planning_tasks_core::plan::{Edge, EdgeKind, Item, critical_path, schedule};

fn day(n: i64) -> Duration {
    Duration::days(n)
}

fn t0() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 1, 5, 0, 0, 0)
        .single()
        .expect("date")
}

fn item(uid: &str, days: i64, fixed: bool) -> Item {
    Item {
        uid: uid.into(),
        duration: day(days),
        fixed_start: fixed.then(t0),
    }
}

fn edge(from: &str, to: &str, kind: EdgeKind, gap: Duration) -> Edge {
    Edge {
        from: from.into(),
        to: to.into(),
        kind,
        gap,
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
        edge("a", "b", EdgeKind::FinishToStart, Duration::zero()),
        edge("a", "c", EdgeKind::FinishToStart, Duration::zero()),
        edge("b", "d", EdgeKind::FinishToStart, Duration::zero()),
        edge("c", "d", EdgeKind::FinishToStart, Duration::zero()),
    ];
    let planned = schedule(&items, &ties).expect("plan");
    let path = critical_path(&planned, &ties);
    assert_eq!(path.tasks().collect::<Vec<_>>(), ["a", "b", "d"]);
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
        let ties = [edge("p", "s", kind, day(2))];
        let planned = schedule(&items, &ties).expect("plan");
        if planned.len() == 2 {
            let path = critical_path(&planned, &ties);
            assert!(
                path.has_task("p") || path.has_task("s"),
                "{kind:?}: something ends the plan"
            );
            // the tie fixes the successor wherever the plan placed it by that tie
            let held = path.has_edge(&ties[0]);
            let p = &planned[0];
            let s = &planned[1];
            let expected = match kind {
                EdgeKind::FinishToStart => p.end + day(2) == s.start,
                EdgeKind::StartToStart => p.start + day(2) == s.start,
                EdgeKind::FinishToFinish => p.end + day(2) == s.end,
                EdgeKind::StartToFinish => p.start + day(2) == s.end,
            };
            assert_eq!(
                held,
                expected && path.has_task("p") && path.has_task("s"),
                "{kind:?}"
            );
            if kind == EdgeKind::FinishToStart {
                // 4 days from the 5th, then a 2 day lag: the successor starts on the 11th and ends on the 14th.
                assert_eq!(s.start, t0() + day(6));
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
    assert_eq!(path.tasks().collect::<Vec<_>>(), ["long"]);
    assert_eq!(path.edges().len(), 0);
}

#[test]
fn an_empty_plan_has_an_empty_path() {
    let path = critical_path(&[], &[]);
    assert_eq!(path.tasks().count(), 0);
}
