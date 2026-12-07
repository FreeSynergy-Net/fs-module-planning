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
use std::time::{SystemTime, UNIX_EPOCH};

use fs_interfaces::module::{Ask, ModuleCore, Refusal, Verdict};
use fs_rpc::{Ports, Problem, Seat};
use fs_tasks_core::TaskRepo;
use fs_types::Utc;

use crate::core::PlanningCore;

const FORBIDDEN: &str = "https://freesynergy.net/problems/forbidden";

/// The seat of one connection, the ports that clear it and the module whose rules are asked.
pub(crate) struct Door {
    pub(crate) core: Rc<PlanningCore>,
    pub(crate) ports: Rc<Ports>,
    pub(crate) seat: Option<Rc<Seat>>,
}

fn now() -> Utc {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    Utc::from_millis(since.map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX)))
}

#[allow(clippy::needless_pass_by_value)] // used as `map_err(refused)`
fn refused(why: Refusal) -> capnp::Error {
    Problem::new(FORBIDDEN, "Forbidden", why.detail.clone(), why.status).into_error()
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
            let at = now();
            self.ports
                .clears(seat, command, at)
                .await
                .map_err(refused)?;
            let verdict = self.core.rules().may(&Ask::new(&who, command, None, at));
            if !verdict.is_allowed() {
                let reason = match &verdict {
                    Verdict::Deny { reason } => reason,
                    _ => "denied",
                };
                return Err(refused(Refusal::forbidden(reason)));
            }
        }
        self.core
            .handle(&who, None, &[])
            .map(Arc::new)
            .map_err(refused)
    }
}
