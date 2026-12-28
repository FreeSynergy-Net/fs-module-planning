//! Readiness: what a task waits for, from the standings and the edges handed in (the rows of the old planning core, ported).
//!
//! Pattern: Table of rows.

mod common;

use common::{edge, row};
use fs_plannings::{EdgeKind, End, Readiness, Relation, Standing, Start, edges_of, readiness_of};

fn standing(uid: &str, start: Start, end: Option<End>) -> Standing {
    Standing {
        uid: uid.into(),
        start,
        end,
    }
}

fn open(uid: &str) -> Standing {
    standing(uid, Start::NotStarted, None)
}

#[test]
fn readiness_follows_the_predecessors() {
    let edges = edges_of(&[row("paint", "carpet", Relation::FinishToStart)]);
    let r = readiness_of(&[open("paint"), open("carpet")], &edges);
    assert_eq!(r["paint"], Readiness::Ready);
    assert_eq!(r["carpet"], Readiness::Blocked(vec!["paint".into()]));
    let done = standing("paint", Start::Started, Some(End::Frees));
    let r = readiness_of(&[done, open("carpet")], &edges);
    assert_eq!(r["paint"], Readiness::Done);
    assert_eq!(r["carpet"], Readiness::Ready);
}

#[test]
fn start_to_start_waits_only_until_the_other_has_started() {
    let edges = [edge("a", "b", EdgeKind::StartToStart)];
    let started = standing("a", Start::Started, None);
    assert_eq!(
        readiness_of(&[started, open("b")], &edges)["b"],
        Readiness::Ready
    );
    assert_eq!(
        readiness_of(&[open("a"), open("b")], &edges)["b"],
        Readiness::Blocked(vec!["a".into()])
    );
}

#[test]
fn finish_to_finish_does_not_keep_a_task_from_starting() {
    let edges = [edge("a", "b", EdgeKind::FinishToFinish)];
    assert_eq!(
        readiness_of(&[open("a"), open("b")], &edges)["b"],
        Readiness::Ready
    );
}

#[test]
fn a_stopping_ending_of_a_predecessor_never_frees_the_task() {
    let edges = [edge("a", "b", EdgeKind::FinishToStart)];
    let stopped = standing("a", Start::Started, Some(End::Stops));
    let r = readiness_of(&[stopped, open("b")], &edges);
    assert_eq!(r["a"], Readiness::Done);
    assert_eq!(r["b"], Readiness::DependencyCancelled(vec!["a".into()]));
}

#[test]
fn an_unknown_dependency_is_named_and_a_known_blocker_wins() {
    let edges = [edge("gone", "b", EdgeKind::FinishToStart)];
    assert_eq!(
        readiness_of(&[open("b")], &edges)["b"],
        Readiness::Unknown(vec!["gone".into()])
    );
    let both = [
        edge("gone", "b", EdgeKind::FinishToStart),
        edge("a", "b", EdgeKind::FinishToStart),
    ];
    assert_eq!(
        readiness_of(&[open("b"), open("a")], &both)["b"],
        Readiness::Blocked(vec!["a".into()])
    );
}

#[test]
fn cycles_make_their_tasks_a_conflict() {
    let edges = [
        edge("a", "b", EdgeKind::FinishToStart),
        edge("b", "c", EdgeKind::FinishToStart),
        edge("c", "a", EdgeKind::FinishToStart),
    ];
    let all = [open("a"), open("b"), open("c"), open("d")];
    let r = readiness_of(&all, &edges);
    let group: Vec<String> = ["a", "b", "c"].map(String::from).to_vec();
    assert_eq!(r["a"], Readiness::Conflict(group.clone()));
    assert_eq!(r["c"], Readiness::Conflict(group));
    assert_eq!(r["d"], Readiness::Ready);
}
