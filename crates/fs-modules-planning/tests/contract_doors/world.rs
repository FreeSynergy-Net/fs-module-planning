//! The store, the service with its four senders and the connections of the tests.
//!
//! Pattern: Object Mother + Test double (Fake of the port `Permits`).

use std::collections::HashMap;
use std::sync::Arc;

use fs_kernel_interfaces::Capabilities;
use fs_kernel_interfaces::module::{Actor, Refusal};
use fs_kernel_interfaces::object::{Budget, Frame, Permit, Permits, ProfileRef, Reply, STEPS};
use fs_kernel_interfaces::owner::fake::person;
use fs_kernel_interfaces::tasks_capnp::tasks;
use fs_kernel_types::contract_name::CommandKey;
use fs_kernel_types::{CheckedName as _, Utc};
use fs_kernel_way::Caller;
use fs_module_planning::{Planning, PlanningCore, PlanningRules};
use fs_module_planning_tasks_core::{Boards as _, Task, TaskItems as _, TaskRepo};
use fs_objects::{Store, TursoStore};
use fs_rpc::{PerConnection as _, Ports};

use crate::calls::DOORS;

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

pub struct World {
    pub repo: Arc<TaskRepo>,
    pub task: uuid::Uuid,
    pub uid: String,
    pub board: uuid::Uuid,
    _dir: tempfile::TempDir,
}

pub async fn world() -> World {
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
pub fn service(world: &World, permits: &[&str]) -> Planning {
    Planning::with_ports(world.repo.clone(), ports(world, permits), |_| {})
}

/// The same senders over a module whose provider can do everything it says, except `cannot`.
pub fn service_without(world: &World, cannot: &str) -> Planning {
    let mut caps = Capabilities::new("fs-tasks");
    for key in DOORS.iter().flat_map(|(_, k)| k.iter()) {
        if *key != cannot {
            caps.supported(*key);
        }
    }
    let rules = PlanningRules::new(caps).with_owner(world.repo.owner().clone());
    let core = PlanningCore::with_rules(world.repo.clone(), rules);
    Planning::with_core(core, ports(world, &[]), |_| {})
}

fn ports(world: &World, permits: &[&str]) -> Ports {
    let owner = world.repo.owner().clone();
    let allowed = Permit::of(
        permits
            .iter()
            .map(|p| CommandKey::parse(p).expect("a command key")),
        Vec::new(),
        Budget::of([(STEPS, 100)]),
    )
    .unwrap();
    Ports::new(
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
    .with_permits(FakePermits(HashMap::from([("p".to_owned(), allowed)])))
}

fn tasks_of(client: capnp::capability::Client) -> tasks::Client {
    capnp::capability::FromClientHook::new(client.hook)
}

pub fn plain(planning: &mut Planning, id: &str) -> tasks::Client {
    tasks_of(planning.bootstrap(&Caller::made_up(id, None)))
}

/// A run under the profile `p`, started by the owner, and its connection.
pub async fn run(planning: &Planning) -> tasks::Client {
    let ports = planning.ports().clone();
    let caller = Caller::made_up("owner", None);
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

/// What the store holds: tasks, boards, and where the cards stand.
pub async fn state(world: &World) -> String {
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
