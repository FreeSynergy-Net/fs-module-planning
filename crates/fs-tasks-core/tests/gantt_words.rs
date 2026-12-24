//! The words of the Gantt renderer come from the plan's own types, and progress asks the outcome registry.
//!
//! Pattern: Example-based tests over a Strategy (the renderer of key `gantt`).

use fs_kernel_interfaces::decision::Decide;
use fs_kernel_interfaces::module::{Actor, Caller, Context, Value};
use fs_kernel_interfaces::object::renderer_contract::{GanttKind, GanttPath, GanttRelation};
use fs_kernel_interfaces::object::{Command, Node, Renderer, Stamped};
use fs_kernel_interfaces::owner::fake::person;
use fs_kernel_types::CheckedName as _;
use fs_kernel_types::Utc;
use fs_kernel_types::contract_name::{CommandKey, KindName};
use fs_module_planning_tasks_core::TASK_TYPE;
use fs_module_planning_tasks_core::gantt::GanttRenderer;
use fs_module_planning_tasks_core::model::{OutcomeFacts, Reason, Station, Task, TaskOutcomes};
use fs_module_planning_tasks_core::plan::{Doubt, EdgeKind};

fn stamp() -> Stamped {
    let who = Caller::Connection(fs_kernel_way::Caller::made_up("1000", None));
    let cx = Context::from_connection(
        who,
        Actor::Person,
        person("urn:uuid:018f3a52-7c1e-7b3a-9d4e-5a6b7c8d9e01"),
    );
    let command = Command::new(
        KindName::parse("Task").expect("kind"),
        "Update",
        &CommandKey::parse("task.edit").expect("key"),
    );
    command.stamped_by_connection(cx, Utc::from_millis(1_700_000_000_000))
}

#[test]
fn every_tie_and_every_doubt_is_a_word_of_the_contract() {
    for kind in [
        EdgeKind::FinishToStart,
        EdgeKind::FinishToFinish,
        EdgeKind::StartToStart,
        EdgeKind::StartToFinish,
    ] {
        let word = kind.relation().as_str().to_ascii_uppercase();
        assert!(GanttRelation::parse(&word).is_ok(), "{word}");
    }
    let doubt = GanttKind::parse("gantt.doubt").expect("kind");
    let what = GanttPath::of(&doubt, "what").expect("path");
    for d in [
        Doubt::NoDuration,
        Doubt::UnreadableDuration,
        Doubt::UnreadableZone,
        Doubt::UnreadableStart,
        Doubt::FloatingStart,
    ] {
        assert!(
            matches!(
                what.rule().decide(
                    &fs_kernel_interfaces::object::renderer_contract::ValueWord::new(d.word())
                ),
                fs_kernel_interfaces::decision::Ruling::Yes(_)
            ),
            "{}",
            d.word()
        );
    }
}

/// The progress of the bar of a task that ended with `outcome`.
fn progress_after(outcome: &str) -> String {
    let outcomes = TaskOutcomes::standard();
    let mut task = Task::new("t");
    task.uid = "t".into();
    let facts = OutcomeFacts {
        reason: Reason::parse("not needed"),
        place: Station::parse("review"),
    };
    let ending = outcomes.by_name(outcome).expect("a standard outcome");
    task.end(ending, &facts, &stamp()).expect("ended");
    let mut node = Node::new(TASK_TYPE, "t");
    node.values = vec![
        Value::new("start", "2026-01-05T00:00:00"),
        Value::new("timeZone", "Etc/UTC"),
        Value::new("estimatedDuration", "P1D"),
        Value::new("progress", task.progress.as_deref().expect("a word")),
        Value::new("outcome", outcome),
    ];
    let chart = GanttRenderer::new(None)
        .render(&Node::grouping("Tasks", vec![node]))
        .expect("rendered");
    let bar = &chart.children[0].children[0];
    bar.values
        .iter()
        .find(|v| v.path == "progress")
        .map(|v| v.text.clone())
        .expect("a progress")
}

#[test]
fn only_an_outcome_that_completes_gives_a_full_bar() {
    assert_eq!(progress_after("done"), "100");
    assert_eq!(progress_after("skipped"), "0");
    assert_eq!(progress_after("failed"), "0");
}
