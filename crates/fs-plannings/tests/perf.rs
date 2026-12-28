//! A long plan is scheduled at once: edges are indexed by task id, so no pass loops over all edges for every task.
//!
//! Pattern: Table of rows (one big chain; it finishes, whatever the machine).

mod common;

use common::{at, edge, item};
use fs_plannings::{EdgeKind, schedule};

#[test]
fn a_chain_of_twenty_thousand_tasks_is_scheduled() {
    let count = 20_000;
    let items: Vec<_> = (0..count)
        .map(|i| item(&format!("t{i}"), 1, (i == 0).then_some(0)))
        .collect();
    let edges: Vec<_> = (0..count - 1)
        .map(|i| {
            edge(
                &format!("t{i}"),
                &format!("t{}", i + 1),
                EdgeKind::FinishToStart,
            )
        })
        .collect();
    let plan = schedule(&items, &edges).unwrap();
    assert_eq!(plan.len(), usize::try_from(count).unwrap());
    let last = plan.iter().find(|p| p.uid.as_str() == "t19999").unwrap();
    assert_eq!(last.end, at(count));
    assert!(plan.iter().all(|p| p.slack.is_zero()));
}
