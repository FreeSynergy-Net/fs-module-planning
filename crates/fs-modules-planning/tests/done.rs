//! `task.edit` marks a task done and takes it back (RFC 8984 `progress`), and writes who is in charge.
//!
//! Pattern: Round-trip test (write through the command, Oracle: the task as the core reads it back).
#![cfg(unix)]

mod common;

use common::{board_with, call, serve_repo};
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_module_planning_tasks_core::{Task, TaskItems, TaskRepo};
use tokio::task::LocalSet;

const PERSON: &str = "urn:uuid:01900000-0000-7000-8000-000000000001";

async fn stored(repo: &TaskRepo, uid: &str) -> Task {
    repo.get_by_uid(uid).await.unwrap().unwrap().task
}

#[tokio::test(flavor = "current_thread")]
async fn done_and_back_and_who_is_in_charge() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(async {
            let (socket, _stop, repo) = serve_repo(dir.path()).await;
            let connection = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            let source = connection.client.clone();
            let uid = board_with(&socket, &source, &["a"]).await.remove(0);
            let edit = async |path: &str, value: &str| {
                call(&source, "task.edit", &uid, &[(path, value)]).await
            };

            edit("progress", "completed").await.unwrap();
            let done = stored(&repo, &uid).await;
            assert_eq!(done.progress.as_deref(), Some("completed"));
            assert!(done.progress_updated.is_some());
            edit("progress", "needs-action").await.unwrap();
            let open = stored(&repo, &uid).await;
            assert_eq!(open.progress.as_deref(), Some("needs-action"));
            assert!(edit("progress", "finished").await.is_err());
            assert_eq!(
                stored(&repo, &uid).await.progress.as_deref(),
                Some("needs-action")
            );

            edit("assignee", PERSON).await.unwrap();
            assert_eq!(stored(&repo, &uid).await.assignees().len(), 1);
            assert!(
                edit("assignee", "Ada").await.is_err(),
                "a name is no reference"
            );
            edit("assignee", "").await.unwrap();
            assert_eq!(
                stored(&repo, &uid).await.assignees(),
                [] as [&fs_module_planning_tasks_core::Participant; 0]
            );
        })
        .await;
}
