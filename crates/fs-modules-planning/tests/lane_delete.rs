//! `lane.delete` over the service: an empty lane goes; a lane with cards goes only with `move_to`, and then its cards move in the same write,
//! in the same order; a refusal names the count only and writes nothing; the last lane stays; the other lanes keep their order keys.
//!
//! Pattern: Contract test (the delete rules of the cut CUT-lane-object-color-2026-12-23, M2 and N1).
#![cfg(unix)]

mod common;

use common::{call, page, serve_repo};
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_module_planning_tasks_core::{Boards, Task, TaskItems, TaskRepo};
use tokio::task::LocalSet;

type Repo = std::sync::Arc<TaskRepo>;

struct Keep(#[allow(dead_code)] Box<dyn std::any::Any>);

async fn world(dir: &std::path::Path) -> (Keep, form_source::Client, Repo) {
    let (socket, stop, repo) = serve_repo(dir).await;
    let source = fs_rpc::connect::<form_source::Client>(&socket)
        .await
        .unwrap();
    repo.board_create("work", None).await.unwrap();
    let client = source.client.clone();
    (Keep(Box::new((source, stop))), client, repo)
}

async fn card(repo: &Repo, uid: &str, progress: &str) {
    let mut t = Task::new(uid);
    t.uid = uid.into();
    t.progress = Some(progress.into());
    repo.create(t).await.unwrap();
}

/// The lanes of the only board as `(id, rank)`.
async fn lanes(repo: &Repo) -> Vec<(String, String)> {
    let board = repo.boards().await.unwrap().remove(0).board;
    board.columns.into_iter().map(|c| (c.id, c.rank)).collect()
}

/// The cards of every lane, as the layout shows them: lane id to uids.
async fn cards(repo: &Repo) -> Vec<(String, Vec<String>)> {
    let id = repo.boards().await.unwrap().remove(0).id;
    let layout = repo.board_layout(id).await.unwrap();
    layout
        .columns
        .into_iter()
        .map(|c| (c.column.id, c.cards))
        .collect()
}

fn args(move_to: &str) -> [(&str, &str); 2] {
    [("board", "work"), ("move_to", move_to)]
}

#[tokio::test(flavor = "current_thread")]
async fn an_empty_lane_is_deleted_and_the_other_lanes_keep_their_keys() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(Box::pin(async {
            let (_keep, source, repo) = world(dir.path()).await;
            let before = lanes(&repo).await;
            let done = call(&source, "lane.delete", "doing", &args(""))
                .await
                .unwrap();
            assert_eq!(done, "doing");
            let after = lanes(&repo).await;
            let expected: Vec<_> = before
                .iter()
                .filter(|(id, _)| id != "doing")
                .cloned()
                .collect();
            assert_eq!(
                after, expected,
                "one lane and one key are gone, every other key is as it was"
            );
            let rows = page(&source, "rows@1.1.0", "lanes:column:work")
                .await
                .unwrap();
            let todo = rows.iter().find(|r| r.0 == "todo").unwrap();
            assert_eq!(
                common::field(todo, "before"),
                "done",
                "the neighbours follow"
            );
        }))
        .await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_lane_with_cards_is_refused_without_move_to_with_the_count_only_and_nothing_is_written() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(Box::pin(async {
            let (_keep, source, repo) = world(dir.path()).await;
            card(&repo, "secret-name-a", "needs-action").await;
            card(&repo, "secret-name-b", "needs-action").await;
            let (lanes_before, cards_before) = (lanes(&repo).await, cards(&repo).await);
            let (kind, why) = call(&source, "lane.delete", "todo", &args(""))
                .await
                .unwrap_err();
            assert_eq!(kind, "form-source-rejected", "{why}");
            assert!(why.contains("2 card(s)"), "{why}");
            assert!(!why.contains("secret-name"), "no card is named: {why}");
            assert_eq!(
                (lanes(&repo).await, cards(&repo).await),
                (lanes_before, cards_before)
            );
        }))
        .await;
}

