//! `fs-modules-planning --sample`: the fixed sample data of `fs-tasks-sample`, served read only on a socket of its own.
//!
//! Pattern: Object Mother served by the real service (as `fs-person-service --sample`): a volatile store holds the sample and is
//! never the real one; every write is refused with one clear text. Deviation: the owner of the sample is a fixed person of the
//! person directory sample, and it exists only in this path (the real service has no fixed owner).

use std::ffi::OsString;
use std::io::{self, Write};
use std::sync::Arc;

use fs_objects::{OpenOptions, Store, TursoStore};
use fs_rpc::{FixedPerson, ServerIdentity, ServerOptions, run_until_signal_callers};
use fs_tasks_core::{Boards, TaskItems, TaskRepo};
use fs_tasks_sample::{sample, sample_owner};

use crate::root::Planning;
use crate::serve::{PROGRAM, start_beat};

/// The name of the sample service for its socket (`planning-sample.sock`): never the file of the real module.
pub const SAMPLE_PROGRAM: &str = "planning-sample";

/// The text of every refused write.
pub const READ_ONLY: &str = "the sample data is read only, nothing is written";

/// The socket name of the service: the real one, or the sample one.
#[must_use]
pub const fn socket_program(sample: bool) -> &'static str {
    if sample { SAMPLE_PROGRAM } else { PROGRAM }
}

/// The words without `--sample`, and whether it was there (the one word of this module that fs-rpc does not know).
pub(crate) fn take_sample(args: Vec<OsString>) -> (bool, Vec<OsString>) {
    let sample = args.iter().any(|a| a == "--sample");
    (
        sample,
        args.into_iter().filter(|a| a != "--sample").collect(),
    )
}

/// A repository over a volatile store that holds the sample (the board "Beispiel", the three tasks, the mini plan) and refuses writes.
///
/// # Errors
/// The volatile store or the sample could not be made.
pub async fn sample_repo(actor: &str) -> io::Result<TaskRepo> {
    let owner = sample_owner();
    let options = OpenOptions::default().with_owner(owner.clone());
    let store = TursoStore::open_with(":memory:", options)
        .await
        .map_err(io::Error::other)?;
    let store: Arc<dyn Store> = Arc::new(store);
    let repo = TaskRepo::new(store, actor, owner);
    let data = sample();
    let made = repo
        .board_create("Beispiel", None)
        .await
        .map_err(io::Error::other)?;
    let board = data.board;
    repo.board_edit(made.id, made.revision(), board)
        .await
        .map_err(io::Error::other)?;
    for task in data.three.into_iter().chain(data.plan) {
        repo.create(task).await.map_err(io::Error::other)?;
    }
    Ok(repo.with_read_only(READ_ONLY))
}

/// Serve the sample until a signal; the exit code as `serve_with`.
#[must_use]
pub(crate) fn serve_sample(options: ServerOptions, err: &mut dyn Write) -> i32 {
    let ServerOptions { socket, actor, .. } = options;
    let beat_socket = socket.clone();
    let identity = ServerIdentity::new("fs-modules-planning", env!("CARGO_PKG_VERSION"));
    let served = run_until_signal_callers(&socket, identity, || async move {
        let beat = start_beat(&beat_socket)?;
        let repo = sample_repo(&actor).await?;
        let planning = Planning::new(Arc::new(repo), FixedPerson(sample_owner()), |why| {
            eprintln!(
                "fs-modules-planning: connection dropped, the system did not say who it is: {why:?}"
            );
        });
        Ok(planning.keeping(beat))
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
