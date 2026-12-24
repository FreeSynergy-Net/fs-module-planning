//! The commands of a board over a real service with an EMPTY store: `board.create` makes the first board, `board.rename` renames it,
//! `board.delete` removes it (its tasks stay), and the list `rows@1.1.0` scope `boards` shows what is there.
//!
//! Pattern: Scenario test (given a store without a board, when the commands run, then the list and the cards say it).
#![cfg(unix)]

mod common;

use common::{call, field, page, serve, serve_repo};
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_module_planning_tasks_core::TaskItems as _;
use tokio::task::LocalSet;

const BOARDS: &str = "rows@1.1.0";

async fn names(source: &form_source::Client) -> Vec<(String, String)> {
    let rows = page(source, BOARDS, "boards").await.unwrap();
    rows.iter()
        .map(|r| (r.0.clone(), field(r, "label").to_owned()))
        .collect()
}

#[tokio::test(flavor = "current_thread")]
async fn the_first_board_is_made_renamed_and_deleted_on_an_empty_store() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(async {
            let (socket, _stop, repo) = serve_repo(dir.path()).await;
            let connection = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            let source = connection.client.clone();
            assert!(names(&source).await.is_empty(), "the store starts empty");

            // create: works with no board, answers the id, the list shows it
            let id = call(&source, "board.create", "", &[("name", "Home")])
                .await
                .unwrap();
            assert_eq!(names(&source).await, [(id.clone(), "Home".to_owned())]);
            // a task can be made on it now (the card form takes the board by name)
            let uid = call(
                &source,
                "task.create",
                "",
                &[("title", "First"), ("column", "todo"), ("board", "Home")],
            )
            .await
            .unwrap();

            // rename by id: the name changes, the id and the card stay
            call(&source, "board.rename", &id, &[("name", "House")])
                .await
                .unwrap();
            assert_eq!(names(&source).await, [(id.clone(), "House".to_owned())]);
            let cards = page(&source, "cards-in-columns@1.4.0", "House")
                .await
                .unwrap();
            assert!(
                cards.iter().any(|r| r.0 == uid),
                "the card stays on the board"
            );

            // refused, nothing written: an empty name, an unknown board, a name twice, an argument that is not taken
            let (kind, _) = call(&source, "board.rename", &id, &[("name", " ")])
                .await
                .unwrap_err();
            assert_eq!(kind, "form-source-bad-arguments");
            let (kind, _) = call(&source, "board.rename", "nowhere", &[("name", "x")])
                .await
                .unwrap_err();
            assert_eq!(kind, "form-source-unknown-scope");
            let (kind, _) = call(
                &source,
                "board.create",
                "",
                &[("name", "Home"), ("colour", "red")],
            )
            .await
            .unwrap_err();
            assert_eq!(kind, "form-source-bad-arguments");
            let (kind, _) = call(&source, "board.create", "", &[("name", "  ")])
                .await
                .unwrap_err();
            assert_eq!(kind, "form-source-rejected");
            assert_eq!(names(&source).await, [(id.clone(), "House".to_owned())]);

            // delete by name: the board is gone, its task stays
            call(&source, "board.delete", "House", &[]).await.unwrap();
            assert_eq!(names(&source).await.len(), 0);
            // the task is still in the store (it only has no board to show it)
            assert!(
                repo.get_by_uid(&uid).await.unwrap().is_some(),
                "the task stays"
            );
            let (kind, _) = call(&source, "board.delete", "House", &[])
                .await
                .unwrap_err();
            assert_eq!(kind, "form-source-unknown-scope");
        })
        .await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_page_of_the_boards_offers_the_board_commands_only() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(async {
            let (socket, _stop) = serve(dir.path()).await;
            let connection = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            let source = connection.client.clone();
            call(&source, "board.create", "", &[("name", "Home")])
                .await
                .unwrap();
            let (set, records) = common::may_of(&source, BOARDS, "boards").await;
            assert_eq!(set, ["board.create"]);
            assert_eq!(records.len(), 1);
            assert_eq!(records[0].1, ["board.rename", "board.delete"]);
        })
        .await;
}

/// The keys the page of `form` / `scope` offers on the set (a new record): `page.may`.
async fn offered(source: &form_source::Client, form: &str, scope: &str) -> Vec<String> {
    let mut request = source.page_request();
    {
        let mut p = request.get();
        p.set_form(form);
        p.set_scope(scope);
        p.set_limit(10);
    }
    let answer = request.send().promise.await.unwrap();
    let page = answer.get().unwrap().get_page().unwrap();
    page.get_may()
        .unwrap()
        .iter()
        .map(|k| k.unwrap().to_string().unwrap())
        .collect()
}

#[tokio::test(flavor = "current_thread")]
async fn a_new_task_is_offered_only_when_a_board_exists() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(async {
            let (socket, _stop) = serve(dir.path()).await;
            let connection = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            let source = connection.client.clone();
            // empty store: the boards offer `board.create`; the cards offer nothing to create
            assert_eq!(offered(&source, BOARDS, "boards").await, ["board.create"]);
            let none: Vec<String> = Vec::new();
            assert_eq!(offered(&source, "cards-in-columns@1.4.0", "").await, none);
            let none: Vec<String> = Vec::new();
            assert_eq!(offered(&source, BOARDS, "").await, none);
            // still refused when asked anyway (the second guard stays): bad arguments, 400
            let refused = call(
                &source,
                "task.create",
                "",
                &[("title", "A"), ("column", "todo")],
            )
            .await
            .unwrap_err();
            assert!(
                format!("{refused:?}").contains("form-source-bad-arguments"),
                "{refused:?}"
            );
            // with a board the new task is offered again
            call(&source, "board.create", "", &[("name", "Home")])
                .await
                .unwrap();
            assert_eq!(
                offered(&source, "cards-in-columns@1.4.0", "").await,
                ["task.create"]
            );
            assert_eq!(offered(&source, BOARDS, "boards").await, ["board.create"]);
        })
        .await;
}

/// The titles of the cards a board shows, by the cards form (`cards-in-columns`) of the board named `board`.
async fn shown(source: &form_source::Client, board: &str) -> Vec<String> {
    page(source, "cards-in-columns@1.1", board)
        .await
        .unwrap()
        .into_iter()
        .map(|r| field(&r, "title").to_owned())
        .collect()
}

#[tokio::test(flavor = "current_thread")]
async fn a_card_made_on_a_board_with_a_label_takes_the_label_and_shows_on_that_board_only() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(async {
            let (socket, _stop, repo) = serve_repo(dir.path()).await;
            let connection = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            let source = connection.client.clone();
            for (name, label) in [("Home", "home"), ("Work", "work")] {
                call(
                    &source,
                    "board.create",
                    "",
                    &[("name", name), ("label", label)],
                )
                .await
                .unwrap();
            }
            call(&source, "board.create", "", &[("name", "All")])
                .await
                .unwrap();
            let uid = call(
                &source,
                "task.create",
                "",
                &[("title", "Card1"), ("column", "todo"), ("board", "Home")],
            )
            .await
            .unwrap();
            assert_eq!(shown(&source, "Home").await, ["Card1"]);
            assert!(shown(&source, "Work").await.is_empty(), "not on Work");
            assert_eq!(shown(&source, "All").await, ["Card1"], "no label = all");
            let task = repo.get_by_uid(&uid).await.unwrap().unwrap().task;
            assert_eq!(task.keywords.get("home"), Some(&true));
            assert_eq!(task.keywords.len(), 1);
        })
        .await;
}
