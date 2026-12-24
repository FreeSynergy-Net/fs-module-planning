//! `due` reads as it writes: the value of a served record, sent unchanged to `task.edit`, is accepted and leaves the task as it
//! was. `due` is the JSCalendar `LocalDateTime` (RFC 8984), the zone stands beside it in `timeZone`.
//!
//! Pattern: Round-trip test (read through the form, write through the command, Oracle: the task as the core reads it back).
#![cfg(unix)]

mod common;

use common::{board_with, call, field, page, serve_repo};
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_module_planning::{FORM_CARDS, FORM_ROWS};
use fs_module_planning_tasks_core::{Revision, Task, TaskItems, TaskRepo};
use tokio::task::LocalSet;

const DUE: &str = "2026-11-26T12:00:00";

async fn stored(repo: &TaskRepo, uid: &str) -> Task {
    repo.get_by_uid(uid).await.unwrap().unwrap().task
}

async fn round_trip(zone: Option<&str>) {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(async {
            let (socket, _stop, repo) = serve_repo(dir.path()).await;
            let connection = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            let source = connection.client.clone();
            let uid = board_with(&socket, &source, &["a"]).await.remove(0);
            let mut entry = repo.get_by_uid(&uid).await.unwrap().unwrap();
            let read = Revision::of(&entry);
            entry.task.due = Some(DUE.into());
            entry.task.time_zone = zone.map(str::to_owned);
            repo.edit_checked(entry.id, read, entry.task).await.unwrap();

            for form in [FORM_CARDS, FORM_ROWS] {
                let before = stored(&repo, &uid).await;
                let rows = page(&source, form, "work").await.unwrap();
                let served = field(&rows[0], "due").to_owned();
                assert_eq!(field(&rows[0], "timeZone"), zone.unwrap_or(""), "{form}");
                call(&source, "task.edit", &uid, &[("due", &served)])
                    .await
                    .unwrap_or_else(|e| panic!("{form}: `{served}` is refused: {e:?}"));
                let after = stored(&repo, &uid).await;
                assert_eq!(
                    (after.due, after.time_zone),
                    (before.due, before.time_zone),
                    "{form}"
                );
                assert_eq!(served, DUE, "{form}");
            }
        })
        .await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_floating_due_goes_back_unchanged() {
    round_trip(None).await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_zoned_due_goes_back_unchanged() {
    round_trip(Some("Europe/Berlin")).await;
}
