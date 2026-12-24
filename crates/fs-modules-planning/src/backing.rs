//! What both doors of the module stand on: the store, the rules, the keys of the contract doors, the work under way, and the one way
//! to the store handle of a connection.
//!
//! Pattern: Shared Kernel of two adapters - the wrapper owns the module core and gives it to nobody, so the doors of the own
//! contract (`door.rs`) hold this and never the core.

use std::sync::Arc;

use fs_kernel_interfaces::module::{Caller, Context, Declaration, Refusal};
use fs_module_planning_tasks_core::TaskRepo;
use fs_objects::Origin;
use fs_rpc::Underway;

use crate::declared;
use crate::root::actor_iri;
use crate::rules::PlanningRules;

pub(crate) struct Backing {
    pub(crate) repo: Arc<TaskRepo>,
    pub(crate) rules: PlanningRules,
    pub(crate) doors: Declaration,
    pub(crate) underway: Underway,
}

impl Backing {
    pub(crate) fn new(repo: Arc<TaskRepo>, rules: PlanningRules) -> Self {
        Self {
            repo,
            rules,
            doors: declared::of_the_contract_doors(),
            underway: Underway::new(),
        }
    }

    /// The store handle of ONE connection: written as its actor, from the origin it claimed, as the step if there is one. `request`
    /// = what the caller asked for (`Invocation::canonical()`, never the writes): the same step key with another request is
    /// `step-reused`, not a repetition.
    #[allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`
    pub(crate) fn handle(
        &self,
        cx: &Context,
        step: Option<&(String, String)>,
        request: &[u8],
    ) -> Result<TaskRepo, Refusal> {
        let Caller::Connection(measured) = cx.caller() else {
            return Err(Refusal::forbidden("no-connection"));
        };
        let claimed = cx.claimed();
        let origin = Origin::new(&claimed.program, &claimed.instance, &claimed.device);
        let mut repo = self
            .repo
            .as_actor(actor_iri(measured.id()))
            .with_origin(origin);
        if let Some((run, step)) = step {
            repo = repo.with_step_for(run, step, request);
        }
        Ok(repo)
    }
}
