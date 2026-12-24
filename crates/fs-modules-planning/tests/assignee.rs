//! Who is in charge, written by `task.edit` (`assignee`, one argument per person) over a real service: the values replace who was in
//! charge, one empty value removes all, a wrong value writes nothing, and the change is taken back like every edit.
//!
//! Pattern: Scenario test + Oracle (the task as the core reads it back, not the answer of the command).
#![cfg(unix)]

mod common;

use common::{board_with, call, field, page, serve_repo};
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_module_planning::FORM_CARDS;
use fs_module_planning_tasks_core::model::{ACTOR_KEY, actor_type_of, assignee_iri};
use fs_module_planning_tasks_core::{Participant, Task, TaskItems, TaskRepo};
use tokio::task::LocalSet;

const ADA: &str = "freesynergy.net:person:ada";
const BOB: &str = "freesynergy.net:person:bob";
const CY: &str = "mailto:cy@example.org";

async fn task(repo: &TaskRepo, uid: &str) -> Task {
    repo.get_by_uid(uid).await.unwrap().expect("there").task
}

async fn in_charge(repo: &TaskRepo, uid: &str) -> Vec<String> {
    let task = task(repo, uid).await;
    let mut all: Vec<String> = task
        .assignees()
        .into_iter()
        .filter_map(assignee_iri)
        .collect();
    all.sort();
    all
}

async fn set(source: &form_source::Client, uid: &str, people: &[&str]) {
    let args: Vec<_> = people.iter().map(|p| ("assignee", *p)).collect();
    call(source, "task.edit", uid, &args).await.unwrap();
}

/// The newest change of this program, taken back.
async fn undo(source: &form_source::Client) {
    let mut list = source.changes_request();
    list.get().set_limit(100);
    let list = list.send().promise.await.unwrap();
    let newest = list.get().unwrap().get_items().unwrap().get(0);
    let id = newest.get_activity().unwrap();
    let mut back = source.revert_request();
    {
        let mut p = back.get();
        let mut change = p.reborrow().init_change();
        change.set_hi(id.get_hi());
        change.set_lo(id.get_lo());
        let mut step = p.init_step();
        step.set_run("undo");
        step.set_step(format!("{}", id.get_lo()).as_str());
    }
    let answer = back.send().promise.await.unwrap();
    let answer = answer.get().unwrap();
    assert!(!answer.get_failed(), "{:?}", answer.get_problem().unwrap());
}

#[tokio::test(flavor = "current_thread")]
async fn the_values_replace_who_is_in_charge_and_can_be_taken_back() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(async {
            let (socket, _stop, repo) = serve_repo(dir.path()).await;
            let source = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            let uid = board_with(&socket, &source.client, &["a"]).await.remove(0);
            let source = source.client;

            set(&source, &uid, &[ADA]).await;
            assert_eq!(in_charge(&repo, &uid).await, [ADA]);
            let ada = task(&repo, &uid).await;
            let p = ada.assignees()[0];
            // an IRI says neither a name nor a type: nothing is claimed
            assert_eq!((p.name.as_deref(), actor_type_of(p)), (None, None));
            let rows = page(&source, FORM_CARDS, "work").await.unwrap();
            assert_eq!(field(&rows[0], "assignee"), ADA);
            assert_eq!(field(&rows[0], "title"), "a", "only the people changed");

            // two arguments of one name, the same one twice is one participant; then another set replaces
            set(&source, &uid, &[ADA, CY, CY]).await;
            assert_eq!(in_charge(&repo, &uid).await, [ADA, CY]);
            assert_eq!(task(&repo, &uid).await.participants.len(), 2);
            set(&source, &uid, &[BOB]).await;
            assert_eq!(in_charge(&repo, &uid).await, [BOB]);
            assert_eq!(task(&repo, &uid).await.participants.len(), 1);

            // an edit without `assignee` leaves them
            call(&source, "task.edit", &uid, &[("title", "b")])
                .await
                .unwrap();
            assert_eq!(in_charge(&repo, &uid).await, [BOB]);

            set(&source, &uid, &[""]).await;
            assert!(task(&repo, &uid).await.participants.is_empty());
            undo(&source).await;
            assert_eq!(in_charge(&repo, &uid).await, [BOB]);
        })
        .await;
}

/// Someone with another role stays a participant, with name and the rest as they were.
#[tokio::test(flavor = "current_thread")]
async fn another_role_and_what_is_known_about_a_participant_stay() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(async {
            let (socket, _stop, repo) = serve_repo(dir.path()).await;
            let source = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            let mut made = Task::new("a");
            for (key, name, iri, roles) in [
                ("p1", "Ada", ADA, ["chair", "attendee"]),
                ("p2", "Bob", BOB, ["attendee", "attendee"]),
            ] {
                let mut p = Participant::default();
                p.name = Some(name.into());
                p.extra.insert(ACTOR_KEY.into(), iri.into());
                p.roles.extend(roles.map(|r| (r.to_owned(), true)));
                made.participants.insert(key.into(), p);
            }
            let uid = repo.create(made).await.unwrap().task.uid;

            set(&source.client, &uid, &[BOB]).await;
            let t = task(&repo, &uid).await;
            assert_eq!(in_charge(&repo, &uid).await, [BOB]);
            assert_eq!(t.participants["p1"].name.as_deref(), Some("Ada"));
            assert!(!t.participants["p1"].roles.contains_key("chair"));
            assert!(t.participants["p1"].roles.contains_key("attendee"));
            assert_eq!(t.participants["p2"].name.as_deref(), Some("Bob"));
            assert!(t.participants["p2"].roles.contains_key("attendee"));
        })
        .await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_value_that_is_no_iri_writes_nothing() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(async {
            let (socket, _stop, repo) = serve_repo(dir.path()).await;
            let source = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            let uid = board_with(&socket, &source.client, &["a"]).await.remove(0);
            set(&source.client, &uid, &[ADA]).await;
            let before = task(&repo, &uid).await;
            let long = format!("urn:{}", "x".repeat(2048));
            for bad in [
                vec!["Ada"],
                vec!["mailto:"],
                vec![":x"],
                vec!["1a:x"],
                vec!["urn:a b"],
                vec![long.as_str()],
                // an empty value removes only when it is the only one
                vec!["", BOB],
                vec![BOB, "Ada"],
            ] {
                let mut args = vec![("title", "changed")];
                args.extend(bad.iter().map(|v| ("assignee", *v)));
                let (kind, why) = call(&source.client, "task.edit", &uid, &args)
                    .await
                    .unwrap_err();
                assert_eq!(kind, "form-source-rejected", "{bad:?}: {why}");
            }
            assert_eq!(task(&repo, &uid).await, before);
        })
        .await;
}
