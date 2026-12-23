//! The stored lane record of a board column over the service: `color` (hex, parsed once, stored canonical), `before` / `after` (computed
//! from the order keys), `limit`, and the computed `count` (subtasks included, a cycle reported) and `over-limit`; the commands
//! `lane.set-color` and `lane.clear-color`; a lane that holds cards is not taken away.
//!
//! Pattern: Contract test (the fields of `rows@1.1.0` type `Lane` by their names; the rows of the cut CUT-lane-object-color-2026-12-23).
#![cfg(unix)]

mod common;

use common::{call, field, page, serve_repo};
use fs_interfaces::formsource_capnp::form_source;
use fs_module_planning_tasks_core::model::Relation;
use fs_module_planning_tasks_core::{Boards, Task, TaskItems};
use tokio::task::LocalSet;

const ROWS: &str = "rows@1.1.0";
const SCOPE: &str = "lanes:column:work";

type Rows = Vec<(String, String, Vec<(String, String)>)>;

async fn lanes(source: &form_source::Client) -> Rows {
    page(source, ROWS, SCOPE).await.unwrap()
}

fn lane<'a>(rows: &'a Rows, id: &str) -> &'a (String, String, Vec<(String, String)>) {
    rows.iter().find(|r| r.0 == id).unwrap()
}

/// The client of the form source and the repo; `Keep` holds the connection and the stop handle of the service for as long as the test runs.
struct Keep(#[allow(dead_code)] Box<dyn std::any::Any>);

async fn world(
    dir: &std::path::Path,
) -> (
    Keep,
    form_source::Client,
    std::sync::Arc<fs_module_planning_tasks_core::TaskRepo>,
) {
    let (socket, stop, repo) = serve_repo(dir).await;
    let source = fs_rpc::connect::<form_source::Client>(&socket)
        .await
        .unwrap();
    repo.board_create("work", None).await.unwrap();
    let client = source.client.clone();
    (Keep(Box::new((source, stop))), client, repo)
}

#[tokio::test(flavor = "current_thread")]
async fn a_lane_without_colour_has_none_and_the_neighbours_are_computed() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(Box::pin(async {
            let (_keep, source, _repo) = world(dir.path()).await;
            let rows = lanes(&source).await;
            assert!(
                rows.iter().all(|r| r.2.iter().all(|(p, _)| p != "color")),
                "no colour is no field"
            );
            let todo = lane(&rows, "todo");
            assert_eq!((field(todo, "after"), field(todo, "before")), ("", "doing"));
            let doing = lane(&rows, "doing");
            assert_eq!(
                (field(doing, "after"), field(doing, "before")),
                ("todo", "done")
            );
            let closed = lane(&rows, "closed");
            assert_eq!(
                (field(closed, "after"), field(closed, "before")),
                ("done", "")
            );
        }))
        .await;
}

#[tokio::test(flavor = "current_thread")]
async fn colour_is_parsed_once_stored_canonical_and_cleared() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(Box::pin(async {
            let (_keep, source, _repo) = world(dir.path()).await;
            for spelling in ["#F00", "#ff0000", " #FF0000 "] {
                let args = [("board", "work"), ("color", spelling)];
                call(&source, "lane.set-color", "doing", &args)
                    .await
                    .unwrap();
                assert_eq!(
                    field(lane(&lanes(&source).await, "doing"), "color"),
                    "#ff0000",
                    "{spelling}"
                );
            }
            assert_eq!(
                field(lane(&lanes(&source).await, "todo"), "color"),
                "",
                "only that lane"
            );
            call(&source, "lane.clear-color", "doing", &[("board", "work")])
                .await
                .unwrap();
            assert_eq!(field(lane(&lanes(&source).await, "doing"), "color"), "");
        }))
        .await;
}

#[tokio::test(flavor = "current_thread")]
async fn an_invalid_colour_is_refused_and_nothing_is_written() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(Box::pin(async {
            let (_keep, source, _repo) = world(dir.path()).await;
            for bad in ["red", "#ggg", "ff0000", "#ff000", "rgb(1,2,3)", ""] {
                let args = [("board", "work"), ("color", bad)];
                let (kind, why) = call(&source, "lane.set-color", "doing", &args)
                    .await
                    .unwrap_err();
                assert_eq!(kind, "form-source-bad-arguments", "{bad}: {why}");
            }
            let args = [("board", "work"), ("color", "#fff")];
            let (kind, _) = call(&source, "lane.set-color", "nowhere", &args)
                .await
                .unwrap_err();
            assert_eq!(kind, "form-source-unknown-record");
            assert!(
                lanes(&source)
                    .await
                    .iter()
                    .all(|r| field(r, "color").is_empty())
            );
        }))
        .await;
}

