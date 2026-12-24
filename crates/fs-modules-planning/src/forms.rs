//! What the planning module draws and says of itself: the forms it serves (`cards-in-columns@1.4`, and 1.3, 1.2, 1.1 and 1.0 for
//! reading, `rows@1.1` and `rows@1.0` (for reading), `bars-in-time@1.1`), its provider name and level, and the reader of its store that `PlanningCore` pages through.
//!
//! Pattern: Adapter (the board layout and the tasks of the core, as records by the field names of `catalog/forms.json`). The wire of
//! `FormSource` is not here: `fs_rpc::Guarded<PlanningCore>` serves it, next to the contract `tasks.capnp` on the same socket
//! (`root.rs`). The wire name of a command is its capability key of the contract; the values of a command are text.

use std::sync::Arc;

use fs_module_planning_tasks_core::{TaskRepo, Zone};
use fs_objects::Origin;

use crate::write::{BAD_ARGS, problem};

/// Who the service says it is in `hello`.
pub const PROVIDER: &str = "planning";

/// The level of `FormSource` this service speaks (`hello`): 2 = compare-and-set, undo, `introduce`, `changes` and `watch`. It is its OWN number, not
/// `fs_kernel_interfaces::forms::FORM_SOURCE_LEVEL`: levels are cumulative and that constant rises with the host, but this service says what it does.
pub const LEVEL: u32 = 2;

/// The form this module draws and writes, as `name@x.y.z` (a key of `schema/forms.txt`): `cards-in-columns@1.4.0` has the channels (as 1.3.0, 1.2.0) `order`
/// (read only: the sequence), `after`, `before`, `create` and `remove` and the `writes` of `move`, plus `state`, `assignee` (repeats) and `time-zone`.
/// `catalog/forms.json` declares this version as `1.4.0` (`x.y.z`).
pub const FORM_CARDS: &str = "cards-in-columns@1.4.0";

/// The name of the form and the older minors of it that are still read (`1.1`, `1.0`: the same cards, a subset of the channels); both ways
/// of writing the key (`x.y`, `x.y.z`) are taken, the patch does not count.
pub const FORM_NAME: &str = "cards-in-columns";

/// The second form: `rows@1.1.0`, with the type `Task` (the tasks as rows) or `Lane` (the lanes of a swim-lane view, scope `lanes:<axis>[:<board>]`).
pub const FORM_ROWS: &str = "rows@1.1.0";

/// The third form: `bars-in-time@1.1.0`, the due dates of the tasks (read only, `bars.rs`; scope = a board, empty = every board).
pub const FORM_BARS: &str = "bars-in-time@1.1.0";

/// The most records of one page when the caller names no limit (or a bigger one).
pub const PAGE_MAX: u32 = 500;

pub(crate) const UNKNOWN_FORM: &str = "form-source-unknown-form";

/// The reader of the store for ONE call: the handle written as the connection, and the origin it claimed (`changes` of the own program).
pub(crate) struct Reading {
    pub(crate) repo: Arc<TaskRepo>,
    pub(crate) origin: Origin,
    /// The zone of who looks, for a due time without one.
    pub(crate) viewer: Option<Zone>,
}

/// The offset a cursor of this service says (empty = the start); anything else is `bad-arguments`.
pub(crate) fn offset_of(bytes: &[u8]) -> capnp::Result<usize> {
    if bytes.is_empty() {
        return Ok(0);
    }
    std::str::from_utf8(bytes)
        .ok()
        .and_then(|t| t.parse().ok())
        .ok_or_else(|| problem(BAD_ARGS, "the cursor is not one of this service", 400).into_error())
}

/// The number of records of one page: no limit (0) or a bigger one than `PAGE_MAX` is `PAGE_MAX`.
pub(crate) fn limit_of(limit: u32) -> usize {
    (match limit {
        0 => PAGE_MAX,
        n => n.min(PAGE_MAX),
    }) as usize
}
