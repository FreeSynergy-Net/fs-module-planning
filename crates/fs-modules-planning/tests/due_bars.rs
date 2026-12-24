//! `bars-in-time@1.1.0` of the planning module: the due dates for a calendar, read only.
//!
//! Pattern: Projection (the tasks with a `due` as bars; the others are not records).
#![cfg(unix)]

mod common;

use common::{field, may_of, page, serve};
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_kernel_interfaces::tasks_capnp::tasks;
use fs_module_planning_tasks_core::Task;
use tokio::task::LocalSet;

const BARS: &str = "bars-in-time@1.1.0";

#[tokio::test(flavor = "current_thread")]
async fn only_tasks_with_a_due_are_bars_and_nothing_may_be_done() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(async {
            let (socket, _stop) = serve(dir.path()).await;
            let connection = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            let source = connection.client.clone();
            let tasks = fs_rpc::connect::<tasks::Client>(&socket).await.unwrap();
            let boards = tasks.client.boards_request().send().pipeline.get_boards();
            let mut create = boards.create_request();
            create.get().set_name("work");
            create.send().promise.await.unwrap();
            let mut zoned = Task::new("Zoned");
            zoned.due = Some("2026-12-03T09:00:00".into());
            zoned.time_zone = Some("Europe/Berlin".into());
            let mut day = Task::new("Day");
            day.due = Some("2026-12-04T00:00:00".into());
            day.show_without_time = Some(true);
            let items = tasks.client.items_request().send().pipeline.get_items();
            for task in [Task::new("Someday"), zoned, day] {
                let mut add = items.create_request();
                add.get()
                    .set_jscalendar(task.to_value().to_string().as_str());
                add.send().promise.await.unwrap();
            }
            let rows = page(&source, BARS, "").await.unwrap();
            let mut seen: Vec<_> = rows
                .iter()
                .map(|r| {
                    ["title", "start", "end", "all-day", "board", "progress"].map(|f| field(r, f))
                })
                .collect();
            seen.sort_unstable();
            let at = "2026-12-03T09:00:00+01:00";
            assert_eq!(
                seen,
                [
                    [
                        "Day",
                        "2026-12-04",
                        "2026-12-04",
                        "true",
                        "work",
                        "needs-action"
                    ],
                    ["Zoned", at, at, "false", "work", "needs-action"],
                ]
            );
            let (set, records) = may_of(&source, BARS, "").await;
            assert_eq!(set, Vec::<String>::new());
            assert!(records.iter().all(|(_, may)| may.is_empty()), "{records:?}");
            assert!(page(&source, BARS, "nowhere").await.is_err());
        })
        .await;
}
