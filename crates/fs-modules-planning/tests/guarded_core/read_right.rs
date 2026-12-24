//! The read right (`form.read`, asked by `fs_rpc::Guarded` for every record of a page): the rules of planning allow it on purpose, so a
//! page over `Guarded<PlanningCore>` is not empty, even for a provider that supports no command. A bot without a run gets nothing.
//!
//! Pattern: Strategy (`PlanningRules` is the Strategy under test; the wrapper only asks). There are no rights per person yet (only the
//! owner reaches the socket), so another person gets what the rules say: the same as the owner. Rights per person
//! replace the Strategy later and change this test then.
use fs_kernel_interfaces::Capabilities;
use fs_kernel_interfaces::module::Actor;
use fs_kernel_interfaces::owner::fake::person;
use fs_kernel_way::Caller as Peer;
use fs_module_planning::{PlanningCore, PlanningRules};
use fs_rpc::{Guarded, Ports};
use tokio::task::LocalSet;

use super::fixture::{FORM, World, world};
use super::{OWNER, open};

async fn rows_for(w: &World, actor: fn() -> Actor, caps: Capabilities) -> Vec<String> {
    let core = PlanningCore::with_rules(w.repo.clone(), PlanningRules::new(caps));
    let ports = Ports::new(move |_: &Peer| actor(), |_: &Peer| Some(person(OWNER)));
    let mut g = Guarded::new(core, ports);
    let rows = super::common::page(&open(&mut g), FORM, "work")
        .await
        .unwrap();
    rows.into_iter().map(|r| r.0).collect()
}

#[tokio::test(flavor = "current_thread")]
async fn the_page_is_readable_through_guarded_and_not_empty() {
    LocalSet::new()
        .run_until(async {
            let w = world().await;
            let ids = rows_for(&w, || Actor::Person, Capabilities::new("fs-tasks")).await;
            assert!(
                ids.len() >= 3,
                "form.read must be allowed: the page is empty: {ids:?}"
            );
            for uid in &w.uids {
                assert!(ids.contains(uid), "{uid} missing in {ids:?}");
            }
        })
        .await;
}

/// The rules of planning would allow a bot; the seat step before them does not: a bot without a run has no profile.
#[tokio::test(flavor = "current_thread")]
async fn a_bot_without_a_run_reads_nothing() {
    LocalSet::new()
        .run_until(async {
            let w = world().await;
            let core = PlanningCore::with_rules(
                w.repo.clone(),
                PlanningRules::new(Capabilities::new("fs-tasks")),
            );
            let ports = Ports::new(|_: &Peer| Actor::Bot, |_: &Peer| Some(person(OWNER)));
            let mut g = Guarded::new(core, ports);
            let read = super::common::page(&open(&mut g), FORM, "work").await;
            let why = read.expect_err("a bot got a page").to_string();
            assert!(why.contains("403"), "{why}");
        })
        .await;
}
