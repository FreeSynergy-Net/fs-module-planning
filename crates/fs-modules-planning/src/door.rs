//! The one way from a contract door (`Items`, `Boards`) to the store.
//!
//! Pattern: Protection Proxy - `ItemsImpl` and `BoardsImpl` hold no store; they get one per call from [`Door::pass`], after the
//! profile step of the seat ([`Ports::clears`], the same as at the form door) and the rules of the module said yes to EVERY command
//! key of the call. A method that does not pass has nothing to read or write with. Deviation: the proxy hands out the handle
//! instead of forwarding each method.
//!
//! The seat is made once per connection (`root.rs`) and shared with the form door, so a run has one budget over both. Who writes is
//! what the seat's context says, as at the form door. A connection without a seat (no known person) gets nothing.

use std::rc::Rc;
use std::sync::Arc;

use fs_kernel_decision::{Decide as _, Ruling};
use fs_kernel_interfaces::module::{Ask, Refusal};
use fs_kernel_types::CheckedName as _;
use fs_kernel_types::contract_name::CommandKey;
use fs_module_planning_tasks_core::TaskRepo;
use fs_rpc::{Ports, Problem, READ_COMMAND, Seat};

use crate::backing::Backing;

const FORBIDDEN: &str = "https://freesynergy.net/problems/forbidden";

/// The seat of one connection, the ports that clear it and what the module stands on (its rules are asked).
pub(crate) struct Door {
    pub(crate) backing: Rc<Backing>,
    pub(crate) ports: Rc<Ports>,
    pub(crate) seat: Option<Rc<Seat>>,
}

#[allow(clippy::needless_pass_by_value)] // used as `map_err(refused)`
fn refused(why: Refusal) -> capnp::Error {
    Problem::new(
        FORBIDDEN,
        "Forbidden",
        why.detail().to_owned(),
        why.status().code(),
    )
    .into_error()
}

impl Door {
    /// The store handle of this connection for a call that needs ALL of `commands` (each is one step of a run). A call that names
    /// no command is refused: nothing would have been asked.
    pub(crate) async fn pass(&self, commands: &[&str]) -> Result<Arc<TaskRepo>, capnp::Error> {
        if commands.is_empty() {
            return Err(refused(Refusal::forbidden("no-command")));
        }
        let seat = self
            .seat
            .as_deref()
            .ok_or_else(|| refused(Refusal::forbidden("no-person")))?;
        let who = seat.context();
        for command in commands {
            let at = self.ports.clock.now();
            // reading is a word of the wrapper; every other key is one the module declares
            let cleared = if *command == READ_COMMAND {
                self.ports.clears(seat, command, at).await
            } else {
                self.ports
                    .clears_declared(seat, &self.backing.doors, command, at)
                    .await
            };
            cleared.map_err(refused)?;
            match self
                .backing
                .rules
                .decide(&Ask::new(&who, command, None, at))
            {
                Ruling::Yes(_) => {}
                Ruling::No(denied) => return Err(refused(Refusal::of(&denied))),
                Ruling::NotYet(pending) => return Err(refused(Refusal::not_yet(&pending))),
                Ruling::Nothing => return Err(refused(Refusal::forbidden("denied"))),
            }
        }
        let repo = self.backing.handle(&who, None, &[]).map_err(refused)?;
        // a call of several keys has no ONE command to name: what it writes cannot be taken back at the form door
        Ok(Arc::new(match commands {
            [one] if *one != READ_COMMAND => repo.for_command(
                &CommandKey::parse(one).map_err(|_| refused(Refusal::forbidden("no-command")))?,
            ),
            _ => repo,
        }))
    }
}
