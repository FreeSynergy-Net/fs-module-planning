//! What the planning module tells the shell of every module service about its start.
//!
//! Pattern: Factory Method (`DoorStart::doors`) over the one [`build_over`]: the doors are the same ones a linked program gets
//! ([`PlanningMaker`](crate::PlanningMaker)), made from the start value of the shell (its data folder, owner, clock and stop).
//! The wait for the person "me" is the shell's (`serve_late`), not the module's.

use std::io;

use fs_kernel_service_shell::{About, DoorStart, ModuleName, ModuleService};
use fs_rpc::{ServerIdentity, Start};

use crate::{PROGRAM, Planning, build_over, computer_zone, open};

/// The planning module as a service. It has no sample (see the CHANGELOG) and never starts without its owner.
#[derive(Clone, Copy, Debug, Default)]
pub struct PlanningModule;

impl ModuleService for PlanningModule {
    fn module(&self) -> ModuleName {
        ModuleName::new(PROGRAM)
    }

    fn identity(&self) -> ServerIdentity {
        ServerIdentity::new("fs-modules-planning", env!("CARGO_PKG_VERSION"))
    }

    fn about(&self) -> About {
        About(
            "Serves the contract tasks.capnp (items, boards) and the forms of planning; the actor is the connection.",
        )
    }
}

impl DoorStart for PlanningModule {
    type Doors = Planning;

    async fn doors(&self, start: &Start) -> io::Result<Self::Doors> {
        build_over(open(start).await?, start, computer_zone())
    }
}
