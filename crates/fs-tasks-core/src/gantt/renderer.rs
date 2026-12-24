//! Pattern: Strategy - the renderer of key `gantt`: a tree of tasks to the vocabulary of the Gantt contract. Pure.

use fs_kernel_interfaces::module::{Refusal, kinds};
use fs_kernel_interfaces::object::renderer_contract::gantt;
use fs_kernel_interfaces::object::{Keyed, Node, Renderer};

use super::chart::ChartBuilder;
use super::reading::TasksReading;
use crate::model::TaskOutcomes;
use crate::plan::{ScheduleError, plan_of};
use crate::time::Zone;

/// Renders a tree of tasks (see the module doc for its shape) as a Gantt chart: rows with bars, milestones, unplaced marks or
/// doubts, and the ties between them. `plan_of` runs inside; the same tree always gives the same chart.
#[derive(Clone, Debug)]
pub struct GanttRenderer {
    viewer: Option<Zone>,
    outcomes: TaskOutcomes,
    key: String,
}

impl GanttRenderer {
    /// A renderer for a viewer in `viewer` (the zone a floating start counts in); `None` = no zone, a floating start is a doubt.
    #[must_use]
    pub fn new(viewer: Option<Zone>) -> Self {
        Self {
            viewer,
            outcomes: TaskOutcomes::standard(),
            key: gantt().renderer().to_string(),
        }
    }
}

impl Keyed for GanttRenderer {
    fn key(&self) -> &str {
        &self.key
    }
}

impl Renderer for GanttRenderer {
    fn render(&self, tree: &Node) -> Result<Node, Refusal> {
        let tasks = TasksReading::tasks(tree)?;
        let plan = plan_of(&tasks, self.viewer.as_ref()).map_err(|why| match why {
            ScheduleError::Cycle(_) => Refusal::saying(&kinds::INVALID, "the tasks tie in a cycle"),
            ScheduleError::OutOfRange => {
                Refusal::saying(&kinds::INVALID, "the times leave the range of dates")
            }
        })?;
        ChartBuilder {
            tasks: &tasks,
            plan: &plan,
            viewer: self.viewer.as_ref(),
            outcomes: &self.outcomes,
        }
        .build()
        .map_err(|_| Refusal::saying(&kinds::INTERNAL, ""))
    }
}
