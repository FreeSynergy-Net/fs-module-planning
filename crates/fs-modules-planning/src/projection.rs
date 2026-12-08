//! The forms this module draws, each as one object: which keys it answers to, its records and what may be done there.
//!
//! Pattern: Strategy + Registry - [`DRAWN`] is the one list; a new form is a new object in it, `page_data` and `follows` do not change.

use async_trait::async_trait;
use fs_interfaces::forms::parse_key;
use fs_tasks_core::{Boards as _, TaskItems as _};

use crate::bars::Bars;
use crate::board_cmds::{BOARD_RECORD_COMMANDS, BOARD_SET_COMMANDS};
use crate::board_rows::BOARDS;
use crate::errors::rpc_error;
use crate::forms::{FORM_BARS, FORM_CARDS, FORM_NAME, FORM_ROWS, Reading};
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
    /// Whether `key` (`name@x.y` or `name@x.y.z`, the patch does not count) names this form.
    fn serves(&self, key: &str) -> bool;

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

/// Every form of the module.
pub(crate) const DRAWN: [&dyn Projection; 3] = [&Cards, &Rows, &Bars];

/// The object that draws `key`, if the module does.
pub(crate) fn drawing(key: &str) -> Option<&'static dyn Projection> {
    DRAWN.into_iter().find(|p| p.serves(key))
}

/// Whether `key` is `name`, major 1, with one of `minors`.
pub(crate) fn is_key(key: &str, name: &str, minors: &[u64]) -> bool {
    parse_key(key).is_some_and(|(n, v)| n == name && v.major == 1 && minors.contains(&v.minor))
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
    fn serves(&self, key: &str) -> bool {
        is_key(key, FORM_NAME, &[0, 1, 2, 3, 4])
    }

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

/// `rows@1.0.0`: the tasks, the boards or the lanes, as the scope says.
struct Rows;

#[async_trait(?Send)]
impl Projection for Rows {
    fn serves(&self, key: &str) -> bool {
        is_key(key, "rows", &[0])
    }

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
        if scope.starts_with(LANES) {
            return Ok(Offer::default());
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
