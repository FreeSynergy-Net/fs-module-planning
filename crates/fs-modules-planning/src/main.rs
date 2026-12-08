//! The program `fs-modules-planning`: the composition root of the planning module as a process of its own. Everything that is taken
//! from the process (the words, the environment, the place of the program, the exit) and the question to the module `person` are
//! here and in `service/`; the library takes a start value.
//!
//! Pattern: Composition Root - one call, with the source of the local owner (`LocalOwner`, Strategy): the person "me" of the module
//! `person`, asked from its service. Without that person the service does not start and says why on stderr; no owner is made up.

#[path = "service/person_owner.rs"]
mod person_owner;
#[path = "service/serve.rs"]
mod serve;
#[cfg(test)]
#[path = "service/serve_tests.rs"]
mod serve_tests;
#[path = "service/wait_owner.rs"]
mod wait_owner;

fn main() {
    let running = std::env::current_exe().unwrap_or_default();
    let owner = person_owner::person_owner(&running);
    std::process::exit(serve::serve_command(std::env::args_os().skip(1), &*owner));
}
