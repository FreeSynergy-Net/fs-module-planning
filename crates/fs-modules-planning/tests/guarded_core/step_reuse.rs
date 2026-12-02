//! The step key and what was asked: the same key with ANOTHER request is `step-reused` 422 and writes nothing; the same key with the
//! SAME request is a repetition that answers with the record of the first run.
//!
//! Pattern: Scenario tests (Idempotent Receiver with request fingerprint, seen from the caller).

use super::fixture::empty;
use super::{cx, inv};
use fs_interfaces::module::{Invocation, ModuleCore, StepRef};
use fs_modules_planning::PlanningCore;
use fs_tasks_core::{Boards, TaskItems};
use tokio::task::LocalSet;

fn with_step(mut i: Invocation, run: &str, step: &str) -> Invocation {
    i.step = Some(StepRef::new(run, step));
    i
}

#[tokio::test(flavor = "current_thread")]
async fn board_create_twice_with_one_key_and_another_name_is_step_reused() {
    LocalSet::new()
        .run_until(async {
            let w = empty(1024).await;
            let core = PlanningCore::new(w.repo.clone());
            let make = |name| with_step(inv("board.create", "", &[("name", name)]), "r", "1");
            core.apply(&cx(), make("first")).await.unwrap();
            let refused = core.apply(&cx(), make("second")).await.unwrap_err();
            assert_eq!(
                (refused.kind.as_str(), refused.status),
                ("step-reused", 422),
                "{refused:?}"
            );
            let boards = w.repo.boards().await.unwrap();
            assert_eq!(boards.len(), 1, "nothing was written the second time");
            assert_eq!(boards[0].board.name, "first");
        })
        .await;
}

#[tokio::test(flavor = "current_thread")]
async fn task_create_with_the_key_of_a_board_create_is_step_reused_and_leaves_no_card() {
    LocalSet::new()
        .run_until(async {
            let w = empty(1024).await;
            let core = PlanningCore::new(w.repo.clone());
            let made = core
                .apply(
                    &cx(),
                    with_step(inv("board.create", "", &[("name", "work")]), "r", "1"),
                )
                .await
                .unwrap();
            assert!(!made.record.is_empty());
            let card = with_step(
                inv("task.create", "", &[("title", "Probe"), ("board", "work")]),
                "r",
                "1",
            );
            let refused = core.apply(&cx(), card).await.unwrap_err();
            assert_eq!(
                (refused.kind.as_str(), refused.status),
                ("step-reused", 422),
                "{refused:?}"
            );
            assert!(w.repo.list().await.unwrap().is_empty(), "no card was made");
        })
        .await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_true_repetition_of_board_create_answers_with_the_first_record() {
    LocalSet::new()
        .run_until(async {
            let w = empty(1024).await;
            let core = PlanningCore::new(w.repo.clone());
            let ask = || with_step(inv("board.create", "", &[("name", "work")]), "r", "1");
            let first = core.apply(&cx(), ask()).await.unwrap();
            let again = core.apply(&cx(), ask()).await.unwrap();
            assert_eq!(first.record, again.record, "the record of the first run");
            let boards = w.repo.boards().await.unwrap();
            assert_eq!(boards.len(), 1);
            assert_eq!(boards[0].id.to_string(), again.record);
        })
        .await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_true_repetition_of_task_create_answers_with_the_first_record() {
    LocalSet::new()
        .run_until(async {
            let w = empty(1024).await;
            w.repo.board_create("work", None).await.unwrap();
            let core = PlanningCore::new(w.repo.clone());
            let ask = || {
                with_step(
                    inv("task.create", "", &[("title", "Probe"), ("board", "work")]),
                    "r",
                    "2",
                )
            };
            let first = core.apply(&cx(), ask()).await.unwrap();
            let again = core.apply(&cx(), ask()).await.unwrap();
            assert_eq!(first.record, again.record, "the uid of the first card");
            let cards = w.repo.list().await.unwrap();
            assert_eq!(cards.len(), 1, "one card, not two");
            assert_eq!(cards[0].task.uid, again.record);
        })
        .await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_board_that_is_not_there_does_not_talk_about_a_task() {
    LocalSet::new()
        .run_until(async {
            let w = empty(1024).await;
            let id = fs_objects::ObjectId::new();
            let err = w.repo.board_delete(id).await.unwrap_err();
            let text = err.to_string();
            assert!(text.contains("not found"), "{text}");
            assert!(!text.contains("task"), "{text}");
        })
        .await;
}
