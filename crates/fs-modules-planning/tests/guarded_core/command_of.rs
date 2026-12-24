//! `command_of`: the command a change was made with, also for its undo and the undo of that undo; nothing for anything else.
//!
//! Pattern: Scenario test (given a change of a command, when it is taken back twice, then every step names the first command).

use std::rc::Rc;

use super::fixture::world;
use super::{cx, inv, stamped};
use fs_kernel_interfaces::module::{ChangesQuery, ModuleCore, ModuleRead, StepRef, admit_revert};
use fs_kernel_types::Utc;
use fs_module_planning::PlanningCore;
use tokio::task::LocalSet;

#[tokio::test(flavor = "current_thread")]
async fn a_change_its_undo_and_the_redo_name_the_first_command() {
    LocalSet::new()
        .run_until(Box::pin(async {
            let w = world().await;
            let core = Rc::new(PlanningCore::new(w.repo.clone()));
            let cx = cx();
            let sent = inv(
                "card.move",
                &w.uids[0],
                &[("board", "work"), ("column", "doing")],
            );
            let done = core.apply(&stamped(&cx, sent)).await.unwrap();
            let mut change = done.change.as_ref().unwrap().activity.clone();
            for _ in 0..3 {
                let named = core.command_of(&cx, &change).await.unwrap();
                assert_eq!(named.as_deref(), Some("card.move"));
                let cleared = admit_revert(&*core, &cx, &change).await.ok().unwrap();
                let undone = core
                    .revert(cleared, StepRef::new("", ""), Utc::from_millis(0))
                    .await
                    .unwrap();
                change = undone.change.as_ref().unwrap().activity.clone();
            }
            for never in ["", "any", "00000000-0000-7000-8000-000000000000"] {
                assert_eq!(core.command_of(&cx, never).await.unwrap(), None, "{never}");
            }
            // the note of a command is no change of its own
            let mut query = ChangesQuery::default();
            query.limit = 500;
            let listed = core.changes(&cx, query).await.unwrap();
            for one in listed.changes {
                let named = core.command_of(&cx, &one.activity).await.unwrap();
                assert!(named.is_none_or(|c| c == "card.move"));
            }
        }))
        .await;
}

/// A change without its own note never borrows the note of a later change of the same task.
#[tokio::test(flavor = "current_thread")]
async fn a_change_without_its_note_stays_unnamed_beside_a_later_named_one() {
    LocalSet::new()
        .run_until(Box::pin(async {
            let w = world().await;
            let (task, _) = w.repo.rev_of(&w.uids[0]).await.unwrap().unwrap();
            // the task was made by the store itself, so its creation has no note
            let heads = w
                .repo
                .changes_of(&fs_objects::ChangeFilter::default())
                .await
                .unwrap();
            let made = heads.iter().find(|a| a.object == task.id).unwrap();
            let made = made.id.as_uuid().to_string();
            let core = PlanningCore::new(w.repo.clone());
            let cx = cx();
            let sent = inv(
                "card.move",
                &w.uids[0],
                &[("board", "work"), ("column", "doing")],
            );
            let done = core.apply(&stamped(&cx, sent)).await.unwrap();
            let later = done.change.as_ref().unwrap().activity.clone();
            let named = core.command_of(&cx, &later).await.unwrap();
            assert_eq!(named.as_deref(), Some("card.move"));
            assert_eq!(core.command_of(&cx, &made).await.unwrap(), None);
            assert!(admit_revert(&core, &cx, &made).await.is_err());
        }))
        .await;
}
