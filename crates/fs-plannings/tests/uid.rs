//! The task id: one checked word, parsed once.
//!
//! Pattern: Table of rows.

use fs_plannings::{TASK_UID_MAX, TaskUid, UidProblem};

#[test]
fn an_id_is_not_empty_not_long_and_has_no_control_character() {
    assert_eq!(TaskUid::parse(""), Err(UidProblem::Empty));
    assert_eq!(
        TaskUid::parse(&"x".repeat(TASK_UID_MAX + 1)),
        Err(UidProblem::TooLong)
    );
    assert_eq!(TaskUid::parse("a\nb"), Err(UidProblem::Control));
    assert_eq!(
        TaskUid::parse(&"x".repeat(TASK_UID_MAX))
            .unwrap()
            .as_str()
            .len(),
        TASK_UID_MAX
    );
    assert_eq!(TaskUid::parse("task-1").unwrap().to_string(), "task-1");
}
