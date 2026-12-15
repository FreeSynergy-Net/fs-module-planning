//! The Gantt renderer: a tree of tasks turned into the `gantt` vocabulary of the interfaces contract.
//!
//! Pattern: Strategy (in the Registry of renderers, key `gantt`) + Adapter (the nodes of tasks to [`Task`](crate::Task)s, the
//! [`TaskPlan`](crate::plan::TaskPlan) to the nodes of the contract). Pure: no reading, no rights, no drawing; `plan_of` runs
//! inside the renderer. Nothing is guessed: a field that is hidden or missing is missing and shows up as a doubt.
//!
//! The input tree (the convention of this renderer):
//! 1. The root is a grouping node of kind `Tasks`; its children are the tasks, in the order they are drawn.
//! 2. A task is a node of kind `Task` (the JSCalendar type), `id` = its `uid`.
//! 3. Its values carry the JSCalendar names `title`, `start` (local date-time), `timeZone`, `estimatedDuration` (ISO 8601),
//!    `percentComplete` (0..100), `progress` and, if known, `outcome` (the name of how it ended); a value that is not given is missing.
//! 4. A tie is a child of the task, of kind `Relation`, `id` = the other task's `uid`, with the value `relation` (the key of
//!    [`Relation`](crate::Relation), held by the predecessor as in RFC 9253) and, for a temporal tie, an optional `gap` (ISO 8601,
//!    may be negative).
//! 5. Any other kind, or a tie that cannot be read, or a dependency cycle: the tree is refused (`unsupported` / `invalid`).
//!
//! The viewer zone (for a start that floats) is given to [`GanttRenderer::new`], never read from the tree. The output is
//! the vocabulary of `data/renderers/gantt.toml` in `fs-interfaces`, every kind, path and word taken from its typed names.

mod chart;
mod iso;
mod reading;
mod renderer;
mod vocabulary;

pub use renderer::GanttRenderer;
