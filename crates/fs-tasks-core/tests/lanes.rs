//! The stored lane of a board: the order key as the one truth (insert between, move, remove keep the order total, no gap, no cycle),
//! the colour as the canonical text, and the count over subtasks (with a cycle and a depth limit).
//!
//! Pattern: Contract test (the rows of CUT-lane-object-color-2026-12-23, pure over `Board`).

use std::collections::BTreeMap;

use fs_kernel_types::{BasicValue, Color};
use fs_module_planning_tasks_core::model::{Board, Column, LaneCount, LaneLimits};

fn ids(b: &Board) -> Vec<&str> {
    b.columns.iter().map(|c| c.id.as_str()).collect()
}

/// The order is total and consistent: ranks strictly rise along the list, and the neighbours (`after`, `before`) chain from the first
/// lane to the last one through every lane exactly once (no gap, no cycle).
fn assert_total(b: &Board) {
    let ranks: Vec<&str> = b.columns.iter().map(|c| c.rank.as_str()).collect();
    assert!(
        ranks.iter().all(|r| !r.is_empty()),
        "every lane has a key: {ranks:?}"
    );
    assert!(
        ranks.windows(2).all(|w| w[0] < w[1]),
        "keys rise: {ranks:?}"
    );
    let mut walked = Vec::new();
    let mut at = b.columns.first().map(|c| c.id.as_str());
    while let Some(id) = at {
        assert!(!walked.contains(&id), "a cycle at {id}");
        assert_eq!(
            b.lane_neighbours(id).0,
            walked.last().copied(),
            "after of {id}"
        );
        walked.push(id);
        at = b.lane_neighbours(id).1;
    }
    assert_eq!(walked, ids(b), "no lane is left out");
}

fn limits() -> LaneLimits {
    LaneLimits::default()
}

#[test]
fn a_standard_board_is_keyed_and_the_neighbours_follow_the_keys() {
    let b = Board::standard("w");
    assert_total(&b);
    assert_eq!(b.lane_neighbours("todo"), (None, Some("doing")));
    assert_eq!(b.lane_neighbours("closed"), (Some("done"), None));
}

#[test]
fn an_old_board_without_keys_is_keyed_by_position_and_a_second_run_changes_nothing() {
    let mut b = Board::standard("w");
    for c in &mut b.columns {
        c.rank.clear();
    }
    b.keyed(&limits());
    assert_total(&b);
    let before = b.clone();
    b.keyed(&limits());
    assert_eq!(b, before);
}

#[test]
fn insert_between_writes_one_new_key_and_leaves_the_others_alone() {
    let mut b = Board::standard("w");
    let old: BTreeMap<String, String> = b
        .columns
        .iter()
        .map(|c| (c.id.clone(), c.rank.clone()))
        .collect();
    b.insert_column(
        Column::new("review", "Review", &[]),
        Some("doing"),
        &limits(),
    )
    .unwrap();
    assert_eq!(ids(&b), ["todo", "doing", "review", "done", "closed"]);
    assert_total(&b);
    for c in b.columns.iter().filter(|c| c.id != "review") {
        assert_eq!(old[&c.id], c.rank, "{} is not written", c.id);
    }
    b.insert_column(Column::new("first", "First", &[]), None, &limits())
        .unwrap();
    assert_eq!(ids(&b)[0], "first");
    assert_total(&b);
    assert!(
        b.insert_column(Column::new("x", "X", &[]), Some("nowhere"), &limits())
            .is_err()
    );
    assert!(
        b.insert_column(Column::new("todo", "T", &[]), None, &limits())
            .is_err(),
        "an id twice"
    );
}

#[test]
fn a_move_writes_only_the_key_of_the_moved_lane() {
    let mut b = Board::standard("w");
    let old: BTreeMap<String, String> = b
        .columns
        .iter()
        .map(|c| (c.id.clone(), c.rank.clone()))
        .collect();
    b.move_column("closed", Some("todo"), &limits()).unwrap();
    assert_eq!(ids(&b), ["todo", "closed", "doing", "done"]);
    assert_total(&b);
    for c in b.columns.iter().filter(|c| c.id != "closed") {
        assert_eq!(old[&c.id], c.rank);
    }
    b.move_column("done", None, &limits()).unwrap();
    assert_eq!(ids(&b)[0], "done");
    assert_total(&b);
    assert!(b.move_column("done", Some("done"), &limits()).is_err());
    let kept = b.clone();
    assert!(b.move_column("done", Some("nowhere"), &limits()).is_err());
    assert_eq!(b, kept, "a refused move changes nothing");
}

