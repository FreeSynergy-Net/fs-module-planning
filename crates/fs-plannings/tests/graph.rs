//! The edges of a set of dependency rows, the cycles and the path a new edge would close (the rows of the old planning core, ported).
//!
//! Pattern: Table of rows.

mod common;

use common::{edge, hours, row};
use fs_plannings::{EdgeKind, Relation, cycles, edges_of, path_closing_cycle};

#[test]
fn the_holder_of_a_temporal_relation_is_the_predecessor_and_depends_on_is_the_other_way() {
    // RFC 9253: a holds FINISHTOSTART towards b; c depends on a (held by the dependent task).
    let rows = [
        row("a", "b", Relation::FinishToStart),
        row("c", "a", Relation::DependsOn),
        row("a", "z", Relation::Other),
    ];
    assert_eq!(
        edges_of(&rows),
        [
            edge("a", "b", EdgeKind::FinishToStart),
            edge("a", "c", EdgeKind::FinishToStart)
        ]
    );
    assert_eq!(row("a", "b", Relation::Other).edge(), None);
}

#[test]
fn an_edge_named_twice_is_kept_once_and_the_gap_travels() {
    let mut lagged = row("a", "b", Relation::StartToStart);
    lagged.gap = hours(-4);
    let edges = edges_of(&[lagged.clone(), lagged]);
    assert_eq!(edges.len(), 1);
    assert_eq!(edges[0].gap, hours(-4));
}

#[test]
fn cycles_are_found_and_a_diamond_is_none() {
    let ring = [
        edge("a", "b", EdgeKind::FinishToStart),
        edge("b", "c", EdgeKind::FinishToStart),
        edge("c", "a", EdgeKind::FinishToStart),
    ];
    assert_eq!(cycles(&ring), [["a", "b", "c"].map(String::from).to_vec()]);
    let diamond = [
        edge("a", "b", EdgeKind::FinishToStart),
        edge("a", "c", EdgeKind::FinishToStart),
        edge("b", "d", EdgeKind::FinishToStart),
        edge("c", "d", EdgeKind::FinishToStart),
    ];
    assert_eq!(cycles(&diamond), Vec::<Vec<String>>::new());
    assert_eq!(
        cycles(&[edge("x", "x", EdgeKind::StartToStart)]),
        [vec!["x".to_string()]]
    );
}

#[test]
fn a_long_chain_does_not_overflow_the_stack() {
    let chain: Vec<_> = (0..20_000)
        .map(|i| {
            edge(
                &format!("t{i}"),
                &format!("t{}", i + 1),
                EdgeKind::FinishToStart,
            )
        })
        .collect();
    assert_eq!(cycles(&chain), Vec::<Vec<String>>::new());
    let closing = edge("t20000", "t0", EdgeKind::FinishToStart);
    assert_eq!(path_closing_cycle(&chain, &closing).unwrap().len(), 20_001);
}

#[test]
fn the_path_that_a_new_edge_would_close_is_named() {
    let edges = [
        edge("a", "b", EdgeKind::FinishToStart),
        edge("b", "c", EdgeKind::FinishToStart),
    ];
    assert_eq!(
        path_closing_cycle(&edges, &edge("c", "a", EdgeKind::FinishToStart)),
        Some(vec!["a".to_string(), "b".into(), "c".into()])
    );
    assert_eq!(
        path_closing_cycle(&edges, &edge("a", "c", EdgeKind::FinishToStart)),
        None
    );
    assert_eq!(
        path_closing_cycle(&[], &edge("z", "z", EdgeKind::FinishToStart)),
        Some(vec!["z".to_string()])
    );
}