#[tokio::test(flavor = "current_thread")]
async fn with_move_to_the_cards_go_to_that_lane_in_the_same_order_and_the_lane_goes() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(Box::pin(async {
            let (_keep, source, repo) = world(dir.path()).await;
            card(&repo, "a", "needs-action").await;
            card(&repo, "b", "needs-action").await;
            card(&repo, "c", "needs-action").await;
            card(&repo, "d", "in-process").await;
            let kept: Vec<_> = lanes(&repo)
                .await
                .into_iter()
                .filter(|(id, _)| id != "todo")
                .collect();
            call(&source, "lane.delete", "todo", &args("doing"))
                .await
                .unwrap();
            let after = cards(&repo).await;
            assert!(after.iter().all(|(id, _)| id != "todo"), "the lane is gone");
            let doing = &after.iter().find(|(id, _)| id == "doing").unwrap().1;
            // the moved cards are PLACED (pinned in the new lane, in the order they had); a card the target holds by its progress only stays
            // behind the placed ones, as the layout always shows them
            assert_eq!(
                doing,
                &["a", "b", "c", "d"],
                "the moved cards keep their order"
            );
            assert_eq!(lanes(&repo).await, kept, "the other lanes keep their keys");
        }))
        .await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_placed_card_moves_too_and_the_order_of_placed_cards_is_kept() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(Box::pin(async {
            let (_keep, source, repo) = world(dir.path()).await;
            for uid in ["a", "b", "c"] {
                card(&repo, uid, "needs-action").await;
            }
            // put c above a by hand: the placed order wins over the order of creation
            let id = repo.boards().await.unwrap().remove(0).id;
            repo.board_move_card(id, "c", "todo", Some(0))
                .await
                .unwrap();
            let order_before = cards(&repo)
                .await
                .into_iter()
                .find(|(l, _)| l == "todo")
                .unwrap()
                .1;
            call(&source, "lane.delete", "todo", &args("done"))
                .await
                .unwrap();
            let done = cards(&repo)
                .await
                .into_iter()
                .find(|(l, _)| l == "done")
                .unwrap()
                .1;
            assert_eq!(
                done, order_before,
                "the order the lane showed is the order in the new lane"
            );
        }))
        .await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_bad_target_is_refused_and_nothing_is_written() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(Box::pin(async {
            let (_keep, source, repo) = world(dir.path()).await;
            repo.board_create("other", None).await.unwrap();
            // a lane that only the other board has
            let other = repo
                .boards()
                .await
                .unwrap()
                .into_iter()
                .find(|e| e.board.name == "other")
                .unwrap();
            let read = other.revision();
            let mut board = other.board.clone();
            board
                .insert_column(
                    fs_module_planning_tasks_core::model::Column::new(
                        "elsewhere",
                        "Elsewhere",
                        &[],
                    ),
                    None,
                    &fs_module_planning_tasks_core::model::LaneLimits::default(),
                )
                .unwrap();
            repo.board_edit(other.id, read, board).await.unwrap();
            card(&repo, "a", "needs-action").await;
            let (lanes_before, cards_before) = (lanes(&repo).await, cards(&repo).await);
            for (target, expect) in [
                ("todo", "form-source-bad-arguments"),
                ("nowhere", "form-source-bad-arguments"),
                ("elsewhere", "form-source-bad-arguments"),
            ] {
                let (kind, why) = call(&source, "lane.delete", "todo", &args(target))
                    .await
                    .unwrap_err();
                assert_eq!(kind, expect, "{target}: {why}");
                assert_eq!(
                    (lanes(&repo).await, cards(&repo).await),
                    (lanes_before.clone(), cards_before.clone()),
                    "{target}"
                );
            }
            let (kind, _) = call(&source, "lane.delete", "nowhere", &args(""))
                .await
                .unwrap_err();
            assert_eq!(kind, "form-source-unknown-record");
        }))
        .await;
}

#[tokio::test(flavor = "current_thread")]
async fn the_last_lane_of_a_board_is_refused() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(Box::pin(async {
            let (_keep, source, repo) = world(dir.path()).await;
            for lane in ["todo", "doing", "done"] {
                call(&source, "lane.delete", lane, &args("")).await.unwrap();
            }
            let before = lanes(&repo).await;
            assert_eq!(before.len(), 1);
            let (kind, why) = call(&source, "lane.delete", "closed", &args(""))
                .await
                .unwrap_err();
            assert_eq!(kind, "form-source-rejected", "{why}");
            assert!(why.contains("at least one lane"), "{why}");
            assert_eq!(lanes(&repo).await, before);
        }))
        .await;
}

#[tokio::test(flavor = "current_thread")]
async fn the_column_edit_still_refuses_a_lane_that_holds_cards() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(Box::pin(async {
            let (_keep, _source, repo) = world(dir.path()).await;
            card(&repo, "a", "needs-action").await;
            let entry = repo.boards().await.unwrap().remove(0);
            let read = entry.revision();
            let mut board = entry.board.clone();
            board.columns.retain(|c| c.id != "todo");
            let err = repo
                .board_edit(entry.id, read, board)
                .await
                .unwrap_err()
                .to_string();
            assert!(err.contains("not empty") && err.contains("1 card"), "{err}");
        }))
        .await;
}
