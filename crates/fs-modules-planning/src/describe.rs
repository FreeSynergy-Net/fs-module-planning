//! The description of a task: what a generated frontend is told (ADR 0066).
//!
//! Pattern: Registry entry (trait first) – [`TaskType`] implements `DescribesType` from `fs-types`, so
//! `TypeRegistry::register::<TaskType>()` puts it in the catalog the module serves. Labels are `planning.task.<field>`.
//! Deviation: a unit struct instead of the core `Task` (JSCalendar, `fs-jscalendar`) itself, because `DescribesType` and `Task` are both foreign here (orphan rule).
//!
//! Only the fields of the task that the service really serves (the facts of `cards-in-columns`) and writes are described;
//! the board, column and place of the card are not fields of the task.

use fs_types::{BasicType, DescribesType, FieldDescription, TypeDescription};

/// The name of the type in the catalog (the JSCalendar type of what is stored).
pub const TASK: &str = "Task";

/// The values of `progress` (RFC 8984 section 5.2.5), each has the word `planning.task.progress.<value>`.
pub const PROGRESS: [&str; 5] = [
    "needs-action",
    "in-process",
    "completed",
    "failed",
    "cancelled",
];

/// The task as a data type: its fields are the properties of the RFC 8984 `Task` the service serves, except `assignee`.
///
/// `assignee` is no name of RFC 8984: it is derived from `participants` (the persons whose role is owner, `Task::assignees()`) and
/// the service sends one value per person, so it is `multiple`. `participants` itself is a served fact but not described here
/// (on purpose: the frontends show the derived `assignee`).
pub struct TaskType;

impl DescribesType for TaskType {
    fn describe() -> TypeDescription {
        let field = |name: &str, basic, key: &str| {
            FieldDescription::new(name, basic).label(&format!("planning.task.{key}"))
        };
        TypeDescription::new(
            TASK,
            fs_modules_planning_client::SOCKET_PROGRAM,
            "RFC 8984 Task",
            "planning.task",
        )
        .field(field("title", BasicType::Text, "title"))
        .field(field(
            "description",
            BasicType::MultilineText,
            "description",
        ))
        .field(field("due", BasicType::DateTime, "due"))
        .field(field("priority", BasicType::Integer, "priority"))
        .field(field(
            "percentComplete",
            BasicType::Integer,
            "percent-complete",
        ))
        .field(field(
            "estimatedDuration",
            BasicType::Duration,
            "estimated-duration",
        ))
        .field(field("progress", BasicType::Choice, "progress").choices(&PROGRESS))
        .field(field("keywords", BasicType::Keywords, "keywords"))
        .field(field("color", BasicType::Color, "color"))
        .field(field("timeZone", BasicType::Text, "time-zone"))
        .field(
            field("assignee", BasicType::Reference, "assignee")
                .target("Person")
                .multiple(),
        )
    }
}
