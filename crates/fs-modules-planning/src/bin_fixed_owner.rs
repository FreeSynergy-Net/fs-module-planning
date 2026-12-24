//! The service with a FIXED owner, for the tests that run it as a process (feature `fake-owner`, never shipped).
//!
//! Pattern: Facade - the same call as `main.rs`, with the test source of the owner (`FixedOwner`, Strategy).

use std::process::ExitCode;

use fs_kernel_interfaces::owner::fake::{FixedOwner, sample};
use fs_kernel_service_shell::{Words, serve_late};
use fs_module_planning::PlanningModule;

fn main() -> ExitCode {
    serve_late(
        PlanningModule,
        Words::from_env(),
        FixedOwner(sample()),
        std::io::stderr(),
    )
}
