//! Every contract door (`Tasks`: `Items`, `Boards`) asks the seat step and the rules, with four senders: the owner, another person,
//! a bot, a run under a profile.
//!
//! Pattern: Table test (one row per method of the contract: the command keys it must ask) + Test double (Fake of the port `Permits`).
#![cfg(unix)]

use std::collections::HashMap;
use std::sync::Arc;

use fs_interfaces::module::{Actor, Refusal};
use fs_interfaces::object::{Budget, Frame, Permit, Permits, ProfileRef, Reply, STEPS};
use fs_interfaces::owner::fake::person;
use fs_interfaces::tasks_capnp::{boards, items, tasks};
use fs_modules_planning::Planning;
use fs_objects::{Store, TursoStore};
use fs_rpc::{Caller, PerConnection as _, Ports};
use fs_tasks_core::{Boards as _, Task, TaskItems as _, TaskRepo};
use fs_types::Utc;
use tokio::task::LocalSet;

/// The permits of the named profiles; a name that is not in the map is unknown.
struct FakePermits(HashMap<String, Permit>);

impl Permits for FakePermits {
    fn permit<'a>(&'a self, profile: &'a ProfileRef) -> Reply<'a, Permit> {
        let found = self.0.get(profile.name()).cloned();
        Box::pin(std::future::ready(
            found.ok_or_else(|| Refusal::forbidden("unknown-profile")),
        ))
    }
}

/// The methods of the contract the service serves, with the command keys each one needs.
const DOORS: [(&str, &[&str]); 11] = [
    ("items.create", &["task.create"]),
    ("items.edit", &["task.edit"]),
    ("items.get", &["form.read"]),
    ("items.getByUid", &["form.read"]),
    ("items.delete", &["task.delete"]),
    ("items.list", &["form.read"]),
    ("boards.create", &["board.create"]),
    ("boards.list", &["form.read"]),
    ("boards.layout", &["form.read"]),
    (
        "boards.editColumns",
        &["column.create", "column.limit", "card.move"],
    ),
    ("boards.moveCard", &["card.move"]),
];

struct World {
    repo: Arc<TaskRepo>,
    task: uuid::Uuid,
    uid: String,
    board: uuid::Uuid,
    _dir: tempfile::TempDir,
}

async fn world() -> World {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    let owner = fs_objects::testing::owner();
    let options = fs_objects::OpenOptions::default().with_owner(owner.clone());
    let store = TursoStore::open_with(dir.path().join("objects.db"), options)
        .await
        .unwrap();
    let store: Arc<dyn Store> = Arc::new(store);
    let repo = Arc::new(TaskRepo::new(
        store,
        "https://local.invalid/users/owner",
        owner,
    ));
    let entry = repo.create(Task::new("seed")).await.unwrap();
    let board = repo.board_create("work", None).await.unwrap();
    World {
        task: entry.id.to_string().parse().unwrap(),
        uid: entry.task.uid.clone(),
        board: board.id.to_string().parse().unwrap(),
        repo,
        _dir: dir,
    }
}

/// `owner` and `other` are persons, `bot` is a bot, `nobody` has no person.
fn service(world: &World, permits: &[&str]) -> Planning {
    let owner = world.repo.owner().clone();
    let allowed = Permit::of(
        permits.iter().copied(),
        Vec::new(),
        Budget::of([(STEPS, 100)]),
    )
    .unwrap();
    let ports = Ports::new(
        |c: &Caller| {
            if c.id() == "bot" {
                Actor::Bot
            } else {
                Actor::Person
            }
        },
        move |c: &Caller| match c.id() {
            "owner" | "bot" => Some(owner.clone()),
            "other" => Some(person("https://local.invalid/users/other")),
            _ => None,
        },
    )
    .with_permits(FakePermits(HashMap::from([("p".to_owned(), allowed)])));
    Planning::with_ports(world.repo.clone(), ports, |_| {})
}

fn tasks_of(client: capnp::capability::Client) -> tasks::Client {
    capnp::capability::FromClientHook::new(client.hook)
}

