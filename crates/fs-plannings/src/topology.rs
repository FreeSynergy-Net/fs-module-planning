//! The order in which every predecessor comes first.
//!
//! Pattern: Pure function (Kahn's algorithm; ties by `uid`, so the result is the same each time).

use std::collections::BTreeMap;

use crate::{Edge, Item, TaskUid};

/// The items in an order where every predecessor comes first. Only edges between the given items count.
pub(crate) fn topological<'a>(items: &'a [Item], edges: &[&Edge]) -> Vec<&'a Item> {
    let mut waiting: BTreeMap<&TaskUid, usize> = items.iter().map(|i| (&i.uid, 0)).collect();
    for e in edges {
        if let Some(n) = waiting.get_mut(&e.to) {
            *n += 1;
        }
    }
    let by_uid: BTreeMap<&TaskUid, &Item> = items.iter().map(|i| (&i.uid, i)).collect();
    let mut ready: Vec<&TaskUid> = waiting
        .iter()
        .filter(|(_, n)| **n == 0)
        .map(|(u, _)| *u)
        .collect();
    ready.sort_by(|a, b| b.cmp(a));
    let mut out = Vec::with_capacity(items.len());
    while let Some(uid) = ready.pop() {
        out.push(by_uid[uid]);
        for e in edges.iter().filter(|e| e.from == *uid) {
            if let Some(n) = waiting.get_mut(&e.to) {
                *n -= 1;
                if *n == 0 {
                    ready.push(&e.to);
                    ready.sort_by(|a, b| b.cmp(a));
                }
            }
        }
    }
    out
}
