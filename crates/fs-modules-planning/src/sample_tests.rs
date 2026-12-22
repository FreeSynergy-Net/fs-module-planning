//! The sample mode: the fixed data is there, and every write is refused without a change.
//!
//! Pattern: scenario tests over the core (`TaskRepo`), no socket.

use fs_module_planning_tasks_core::{Boards, Task, TaskItems};

use crate::sample::{READ_ONLY, sample_repo};

#[tokio::test(flavor = "current_thread")]
async fn the_sample_is_read_and_a_write_is_refused_with_the_clear_text() {
    let repo = sample_repo("https://local.invalid/users/sample")
        .await
        .unwrap();
    assert_eq!(
        repo.list().await.unwrap().len(),
        9,
        "three tasks and the plan of six"
    );
    let boards = repo.boards().await.unwrap();
    assert_eq!(boards.len(), 1, "the board Beispiel");
    assert_eq!(boards[0].board.columns.len(), 2, "Offen, In Arbeit");
    let refused = repo.create(Task::new("x")).await.unwrap_err().to_string();
    assert!(refused.contains(READ_ONLY), "{refused}");
    let refused = repo.board_create("y", None).await.unwrap_err().to_string();
    assert!(refused.contains(READ_ONLY), "{refused}");
    assert_eq!(repo.list().await.unwrap().len(), 9, "nothing was written");
}
