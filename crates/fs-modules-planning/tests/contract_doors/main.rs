//! Every contract door (`Tasks`: `Items`, `Boards`) asks the seat step and the rules, with four senders: the owner, another person,
//! a bot, a run under a profile.
//!
//! Pattern: Table test (one row per method of the contract: the command keys it must ask) + Test double (Fake of the port `Permits`).
#![cfg(unix)]

mod calls;
mod revert;
mod world;

use fs_kernel_interfaces::tasks_capnp::tasks;
use tokio::task::LocalSet;

use calls::{DOORS, call, refused};
use world::{World, plain, run, service, service_without, state, world};

/// A sender that must be refused at `door`, and nothing changed.
async fn must_refuse(
    tasks: &tasks::Client,
    world: &World,
    door: &str,
    who: &str,
) -> Option<String> {
    let before = state(world).await;
    let answer = call(tasks, world, door).await;
    let wrote = state(world).await != before;
    (!refused(&answer) || wrote).then(|| format!("{who} at {door}: {answer:?}, wrote: {wrote}"))
}

async fn in_local<F: std::future::Future<Output = ()>>(f: F) {
    LocalSet::new().run_until(f).await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_bot_and_a_connection_without_a_person_are_refused_at_every_door() {
    in_local(async {
        let mut bad = Vec::new();
        for (door, _) in DOORS {
            let world = world().await;
            let mut planning = service(&world, &[]);
            for who in ["bot", "nobody"] {
                bad.extend(must_refuse(&plain(&mut planning, who), &world, door, who).await);
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    })
    .await;
}

/// The module has no rights per person yet (`PlanningRules`): another person is treated at the contract doors as at the form door.
#[tokio::test(flavor = "current_thread")]
async fn the_owner_and_another_person_pass_every_door() {
    in_local(async {
        let mut bad = Vec::new();
        for (door, _) in DOORS {
            for who in ["owner", "other"] {
                let world = world().await;
                let mut planning = service(&world, &[]);
                let answer = call(&plain(&mut planning, who), &world, door).await;
                if refused(&answer) {
                    bad.push(format!("{who} at {door}: {answer:?}"));
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    })
    .await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_run_passes_a_door_only_with_every_key_of_it_in_its_profile() {
    in_local(async {
        let all: Vec<&str> = DOORS.iter().flat_map(|(_, k)| k.iter().copied()).collect();
        let mut bad = Vec::new();
        for (door, keys) in DOORS {
            let world = world().await;
            // all keys of the door: through
            let planning = service(&world, keys);
            let answer = call(&run(&planning).await, &world, door).await;
            if refused(&answer) {
                bad.push(format!("run with {keys:?} at {door}: {answer:?}"));
            }
            // everything except ONE of its keys: refused, nothing written
            for missing in keys {
                let rest: Vec<&str> = all.iter().copied().filter(|k| k != missing).collect();
                let planning = service(&world, &rest);
                let who = format!("run without {missing}");
                bad.extend(must_refuse(&run(&planning).await, &world, door, &who).await);
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    })
    .await;
}

/// The rules of the module are asked at the contract doors: a command the provider cannot do is refused there even to the owner,
/// nothing is written, and the doors that do not need it stay open. (`column.create` and `column.limit` are not commands of the
/// form door, so `PlanningRules` refuses neither; `editColumns` is held here by its `card.move`.)
#[tokio::test(flavor = "current_thread")]
async fn a_command_the_rules_refuse_closes_exactly_its_doors_even_for_the_owner() {
    in_local(async {
        let mut bad = Vec::new();
        for cannot in [
            "task.create",
            "task.edit",
            "task.delete",
            "board.create",
            "card.move",
        ] {
            for (door, keys) in DOORS {
                let world = world().await;
                let owner = plain(&mut service_without(&world, cannot), "owner");
                if keys.contains(&cannot) {
                    let who = format!("owner without {cannot}");
                    bad.extend(must_refuse(&owner, &world, door, &who).await);
                } else {
                    let answer = call(&owner, &world, door).await;
                    if refused(&answer) {
                        bad.push(format!("owner without {cannot} at {door}: {answer:?}"));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    })
    .await;
}

/// The contract doors and the form door of one run share its seat and so its budget.
#[tokio::test(flavor = "current_thread")]
async fn a_run_pays_for_every_call_of_a_contract_door() {
    in_local(async {
        let world = world().await;
        let planning = service(&world, &["form.read"]);
        let tasks = run(&planning).await;
        for _ in 0..100 {
            assert_eq!(call(&tasks, &world, "items.list").await, Ok(()));
        }
        assert!(refused(&call(&tasks, &world, "items.list").await));
    })
    .await;
}
