//! The module out of its start value (`build`, `PlanningMaker`): the owner comes ready, and what is missing makes no module.
//!
//! Pattern: Scenario test; counter-proofs: no owner makes nothing on disk, a root that names no person source gets bots only.

#![cfg(unix)]

mod common;

use std::collections::BTreeSet;

use fs_interfaces::object::Keyed;
use fs_interfaces::tasks_capnp::tasks;
use fs_modules_planning::{PROVIDER, PlanningMaker, build};
use fs_rpc::{AllBots, Maker, OsUserIsPerson, PerConnection as _, Start, Underway};
use tokio::task::LocalSet;

fn dir() -> tempfile::TempDir {
    tempfile::Builder::new().prefix("fs").tempdir().unwrap()
}

#[tokio::test(flavor = "current_thread")]
async fn without_an_owner_nothing_is_made() {
    let dir = dir();
    let data = dir.path().join("planning");
    let made = PlanningMaker.make(Start::new(&data, OsUserIsPerson)).await;
    assert_eq!(made.err().unwrap().kind(), std::io::ErrorKind::NotFound);
    assert!(!data.exists());
}

#[tokio::test(flavor = "current_thread")]
async fn a_data_folder_that_cannot_be_made_makes_no_module() {
    let dir = dir();
    let file = dir.path().join("file");
    std::fs::write(&file, b"x").unwrap();
    let start =
        Start::new(file.join("below"), OsUserIsPerson).with_owner(fs_objects::testing::owner());
    assert!(PlanningMaker.make(start).await.is_err());
}

/// A write of a contract door is handed to the work under way of the start value: once the root is finishing, it does not begin.
#[tokio::test(flavor = "current_thread")]
async fn writes_run_in_the_work_under_way_of_the_start_value() {
    let dir = dir();
    LocalSet::new()
        .run_until(async {
            let underway = Underway::new();
            let start = Start::new(
                dir.path().join("planning"),
                fs_rpc::FixedActor(fs_interfaces::module::Actor::Person),
            )
            .with_owner(fs_objects::testing::owner())
            .with_ending(fs_rpc::Stop::new(), underway.clone());
            let mut planning = build(&start).await.unwrap();
            let client = planning.bootstrap(&fs_rpc::Caller::new("1000", None));
            let tasks = tasks::Client { client };
            let boards = tasks.boards_request().send().pipeline.get_boards();
            let create = |name: &str| {
                let mut r = boards.create_request();
                r.get().set_name(name);
                r.send().promise
            };
            create("first").await.unwrap();
            // a task that never ends holds `finish` open; while it waits no new write begins
            let held = underway.clone();
            tokio::task::spawn_local(async move {
                let _ = held.run_to_end(std::future::pending::<()>()).await;
            });
            tokio::task::yield_now().await;
            let closing = underway.clone();
            tokio::task::spawn_local(async move {
                let _ = closing.finish(std::time::Duration::from_secs(60)).await;
            });
            tokio::task::yield_now().await;
            let refused = create("second").await.err().expect("no write begins");
            assert!(refused.to_string().contains("stopping"), "{refused}");
        })
        .await;
}

/// With `AllBots` nobody becomes a person by being in-process: the run-free bot gets the empty permit.
#[tokio::test(flavor = "current_thread")]
async fn a_root_without_a_person_source_gets_bots_only() {
    let dir = dir();
    LocalSet::new()
        .run_until(async {
            let start = Start::new(dir.path().join("planning"), AllBots)
                .with_owner(fs_objects::testing::owner());
            let mut planning = build(&start).await.unwrap();
            let client = planning.bootstrap(&fs_rpc::Caller::new("in-process", None));
            let tasks = tasks::Client { client };
            let boards = tasks.boards_request().send().pipeline.get_boards();
            let mut r = boards.create_request();
            r.get().set_name("x");
            assert!(r.send().promise.await.is_err());
        })
        .await;
}

/// The maker: the provider id, the module it needs, and a catalog that is the installed folder byte for byte.
#[test]
fn the_catalog_of_the_maker_is_the_installed_one() {
    assert_eq!(PlanningMaker.key(), PROVIDER);
    assert_eq!(PlanningMaker.needs(), [fs_person_service::PROVIDER]);
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../catalog");
    let installed: BTreeSet<String> = std::fs::read_dir(&folder)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    // The words are packed at packaging time into `catalog/texts/`; `tests/packed_texts.rs` holds the compiled ones.
    let own = |name: &str| {
        let end = std::path::Path::new(name).extension();
        !end.is_some_and(|e| e == "mf2m" || e == "mf2b")
    };
    let compiled: BTreeSet<String> = PlanningMaker
        .catalog()
        .iter()
        .filter(|f| own(f.name))
        .map(|f| f.name.to_owned())
        .collect();
    assert_eq!(compiled, installed);
    for file in PlanningMaker.catalog().iter().filter(|f| own(f.name)) {
        let on_disk = std::fs::read(folder.join(file.name)).unwrap();
        assert!(on_disk == file.bytes, "{} differs", file.name);
    }
}