#[test]
fn remove_keeps_the_order_total() {
    let mut b = Board::standard("w");
    b.remove_column("doing");
    assert_total(&b);
    assert_eq!(b.lane_neighbours("todo").1, Some("done"));
    b.remove_column("todo");
    b.remove_column("closed");
    assert_total(&b);
    assert_eq!(b.lane_neighbours("done"), (None, None));
}

#[test]
fn keys_stay_valid_after_many_moves_and_a_long_key_renumbers_the_board_once() {
    let mut b = Board::standard("w");
    let tight = LaneLimits {
        rank_len: 24,
        depth: 64,
    };
    for i in 0..200 {
        let (id, after) = if i % 2 == 0 {
            ("closed", "todo")
        } else {
            ("done", "todo")
        };
        b.move_column(id, Some(after), &tight).unwrap();
        assert_total(&b);
        assert!(
            b.columns.iter().all(|c| c.rank.len() <= 24),
            "{:?}",
            b.columns.iter().map(|c| c.rank.len()).collect::<Vec<_>>()
        );
    }
}

#[test]
fn a_list_written_in_another_order_is_keyed_again_without_a_cycle() {
    let mut b = Board::standard("w");
    b.columns.reverse();
    b.keyed(&limits());
    assert_eq!(ids(&b), ["closed", "done", "doing", "todo"]);
    assert_total(&b);
}

#[test]
fn a_colour_is_stored_canonical_and_a_stored_text_that_is_not_one_is_a_problem() {
    let mut c = Column::new("a", "A", &[]);
    assert_eq!(
        c.color(),
        None,
        "no colour: the drawing keeps the style colour"
    );
    c.set_color(Some(Color::parse("#F00").unwrap()));
    let short = c.color.clone();
    c.set_color(Some(Color::parse("#ff0000").unwrap()));
    assert_eq!(short, c.color);
    assert_eq!(c.color.as_deref(), Some("#ff0000"));
    c.set_color(None);
    assert_eq!(c.color, None);
    let mut b = Board::standard("w");
    assert_eq!(b.problem(), None);
    b.columns[0].color = Some("#FF0000".into());
    assert!(b.problem().is_some(), "not canonical");
    b.columns[0].color = Some("red".into());
    assert!(b.problem().is_some(), "not hex");
    b.columns[0].color = Some("#ff0000".into());
    assert_eq!(b.problem(), None);
}

fn tree(edges: &[(&str, &[&str])]) -> BTreeMap<String, Vec<String>> {
    edges
        .iter()
        .map(|(p, k)| ((*p).to_owned(), k.iter().map(|s| (*s).to_owned()).collect()))
        .collect()
}

fn cards(c: &[&str]) -> Vec<String> {
    c.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn the_count_has_every_card_and_every_subtask_once() {
    let children = tree(&[("a", &["b", "c"]), ("b", &["d"]), ("c", &["d"]), ("e", &[])]);
    let got = LaneCount::of(&cards(&["a", "e"]), &children, &limits());
    assert_eq!(
        got,
        LaneCount {
            count: 5,
            members: cards(&["a", "b", "c", "d", "e"]),
            cycle: None
        },
        "a b c d e: d is reached twice and counted once"
    );
    assert_eq!(LaneCount::of(&[], &children, &limits()).count, 0);
}

#[test]
fn a_cycle_is_named_and_the_count_is_what_was_reached() {
    let children = tree(&[("a", &["b"]), ("b", &["a"])]);
    let got = LaneCount::of(&cards(&["a"]), &children, &limits());
    assert_eq!(got.count, 2);
    assert_eq!(got.cycle.as_deref(), Some("cycle at a"));
}

#[test]
fn a_chain_deeper_than_the_limit_is_reported_not_cut_silently() {
    let chain: Vec<(String, Vec<String>)> = (0..10)
        .map(|i| (format!("t{i}"), vec![format!("t{}", i + 1)]))
        .collect();
    let children: BTreeMap<_, _> = chain.into_iter().collect();
    let shallow = LaneLimits {
        rank_len: 64,
        depth: 3,
    };
    let got = LaneCount::of(&cards(&["t0"]), &children, &shallow);
    assert_eq!(got.count, 3);
    assert!(
        got.cycle
            .as_deref()
            .is_some_and(|c| c.starts_with("deeper than 3 at ")),
        "{got:?}"
    );
    let deep = LaneCount::of(&cards(&["t0"]), &children, &limits());
    assert_eq!(deep.count, 11);
    assert_eq!(deep.cycle, None);
}