fn with_children(uid: &str, children: &[&str]) -> Task {
    let mut t = Task::new(uid);
    t.uid = uid.into();
    t.progress = Some("needs-action".into());
    for c in children {
        t.relate(c, Relation::Child);
    }
    t
}

#[tokio::test(flavor = "current_thread")]
async fn count_includes_subtasks_and_equals_a_direct_count_and_over_limit_follows_limit() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(Box::pin(async {
            let (_keep, source, repo) = world(dir.path()).await;
            // top -> mid -> leaf1, leaf2 ; the subtasks stand on the board too (in the same lane) and in another lane
            repo.create(with_children("top", &["mid"])).await.unwrap();
            repo.create(with_children("mid", &["leaf1", "leaf2"]))
                .await
                .unwrap();
            repo.create(with_children("leaf1", &[])).await.unwrap();
            let mut done = with_children("leaf2", &[]);
            done.progress = Some("completed".into());
            repo.create(done).await.unwrap();
            repo.create(with_children("alone", &[])).await.unwrap();
            let rows = lanes(&source).await;
            // todo holds top, mid, leaf1, alone (4 cards); leaf2 is a subtask of mid and a card of done: counted once per lane it is in
            assert_eq!(
                field(lane(&rows, "todo"), "count"),
                "5",
                "4 cards + the subtask leaf2"
            );
            assert_eq!(field(lane(&rows, "done"), "count"), "1");
            assert_eq!(field(lane(&rows, "doing"), "count"), "0");
            // `over-limit` follows `limit`: no limit never over
            assert_eq!(field(lane(&rows, "todo"), "over-limit"), "false");
            let limit_todo = |limit: u32| {
                let repo = repo.clone();
                async move {
                    let mut entry = repo.boards().await.unwrap().remove(0);
                    let read = entry.revision();
                    let at = entry
                        .board
                        .columns
                        .iter()
                        .position(|c| c.id == "todo")
                        .unwrap();
                    entry.board.columns[at].wip_limit = Some(limit);
                    repo.board_edit(entry.id, read, entry.board).await.unwrap();
                }
            };
            limit_todo(5).await;
            let rows = lanes(&source).await;
            assert_eq!(field(lane(&rows, "todo"), "limit"), "5");
            assert_eq!(
                field(lane(&rows, "todo"), "over-limit"),
                "false",
                "5 is not over 5"
            );
            limit_todo(4).await;
            let rows = lanes(&source).await;
            assert_eq!(
                field(lane(&rows, "todo"), "over-limit"),
                "true",
                "5 is over 4"
            );
            assert_eq!(field(lane(&rows, "todo"), "note"), "");
        }))
        .await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_cycle_of_subtasks_is_reported_and_never_loops_or_counts_zero() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(Box::pin(async {
            let (_keep, source, repo) = world(dir.path()).await;
            repo.create(with_children("a", &["b"])).await.unwrap();
            repo.create(with_children("b", &["a"])).await.unwrap();
            let rows = lanes(&source).await;
            let todo = lane(&rows, "todo");
            assert_eq!(field(todo, "count"), "2");
            assert!(
                field(todo, "note").starts_with("cycle at "),
                "{}",
                field(todo, "note")
            );
        }))
        .await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_lane_that_holds_cards_is_not_taken_away_and_an_empty_one_is() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(Box::pin(async {
            let (_keep, source, repo) = world(dir.path()).await;
            repo.create(with_children("x", &[])).await.unwrap();
            let entry = repo.boards().await.unwrap().remove(0);
            let mut board = entry.board.clone();
            board.columns.retain(|c| c.id != "todo");
            let err = repo
                .board_edit(entry.id, entry.revision(), board)
                .await
                .unwrap_err();
            let why = err.to_string();
            assert!(why.contains("not empty") && why.contains("1 card"), "{why}");
            assert!(!why.contains('x'), "only the count, never a name: {why}");
            let mut board = entry.board.clone();
            board.columns.retain(|c| c.id != "doing");
            repo.board_edit(entry.id, entry.revision(), board)
                .await
                .unwrap();
            let rows = lanes(&source).await;
            let ids: Vec<&str> = rows.iter().map(|r| r.0.as_str()).collect();
            assert_eq!(ids, ["todo", "done", "closed"]);
            assert_eq!(
                field(lane(&rows, "todo"), "before"),
                "done",
                "the links follow the remove"
            );
        }))
        .await;
}

