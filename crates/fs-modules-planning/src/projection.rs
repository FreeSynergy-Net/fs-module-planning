//! The forms this module draws, each as one object: which keys it answers to, its records and what may be done there.
//!
//! Pattern: Strategy + Registry - [`forms`] gives the kit's `FormTable`; a new form is a new object and its entry, `page_data` and
//! `follows` do not change.

use async_trait::async_trait;
use fs_kernel_service_kit::forms::{FormKey, FormTable};
use fs_module_planning_tasks_core::{Boards as _, TaskItems as _};

use crate::bars::Bars;
use crate::board_cmds::{BOARD_RECORD_COMMANDS, BOARD_SET_COMMANDS};
use crate::board_rows::BOARDS;
use crate::errors::rpc_error;
use crate::forms::{FORM_BARS, FORM_CARDS, FORM_ROWS, Reading};
use crate::lane_cmds::{LANE_RECORD_COMMANDS, LANE_SET_COMMANDS};
use crate::lanes::LANES;
use crate::list::Row;
use crate::write::{RECORD_COMMANDS, SET_COMMANDS, may};

/// What may be done on a page: on each record, and on the set.
#[derive(Default)]
pub(crate) struct Offer {
    pub(crate) on_record: Vec<&'static str>,
    pub(crate) on_set: Vec<&'static str>,
}

/// Pattern: Strategy - one form over the tasks and boards of the store.
#[async_trait(?Send)]
pub(crate) trait Projection: Sync {
    /// The total and the records of `scope` from `skip`, at most `limit`.
    async fn records(
        &self,
        reading: &Reading,
        scope: &str,
        skip: usize,
        limit: usize,
    ) -> capnp::Result<(usize, Vec<Row>)>;

    /// What may be done in `scope`; nothing, unless the form says so.
    async fn offer(&self, _reading: &Reading, _scope: &str) -> capnp::Result<Offer> {
        Ok(Offer::default())
    }

    /// Whether `watch` and `changes` follow this form.
    fn followed(&self) -> bool {
        false
    }
}

/// Every form of the module and the object that draws it.
/// Built for each call: the library keeps no static (`tests/core_takes_nothing.rs`).
pub(crate) fn forms() -> FormTable<&'static dyn Projection> {
    let entries: [(&str, &'static dyn Projection); 8] = [
        ("cards-in-columns@1.0", &Cards),
        ("cards-in-columns@1.1", &Cards),
        ("cards-in-columns@1.2", &Cards),
        ("cards-in-columns@1.3", &Cards),
        ("cards-in-columns@1.4", &Cards),
        ("rows@1.0", &Rows),
        ("rows@1.1", &Rows),
        ("bars-in-time@1.1", &Bars),
    ];
    let mut table = FormTable::new();
    for (form, drawn) in entries {
        let key = FormKey::parse(form).expect("the fixed forms are `name@x.y`");
        table.register(key, drawn).expect("each form stands once");
    }
    table
}

/// The text of the problem for a form `page` does not serve.
pub(crate) fn unknown_form_why() -> String {
    format!(
        "this module draws {FORM_CARDS} (and 1.3, 1.2, 1.1, 1.0 for reading), {FORM_ROWS} and {FORM_BARS}"
    )
}

/// The text of the problem for a form `watch` and `changes` do not serve.
pub(crate) fn unwatchable_form_why() -> String {
    format!(
        "this module lets you follow {FORM_CARDS} (and 1.3, 1.2, 1.1, 1.0) and {FORM_BARS}, not {FORM_ROWS}"
    )
}

/// The commands of a task: on a card or a task row, and the new one.
async fn task_offer(reading: &Reading) -> capnp::Result<Offer> {
    // what the provider supports, the same table `invoke` is held to
    let caps = reading.repo.capabilities();
    // a new card needs a board to sit on: with no board in the store only `board.create` is offered (at the boards)
    let mut on_set = may(&caps, &SET_COMMANDS);
    if reading.repo.boards().await.map_err(rpc_error)?.is_empty() {
        on_set.retain(|k| *k != "task.create");
    }
    Ok(Offer {
        on_record: may(&caps, &RECORD_COMMANDS),
        on_set,
    })
}

/// `cards-in-columns`: the cards of the boards.
struct Cards;

#[async_trait(?Send)]
impl Projection for Cards {
    async fn records(
        &self,
        reading: &Reading,
        scope: &str,
        skip: usize,
        limit: usize,
    ) -> capnp::Result<(usize, Vec<Row>)> {
        let cards = reading.cards(scope).await?;
        let mut rows = Vec::new();
        for card in cards.iter().skip(skip).take(limit) {
            rows.extend(reading.row(card).await?);
        }
        Ok((cards.len(), rows))
    }

    async fn offer(&self, reading: &Reading, _scope: &str) -> capnp::Result<Offer> {
        task_offer(reading).await
    }

    fn followed(&self) -> bool {
        true
    }
}

/// `rows@1.1.0`: the tasks, the boards or the lanes, as the scope says.
struct Rows;

#[async_trait(?Send)]
impl Projection for Rows {
    async fn records(
        &self,
        reading: &Reading,
        scope: &str,
        skip: usize,
        limit: usize,
    ) -> capnp::Result<(usize, Vec<Row>)> {
        reading.list_page(scope, skip, limit).await
    }

    async fn offer(&self, reading: &Reading, scope: &str) -> capnp::Result<Offer> {
        // the lanes are not cards: no command is offered at a lane record or at the list of lanes
        if let Some(axis) = scope.strip_prefix(LANES) {
            // only the columns are stored lanes: they take the commands of `lane_cmds.rs` (colour); the other axes are computed
            if !axis.starts_with("column") {
                return Ok(Offer::default());
            }
            let caps = reading.repo.capabilities();
            return Ok(Offer {
                on_record: may(&caps, &LANE_RECORD_COMMANDS),
                on_set: may(&caps, &LANE_SET_COMMANDS),
            });
        }
        if scope == BOARDS {
            // the boards: what may be done with a board, and the new one (the commands of `board_cmds.rs`)
            let caps = reading.repo.capabilities();
            return Ok(Offer {
                on_record: may(&caps, &BOARD_RECORD_COMMANDS),
                on_set: may(&caps, &BOARD_SET_COMMANDS),
            });
        }
        task_offer(reading).await
    }
}
