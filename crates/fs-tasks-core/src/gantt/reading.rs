//! Pattern: Adapter (a tree of nodes to [`Task`]s) - reads the input convention written in the module doc. Nothing is
//! guessed: a value that is not given, empty or not readable is missing, and `plan_of` turns that into a doubt.

use fs_kernel_interfaces::module::{Refusal, kinds};
use fs_kernel_interfaces::object::Node;

use crate::model::{OUTCOME_KEY, Relation};
use crate::{TASK_TYPE, Task};

/// The kind of the grouping root.
const TASKS: &str = "Tasks";
/// The kind of a tie held by a task.
const RELATION: &str = "Relation";

/// The tasks of an input tree.
pub(super) struct TasksReading;

fn value<'a>(node: &'a Node, path: &str) -> Option<&'a str> {
    node.values
        .iter()
        .find(|v| v.path == path)
        .map(|v| v.text.as_str())
        .filter(|t| !t.is_empty())
}

fn unsupported(what: &str) -> Refusal {
    Refusal::saying(&kinds::UNSUPPORTED, what)
}

impl TasksReading {
    /// The tasks of `tree`, in order.
    ///
    /// # Errors
    /// `unsupported` for a root or a child of another kind, a task without id, or a tie that cannot be read.
    #[allow(clippy::result_large_err)] // the one Refusal of the Renderer trait, which allows it too
    pub(super) fn tasks(tree: &Node) -> Result<Vec<Task>, Refusal> {
        if tree.kind != TASKS {
            return Err(unsupported("the root is not a set of tasks"));
        }
        tree.children.iter().map(Self::task).collect()
    }

    #[allow(clippy::result_large_err)] // the one Refusal of the Renderer trait, which allows it too
    fn task(node: &Node) -> Result<Task, Refusal> {
        if node.kind != TASK_TYPE || node.id.is_empty() {
            return Err(unsupported("a child of the tasks is not a task with an id"));
        }
        let text = |path| value(node, path).map(str::to_owned);
        let mut task = Task {
            uid: node.id.clone(),
            title: text("title"),
            start: text("start"),
            time_zone: text("timeZone"),
            estimated_duration: text("estimatedDuration"),
            percent_complete: value(node, "percentComplete")
                .and_then(|p| p.parse::<u8>().ok())
                .filter(|p| *p <= 100),
            progress: text("progress"),
            ..Task::default()
        };
        if let Some(name) = value(node, "outcome") {
            task.set_vendor(OUTCOME_KEY, serde_json::json!({ "name": name }));
        }
        for tie in &node.children {
            Self::tie(&mut task, tie)?;
        }
        Ok(task)
    }

    #[allow(clippy::result_large_err)] // the one Refusal of the Renderer trait, which allows it too
    fn tie(task: &mut Task, node: &Node) -> Result<(), Refusal> {
        let relation = (node.kind == RELATION && !node.id.is_empty())
            .then(|| value(node, "relation").and_then(Relation::parse))
            .flatten()
            .ok_or_else(|| unsupported("a tie of a task cannot be read"))?;
        task.relate_with_gap(&node.id, relation, value(node, "gap").unwrap_or(""))
            .map_err(|_| unsupported("the gap of a tie cannot be read"))
    }
}