#[tokio::test(flavor = "current_thread")]
async fn the_field_names_and_types_of_the_lane_are_those_of_the_form() {
    let forms: serde_json::Value =
        serde_json::from_str(include_str!("../../../catalog/forms.json")).unwrap();
    let lane = forms
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["type"] == "Lane")
        .unwrap();
    let want = [
        ("color", "color"),
        ("after", "reference"),
        ("before", "reference"),
        ("limit", "number"),
        ("count", "number"),
        ("over-limit", "bool"),
    ];
    for (name, kind) in want {
        assert_eq!(lane["fields"][name], kind, "{name}");
    }
}

#[tokio::test(flavor = "current_thread")]
async fn a_write_through_the_contract_door_keeps_the_colour_and_the_order_keys() {
    use fs_interfaces::tasks_capnp::tasks;
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(Box::pin(async {
            let (socket, _stop, repo) = serve_repo(dir.path()).await;
            let source = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            repo.board_create("work", None).await.unwrap();
            let args = [("board", "work"), ("color", "#0a0b0c")];
            call(&source.client, "lane.set-color", "done", &args)
                .await
                .unwrap();
            let entry = repo.boards().await.unwrap().remove(0);
            let ranks: Vec<String> = entry.board.columns.iter().map(|c| c.rank.clone()).collect();
            // the contract knows neither colour nor key: a client that renames a lane must not wipe them
            let client = fs_rpc::connect::<tasks::Client>(&socket).await.unwrap();
            let boards = client.client.boards_request().send().pipeline.get_boards();
            let mut request = boards.edit_columns_request();
            let uuid: uuid::Uuid = entry.id.to_string().parse().unwrap();
            let (hi, lo) = uuid.as_u64_pair();
            let mut id = request.get().init_id();
            id.set_hi(hi);
            id.set_lo(lo);
            request.get().set_revision(entry.revision().get());
            let mut columns = request.get().init_columns(4);
            for (at, id) in (0u32..).zip(["todo", "doing", "done", "closed"]) {
                let mut column = columns.reborrow().get(at);
                column.set_id(id);
                column.set_name(if id == "todo" { "renamed" } else { id });
            }
            request.send().promise.await.unwrap();
            let after = repo.boards().await.unwrap().remove(0);
            assert_eq!(after.board.columns[0].name, "renamed");
            assert_eq!(after.board.columns[2].color.as_deref(), Some("#0a0b0c"));
            let kept: Vec<String> = after.board.columns.iter().map(|c| c.rank.clone()).collect();
            assert_eq!(kept, ranks, "no key is rewritten");
        }))
        .await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_board_name_two_boards_share_is_refused_as_ambiguous_with_the_count_only() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(Box::pin(async {
            let (_keep, source, repo) = world(dir.path()).await;
            let second = repo.board_create("work", None).await.unwrap();
            let args = [("board", "work"), ("color", "#f00")];
            let (kind, why) = call(&source, "lane.set-color", "todo", &args)
                .await
                .unwrap_err();
            assert_eq!(kind, "form-source-unknown-scope", "{why}");
            assert!(why.contains("2 boards"), "{why}");
            assert!(
                !why.contains(&second.id.to_string()),
                "no id of another board: {why}"
            );
            for entry in repo.boards().await.unwrap() {
                assert!(
                    entry.board.columns.iter().all(|c| c.color.is_none()),
                    "nothing was written"
                );
            }
            // the id of one board is not ambiguous
            let second_id = second.id.to_string();
            let args = [("board", second_id.as_str()), ("color", "#f00")];
            call(&source, "lane.set-color", "todo", &args)
                .await
                .unwrap();
            let colored = repo
                .boards()
                .await
                .unwrap()
                .iter()
                .filter(|e| e.board.columns[0].color.is_some())
                .count();
            assert_eq!(colored, 1);
        }))
        .await;
}
