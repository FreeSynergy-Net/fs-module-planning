//! The root capability `Tasks` and the factory of the capability of one connection.
//!
//! Pattern: Factory + Adapter — `Planning` builds, for every connection, ONE seat (the system says who it is: `SO_PEERCRED` on Unix,
//! the pipe client's token on Windows; never a field a client sends) and a root over it. The root hands out `Items` and `Boards`,
//! which reach the store only through `Door` (`door.rs`), and names what it can do; next to it, on the same capability and seat,
//! `FormSource` is served by `Guarded<PlanningCore>`. Both ask `PlanningRules`; this file asks nothing itself.

use std::rc::Rc;
use std::sync::Arc;

use capnp_rpc::new_client;
use fs_interfaces::tasks_capnp::tasks;
use fs_rpc::{
    Caller, CallerError, Guarded, OsUserIsPerson, PerConnection, PersonOfConnection, Ports, Run,
    with_form_source,
};
use fs_tasks_core::TaskRepo;

use crate::boards::BoardsImpl;
use crate::core::PlanningCore;
use crate::door::Door;
use crate::items::ItemsImpl;

/// The contract version this service speaks.
pub const CONTRACT_VERSION: &str = "tasks 0.1 (draft)";

/// The capability ids this service serves (`Items`: create, edit, get, getByUid, delete, list; `Boards`: all five methods; `board.rename` and `board.delete` are commands of `FormSource`, the contract has no method for them yet).
pub const CAPABILITIES: [&str; 12] = [
    "task.create",
    "task.edit",
    "task.read",
    "task.delete",
    "board.open",
    "board.create",
    "board.rename",
    "board.delete",
    "column.create",
    "column.limit",
    "card.move",
    "board.layout",
];

/// The actor written to the log and to `attributedTo` for a caller: from the system's id of the caller only.
#[must_use]
pub fn actor_of(caller: &Caller) -> String {
    actor_iri(caller.id())
}

/// The same IRI from the system id as text (`Context::caller` of the module contract has the id, not a `Caller`).
pub(crate) fn actor_iri(system_id: &str) -> String {
    format!("urn:freesynergy:os-user:{system_id}")
}

struct Root {
    door: Rc<Door>,
}

type Done = Result<(), capnp::Error>;

impl tasks::Server for Root {
    async fn capabilities(
        self: Rc<Self>,
        _: tasks::CapabilitiesParams,
        mut results: tasks::CapabilitiesResults,
    ) -> Done {
        let mut list = results.get().init_capabilities();
        list.set_contract_version(CONTRACT_VERSION);
        let mut ids = list.init_ids(u32::try_from(CAPABILITIES.len()).unwrap_or(0));
        for (i, id) in (0u32..).zip(CAPABILITIES) {
            ids.set(i, id);
        }
        Ok(())
    }

    async fn items(
        self: Rc<Self>,
        _: tasks::ItemsParams,
        mut results: tasks::ItemsResults,
    ) -> Done {
        let items = ItemsImpl {
            door: self.door.clone(),
        };
        results.get().set_items(new_client(items));
        Ok(())
    }

    async fn boards(
        self: Rc<Self>,
        _: tasks::BoardsParams,
        mut results: tasks::BoardsResults,
    ) -> Done {
        let boards = BoardsImpl {
            door: self.door.clone(),
        };
        results.get().set_boards(new_client(boards));
        Ok(())
    }
}

/// The service: one store, one capability per connection. `FormSource` is the one `Guarded<PlanningCore>` of the service, `Tasks` the roots.
pub struct Planning {
    guarded: Guarded<PlanningCore>,
    refused: Rc<dyn Fn(&CallerError)>,
    /// What lives as long as the service (the heartbeat); dropped with it.
    keep: Vec<Box<dyn std::any::Any>>,
}

impl Planning {
    /// Serve `repo`; `person` says whom a connection acts for (a connection it does not know gets nothing: 403), `refused` is told when
    /// the system did not say who is on a connection (that connection is dropped). Who is a person and who a bot: the OS user of the service.
    ///
    /// # Panics
    /// Outside a `LocalSet`: `Guarded::new` starts the pump of the change feed as a local task. Build the service inside the program's `LocalSet`.
    pub fn new(
        repo: Arc<TaskRepo>,
        person: impl PersonOfConnection + 'static,
        refused: impl Fn(&CallerError) + 'static,
    ) -> Self {
        Self::with_ports(repo, Ports::new(OsUserIsPerson, person), refused)
    }

    /// Like [`new`](Self::new) with the ports the host wired itself: who is a person, the permits of run profiles, the conditions.
    ///
    /// # Panics
    /// As [`new`](Self::new): outside a `LocalSet`.
    pub fn with_ports(
        repo: Arc<TaskRepo>,
        ports: Ports,
        refused: impl Fn(&CallerError) + 'static,
    ) -> Self {
        Self::with_core(PlanningCore::new(repo), ports, refused)
    }

    /// Like [`with_ports`](Self::with_ports) over a module the host built itself (`PlanningCore::with_rules`): both doors ask its rules.
    ///
    /// # Panics
    /// As [`new`](Self::new): outside a `LocalSet`.
    pub fn with_core(
        core: PlanningCore,
        ports: Ports,
        refused: impl Fn(&CallerError) + 'static,
    ) -> Self {
        Self {
            guarded: Guarded::new(core, ports),
            refused: Rc::new(refused),
            keep: Vec::new(),
        }
    }

    /// The ports of both doors (a host starts a run with them).
    #[must_use]
    pub fn ports(&self) -> &Rc<Ports> {
        self.guarded.ports()
    }

    /// The capability of a connection that belongs to a RUN: `Tasks` and `FormSource` on one seat of that run. Only the program
    /// that holds the run makes it; `bootstrap` of the public socket never does.
    #[must_use]
    pub fn connect_run(&self, caller: &Caller, run: &Rc<Run>) -> capnp::capability::Client {
        self.open(caller, Some(run.clone()))
    }

    fn open(&self, caller: &Caller, run: Option<Rc<Run>>) -> capnp::capability::Client {
        let seat = self.guarded.ports().seat(caller, run).map(Rc::new);
        let form = self.guarded.connect_seat(seat.clone());
        let door = Rc::new(Door {
            core: self.guarded.core().clone(),
            ports: self.guarded.ports().clone(),
            seat,
        });
        let tasks = new_client::<tasks::Client, _>(Root { door }).client;
        with_form_source(tasks, form)
    }

    /// Keep `thing` alive as long as the service serves.
    #[must_use]
    pub fn keeping(mut self, thing: impl std::any::Any) -> Self {
        self.keep.push(Box::new(thing));
        self
    }
}

impl PerConnection for Planning {
    fn bootstrap(&mut self, caller: &Caller) -> capnp::capability::Client {
        self.open(caller, None)
    }

    fn refused(&mut self, why: &CallerError) {
        (self.refused)(why);
    }
}
