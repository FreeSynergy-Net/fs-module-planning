//! Readiness: what a task waits for, from the standings and the edges handed in; duplicate ids are refused.
//!
//! Pattern: Table of rows.

mod common;

use common::{edge, row, u};
use fs_plannings::{
    DuplicateUid, EdgeKind, End, Readiness, Relation, Standing, Start, edges_of, readiness_of,
};

fn standing(uid: &str, start: Start, end: Option<End>) -> Standing {
    Standing {
        uid: u(uid),
        start,
        end,
    }
}

fn open(uid: &str) -> Standing {
    standing(uid, Start::NotStarted, None)
}

fn judged(
    standings: &[Standing],
    edges: &[fs_plannings::Edge],
) -> std::collections::BTreeMap<fs_plannings::TaskUid, Readiness> {
    readiness_of(standings, edges).unwrap()
}

#[test]
fn readiness_follows_the_predecessors() {
    let edges = edges_of(&[row("paint", "carpet", Relation::FinishToStart)]);
    let r = judged(&[open("paint"), open("carpet")], &edges);
    assert_eq!(r[&u("paint")], Readiness::Ready);
    assert_eq!(r[&u("carpet")], Readiness::Blocked(vec![u("paint")]));
    let done = standing("paint", Start::Started, Some(End::Frees));
    let r = judged(&[done, open("carpet")], &edges);
    assert_eq!(r[&u("paint")], Readiness::Done);
    assert_eq!(r[&u("carpet")], Readiness::Ready);
}

#[test]
fn start_to_start_waits_only_until_the_other_has_started() {
    let edges = [edge("a", "b", EdgeKind::StartToStart)];
    let started = standing("a", Start::Started, None);
    assert_eq!(
        judged(&[started, open("b")], &edges)[&u("b")],
        Readiness::Ready
    );
    assert_eq!(
        judged(&[open("a"), open("b")], &edges)[&u("b")],
        Readiness::Blocked(vec![u("a")])
    );
}

#[test]
fn finish_to_finish_does_not_keep_a_task_from_starting() {
    let edges = [edge("a", "b", EdgeKind::FinishToFinish)];
    assert_eq!(
        judged(&[open("a"), open("b")], &edges)[&u("b")],
        Readiness::Ready
    );
}

#[test]
fn a_stopping_ending_of_a_predecessor_never_frees_the_task() {
    let edges = [edge("a", "b", EdgeKind::FinishToStart)];
    let stopped = standing("a", Start::Started, Some(End::Stops));
    let r = judged(&[stopped, open("b")], &edges);
    assert_eq!(r[&u("a")], Readiness::Done);
    assert_eq!(r[&u("b")], Readiness::DependencyCancelled(vec![u("a")]));
}

#[test]
fn an_unknown_dependency_is_named_and_a_known_blocker_wins() {
    let edges = [edge("gone", "b", EdgeKind::FinishToStart)];
    assert_eq!(
        judged(&[open("b")], &edges)[&u("b")],
        Readiness::Unknown(vec![u("gone")])
    );
    let both = [
        edge("gone", "b", EdgeKind::FinishToStart),
        edge("a", "b", EdgeKind::FinishToStart),
    ];
    assert_eq!(
        judged(&[open("b"), open("a")], &both)[&u("b")],
        Readiness::Blocked(vec![u("a")])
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
    let r = judged(&all, &edges);
    let group = vec![u("a"), u("b"), u("c")];
    assert_eq!(r[&u("a")], Readiness::Conflict(group.clone()));
    assert_eq!(r[&u("c")], Readiness::Conflict(group));
    assert_eq!(r[&u("d")], Readiness::Ready);
}

#[test]
fn two_standings_with_one_id_are_refused_and_named() {
    assert_eq!(
        readiness_of(&[open("a"), open("b"), open("a")], &[]),
        Err(DuplicateUid(u("a")))
    );
}