fn plain(planning: &mut Planning, id: &str) -> tasks::Client {
    tasks_of(planning.bootstrap(&Caller::new(id, None)))
}

/// A run under the profile `p`, started by the owner, and its connection.
async fn run(planning: &Planning) -> tasks::Client {
    let ports = planning.ports().clone();
    let caller = Caller::new("owner", None);
    let by = ports.seat(&caller, None).unwrap();
    let run = ports
        .start_run(
            &by,
            ProfileRef::named("p").unwrap(),
            Frame::new("test", "p"),
            Utc::from_millis(0),
        )
        .await
        .unwrap();
    tasks_of(planning.connect_run(&caller, &run))
}

fn set_id(mut out: fs_interfaces::common_capnp::uuid::Builder<'_>, id: uuid::Uuid) {
    let (hi, lo) = id.as_u64_pair();
    out.set_hi(hi);
    out.set_lo(lo);
}

/// One call of `door`; the answer is the error text, if any.
async fn call(tasks: &tasks::Client, world: &World, door: &str) -> Result<(), String> {
    let items: items::Client = tasks.items_request().send().pipeline.get_items();
    let boards: boards::Client = tasks.boards_request().send().pipeline.get_boards();
    let task = Task::new("new").to_value().to_string();
    let done = match door {
        "items.create" => {
            let mut r = items.create_request();
            r.get().set_jscalendar(task.as_str());
            r.send().promise.await.map(drop)
        }
        "items.edit" => {
            let mut r = items.edit_request();
            set_id(r.get().init_id(), world.task);
            r.get().set_jscalendar(task.as_str());
            r.send().promise.await.map(drop)
        }
        "items.get" => {
            let mut r = items.get_request();
            set_id(r.get().init_id(), world.task);
            r.send().promise.await.map(drop)
        }
        "items.getByUid" => {
            let mut r = items.get_by_uid_request();
            r.get().set_uid(world.uid.as_str());
            r.send().promise.await.map(drop)
        }
        "items.delete" => {
            let mut r = items.delete_request();
            set_id(r.get().init_id(), world.task);
            r.send().promise.await.map(drop)
        }
        "items.list" => items.list_request().send().promise.await.map(drop),
        "boards.create" => {
            let mut r = boards.create_request();
            r.get().set_name("second");
            r.send().promise.await.map(drop)
        }
        "boards.list" => boards.list_request().send().promise.await.map(drop),
        "boards.layout" => {
            let mut r = boards.layout_request();
            set_id(r.get().init_id(), world.board);
            r.send().promise.await.map(drop)
        }
        "boards.editColumns" => {
            let mut r = boards.edit_columns_request();
            set_id(r.get().init_id(), world.board);
            // a stale revision: past the door it is a conflict of the store, never `forbidden`
            r.get().set_revision(0);
            let mut c = r.get().init_columns(1).get(0);
            c.set_id("only");
            c.set_name("only");
            r.send().promise.await.map(drop)
        }
        "boards.moveCard" => {
            let mut r = boards.move_card_request();
            set_id(r.get().init_id(), world.board);
            r.get().set_uid(world.uid.as_str());
            r.get().set_column("todo");
            r.get().set_index(-1);
            r.send().promise.await.map(drop)
        }
        other => panic!("no door {other}"),
    };
    done.map_err(|e| e.to_string())
}

/// Whether the door refused (the problem `forbidden`); any other error is past the door.
fn refused(answer: &Result<(), String>) -> bool {
    answer
        .as_ref()
        .is_err_and(|e| e.contains("/problems/forbidden"))
}

/// What the store holds: tasks, boards, and where the cards stand.
async fn state(world: &World) -> String {
    let tasks: Vec<_> = world
        .repo
        .list()
        .await
        .unwrap()
        .iter()
        .map(|e| e.task.to_value().to_string())
        .collect();
    let boards: Vec<_> = world
        .repo
        .boards()
        .await
        .unwrap()
        .iter()
        .map(|b| format!("{:?}", b.board))
        .collect();
    format!("{tasks:?} {boards:?}")
}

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
