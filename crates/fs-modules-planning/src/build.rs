//! The ONE way the planning module comes into being, for both composition roots: the service binary (`service/serve.rs`) and
//! the maker of a linked program (`maker.rs`).
//!
//! Pattern: Factory Method - everything comes from the start value [`Start`] of the composition root: the data folder, the
//! owner (ready, never asked for here), who on a connection is a person, the clock and the work under way. Nothing is read from
//! the process and nothing has a default: no owner, a data folder that is not private or a store that fails make no module.

use std::io;
use std::sync::Arc;

use fs_module_planning_tasks_core::{TaskRepo, Zone};
use fs_objects::{OpenOptions, Store, TursoStore};
use fs_rpc::{Start, prepare_data_dir};

use crate::core::PlanningCore;
use crate::root::Planning;

/// The actor of the store itself where a root names none; every connection writes as its own caller (`PlanningCore::handle`).
const STORE_ACTOR: &str = "urn:freesynergy:module:planning";

/// The module over its store `objects.db` in [`Start::data`]. Call it inside the `LocalSet` of the program.
///
/// # Errors
/// As [`open`] and [`build_over`].
pub async fn build(start: &Start) -> io::Result<Planning> {
    build_over(open(start).await?, start, None)
}

/// The repository over the store in [`Start::data`], owned by [`Start::owner`].
///
/// # Errors
/// The start value has no owner (nothing is made or opened then), the data folder is not private to this user or cannot be
/// made, or the store does not open or is another owner's.
pub async fn open(start: &Start) -> io::Result<TaskRepo> {
    let owner = start
        .owner()
        .cloned()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "the start value has no owner"))?;
    let data = prepare_data_dir(start.data())?;
    let options = OpenOptions::default().with_owner(owner.clone());
    let store = TursoStore::open_with(data.join("objects.db"), options)
        .await
        .map_err(io::Error::other)?;
    let store: Arc<dyn Store> = Arc::new(store);
    Ok(TaskRepo::new(store, STORE_ACTOR, owner))
}

/// The module over `repo` (the store, or the sample data) behind both doors: every connection acts for the owner of the start
/// value, a due time without a zone is shown in `viewer`, and every write of several steps is handed to its work under way. Call it inside the `LocalSet` of the program.
///
/// # Errors
/// The start value has no owner.
pub fn build_over(repo: TaskRepo, start: &Start, viewer: Option<Zone>) -> io::Result<Planning> {
    let ports = start.ports()?;
    let core = PlanningCore::new(Arc::new(repo))
        .viewed_in(viewer)
        .finishing(start.underway());
    Ok(Planning::with_core(core, ports, |_| {}))
}
