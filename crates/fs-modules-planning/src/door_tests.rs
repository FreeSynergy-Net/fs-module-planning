//! The door itself, without the wire.
//!
//! Pattern: Object Mother (one door of the owner over an empty store).

use std::rc::Rc;
use std::sync::Arc;

use fs_kernel_interfaces::module::Actor;
use fs_kernel_way::Caller;
use fs_module_planning_tasks_core::TaskRepo;
use fs_objects::{Store, TursoStore};
use fs_rpc::Ports;

use crate::core::PlanningCore;
use crate::door::Door;

#[tokio::test(flavor = "current_thread")]
async fn a_call_that_names_no_command_gets_no_store() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    let owner = fs_objects::testing::owner();
    let options = fs_objects::OpenOptions::default().with_owner(owner.clone());
    let store = TursoStore::open_with(dir.path().join("objects.db"), options)
        .await
        .unwrap();
    let store: Arc<dyn Store> = Arc::new(store);
    let repo = TaskRepo::new(store, "https://local.invalid/users/owner", owner.clone());
    let ports = Rc::new(Ports::new(
        |_: &Caller| Actor::Person,
        move |_: &Caller| Some(owner.clone()),
    ));
    let seat = ports
        .seat(&Caller::made_up("owner", None), None)
        .map(Rc::new);
    let door = Door {
        backing: PlanningCore::new(Arc::new(repo)).backing.clone(),
        ports,
        seat,
    };
    // the same door opens for a named command, so the refusal below is about the empty list
    assert!(door.pass(&["form.read"]).await.is_ok());
    let none = door.pass(&[]).await;
    assert!(none.is_err_and(|e| e.to_string().contains("/problems/forbidden")));
}
