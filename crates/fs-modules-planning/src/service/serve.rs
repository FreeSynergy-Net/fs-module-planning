//! `fs-modules-planning serve`: the options, the data folder, the owner, the start value, the serving.
//!
//! Pattern: Composition Root (way `process`) over fs-rpc `run_until_signal_serving` - waits for the owner, registers the signals,
//! binds the socket, starts the heartbeat (a second server on the same socket does not start: it is served by somebody else),
//! makes the start value ("the OS user is the person", `OsUserIsPerson`, chosen HERE and nowhere in the library), builds the module
//! and serves until a signal or `Control.stop`. The data lives in `$XDG_DATA_HOME/freesynergy/modules/planning/` (0700). Returns
//! the exit code.

use std::ffi::OsString;
use std::io::{self, Write};
use std::time::Duration;

use fs_interfaces::owner::LocalOwner;
use fs_modules_planning::{
    PROGRAM, Planning, build_over, computer_zone, open, sample_repo, socket_program,
};
use fs_rpc::{
    OsUserIsPerson, ServerIdentity, ServerOptions, Serving, Start, default_data_dir,
    run_until_signal_serving,
};
use fs_tasks_sample::sample_owner;

use crate::wait_owner::{OWNER_RETRY_EVERY, OWNER_RETRY_FOR, no_me_message, wait_for_owner};

const USAGE: &str = "fs-modules-planning [serve] [--socket PATH] [--data DIR] [--instance DOMAIN] [--sample]\nDefaults: $XDG_RUNTIME_DIR/freesynergy/planning.sock, $XDG_DATA_HOME/freesynergy/modules/planning\nServes the contract tasks.capnp (items, boards); the actor of a request is the user of the connection.\n--sample serves the fixed sample data (read only, nothing is written to the real store; its own socket planning-sample.sock). Without --sample the service waits up to 30 s for the person \"me\" of the module person.";

/// The words of `serve` with the data folder of this module where none was given; a leading `serve` is dropped.
fn words(args: impl IntoIterator<Item = OsString>) -> Vec<OsString> {
    let mut args: Vec<OsString> = args.into_iter().collect();
    if args.first().is_some_and(|a| a == "serve") {
        args.remove(0);
    }
    if !args.iter().any(|a| a == "--data")
        && let Some(dir) = default_data_dir(&format!("modules/{PROGRAM}"))
    {
        args.push("--data".into());
        args.push(dir.into_os_string());
    }
    args
}

/// The words without `--sample`, and whether it was there (the one word of this module that fs-rpc does not know).
pub(crate) fn take_sample(args: Vec<OsString>) -> (bool, Vec<OsString>) {
    let sample = args.iter().any(|a| a == "--sample");
    let rest = args.into_iter().filter(|a| a != "--sample").collect();
    (sample, rest)
}

/// The serving of this program. The heartbeat (ADR 0104, a duty of every module service) is fs-rpc's: started right after the bind,
/// before the module is built (the slow part, the store), ticked every second by the loop that serves, on every system.
pub(crate) fn serving() -> Serving {
    let identity = ServerIdentity::new("fs-modules-planning", env!("CARGO_PKG_VERSION"));
    Serving::new(identity).with_heartbeat()
}

/// Run the server with `args` for the person `owner` names (read once, before anything is bound or opened); the exit code: 0 after a
/// signal or `--help`, 2 for a mistake in the words, 1 when there is no owner or serving failed. The owner is the owner of the store:
/// every object written belongs to it, and a store of another owner is not opened.
pub(crate) fn serve_command(
    args: impl IntoIterator<Item = OsString>,
    owner: &dyn LocalOwner,
) -> i32 {
    let times = (OWNER_RETRY_EVERY, OWNER_RETRY_FOR);
    serve_waiting(args, owner, &mut io::stderr(), times, serving())
}

/// [`serve_command`] with the words for the person written to `err`, the time to wait for the person "me" as `(every, within)` and
/// the serving (a test reads the words, makes the time short and holds the stop).
pub(crate) fn serve_waiting(
    args: impl IntoIterator<Item = OsString>,
    owner: &dyn LocalOwner,
    err: &mut dyn Write,
    (every, within): (Duration, Duration),
    serving: Serving,
) -> i32 {
    let (sample, args) = take_sample(words(args));
    let options = match ServerOptions::parse(socket_program(sample), args) {
        Ok(Some(options)) => options,
        Ok(None) => {
            println!("{USAGE}");
            return 0;
        }
        Err(problem) => {
            let _ = writeln!(err, "fs-modules-planning: {problem}");
            return 2;
        }
    };
    // The owner of the sample is a fixed person of the person directory sample, and it exists only in this path. Without a "me" the
    // real service does not start: there is no anonymous owner and no placeholder. The module person creates "me" at its first
    // start, so the service asks again for a while before it says so.
    let owner = if sample {
        sample_owner()
    } else {
        match wait_for_owner(owner, every, within) {
            Ok(owner) => owner,
            Err(why) => {
                let _ = writeln!(err, "fs-modules-planning: {}", no_me_message(&why));
                return 1;
            }
        }
    };
    let ServerOptions {
        socket,
        data,
        actor,
        instance,
        ..
    } = options;
    let start = Start::new(data, OsUserIsPerson)
        .with_owner(owner)
        .with_serving(&serving);
    let served = run_until_signal_serving(&socket, serving, || async move {
        let repo = if sample {
            sample_repo(&actor).await?
        } else {
            let mut repo = open(&start).await?.as_actor(actor);
            if let Some(instance) = instance {
                repo = repo.with_instance(instance);
            }
            repo
        };
        build_over(repo, &start, computer_zone()).map(reporting)
    });
    match served {
        Ok(()) => 0,
        Err(e) if e.kind() == io::ErrorKind::Interrupted => {
            let _ = writeln!(err, "fs-modules-planning: {e}");
            0
        }
        Err(e) => {
            let _ = writeln!(err, "fs-modules-planning: {e}");
            1
        }
    }
}

fn reporting(planning: Planning) -> Planning {
    planning.reporting(|why| {
        eprintln!(
            "fs-modules-planning: connection dropped, the system did not say who it is: {why:?}"
        );
    })
}
