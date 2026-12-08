//! The service with a FIXED owner, for the tests that run it as a process (feature `fake-owner`, never shipped).
//!
//! Pattern: Composition Root - the same call as `main.rs`, with the test source of the owner (`FixedOwner`, Strategy).

use fs_interfaces::owner::fake::{FixedOwner, sample};

#[path = "service/serve.rs"]
mod serve;
#[path = "service/wait_owner.rs"]
mod wait_owner;

fn main() {
    std::process::exit(serve::serve_command(
        std::env::args_os().skip(1),
        &FixedOwner(sample()),
    ));
}
