//! The `source` of the parameter `column` in `catalog/commands.json` (`fs_kernel_module::ParamSource`): the catalog says it, the template names
//! parameters of the same command, and the expanded scope lists exactly the columns of the chosen board.
//!
//! Pattern: Contract test – the file is read by `fs_kernel_module::read_commands`; the form source of the service is the truth the scope must reach.
#![cfg(unix)]

mod common;

use common::{field, page, serve_repo};
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_kernel_interfaces::tasks_capnp::tasks;
use fs_kernel_module::{CommandKind, ModuleCatalog};
use fs_kernel_types::CheckedName as _;
use fs_module_planning_tasks_core::Boards;
use tokio::task::LocalSet;

const FILE: &str = include_str!("../../../catalog/commands.json");

fn kind_of(key: &fs_kernel_types::contract_name::CommandKey) -> CommandKind {
    use fs_kernel_types::CheckedName as _;
    let key = key.as_str();
    if key == "task.create" || key == "board.create" {
        CommandKind::Set
    } else {
        CommandKind::Record
    }
}

#[test]
fn column_of_task_create_and_card_move_has_the_source_of_the_columns_of_the_board() {
    let read = ModuleCatalog::parse(FILE)
        .unwrap()
        .declared_commands(kind_of);
    for key in ["task.create", "card.move"] {
        let c = read.iter().find(|c| c.key.as_str() == key).unwrap();
        let p = c.params.iter().find(|p| p.name == "column").unwrap();
        let s = p
            .source
            .as_ref()
            .unwrap_or_else(|| panic!("{key}: no source"));
        assert_eq!(
            (s.form.as_str(), s.scope.as_str()),
            ("rows@1.1.0", "lanes:column:{board}"),
            "{key}"
        );
    }
}

#[test]
fn every_source_has_a_scope_and_names_only_parameters_of_its_own_command() {
    let read = ModuleCatalog::parse(FILE)
        .unwrap()
        .declared_commands(kind_of);
    let mut seen = 0;
    for c in &read {
        for p in &c.params {
            let Some(s) = &p.source else { continue };
            seen += 1;
            // fs-module reads a missing scope as an empty template (valid, but it would ask for nothing): refused here
            assert!(!s.scope.is_empty(), "{}.{}: empty scope", c.key, p.name);
            for var in s.vars() {
                assert!(
                    c.params.iter().any(|q| q.name == var),
                    "{}.{}: the variable `{var}` is no parameter of the command",
                    c.key,
                    p.name
                );
            }
        }
    }
    assert_eq!(
        seen, 5,
        "task.create and card.move (column), lane.add and lane.move (after), lane.delete (move_to)"
    );
}

#[tokio::test(flavor = "current_thread")]
async fn the_expanded_scope_lists_exactly_the_columns_of_the_chosen_board() {
    let read = ModuleCatalog::parse(FILE)
        .unwrap()
        .declared_commands(kind_of);
    let source = read
        .iter()
        .find(|c| c.key.as_str() == "card.move")
        .and_then(|c| c.params.iter().find(|p| p.name == "column"))
        .and_then(|p| p.source.clone())
        .unwrap();
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(Box::pin(async {
            let (socket, _stop, repo) = serve_repo(dir.path()).await;
            let client = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            let t = fs_rpc::connect::<tasks::Client>(&socket).await.unwrap();
            let boards = t.client.boards_request().send().pipeline.get_boards();
            let mut create = boards.create_request();
            create.get().set_name("work");
            create.send().promise.await.unwrap();
            let id = repo.boards().await.unwrap().remove(0).id.to_string();
            let scope = source
                .expand(|n| (n == "board").then_some(id.as_str()))
                .unwrap();
            assert_eq!(scope, format!("lanes:column:{id}"));
            let rows = page(&client.client, &source.form, &scope).await.unwrap();
            let ids: Vec<&str> = rows.iter().map(|r| r.0.as_str()).collect();
            assert_eq!(ids, ["todo", "doing", "done", "closed"]);
            assert_eq!(field(&rows[1], "label"), "In progress");
            // no board chosen yet: nothing to ask, the field stays free text
            assert_eq!(source.expand(|_| None), None);
        }))
        .await;
}
