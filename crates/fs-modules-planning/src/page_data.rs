//! What one page of a form is made of, before it is written to any wire: the rows, the total and what may be done.
//!
//! Pattern: Adapter (the board layout and the tasks of the core as rows by the field names of `catalog/forms.json`); the ONE
//! reading `PlanningCore::page` uses (the wire of `FormSource` is `Guarded`).

use crate::forms::{Reading, UNKNOWN_FORM, limit_of};
use crate::list::Row;
use crate::projection::{Offer, forms, unknown_form_why};
use crate::write::problem;

/// One page: the rows from `skip`, the total, the end of the window and what the provider supports (for a record, and for the set).
pub(crate) struct PageData {
    pub(crate) total: usize,
    pub(crate) rows: Vec<Row>,
    pub(crate) end: usize,
    pub(crate) on_record: Vec<&'static str>,
    pub(crate) on_set: Vec<&'static str>,
}

impl Reading {
    /// The page of `form` in `scope` from `skip`, at most `limit` records (0 = the most). A form this module does not draw is
    /// `unknown-form` 404.
    pub(crate) async fn page_data(
        &self,
        form: &str,
        scope: &str,
        skip: usize,
        limit: u32,
    ) -> capnp::Result<PageData> {
        let table = forms();
        let Some(drawn) = table.get(form) else {
            return Err(problem(UNKNOWN_FORM, unknown_form_why(), 404).into_error());
        };
        let limit = limit_of(limit);
        let (total, rows) = drawn.records(self, scope, skip, limit).await?;
        let Offer { on_record, on_set } = drawn.offer(self, scope).await?;
        Ok(PageData {
            total,
            rows,
            end: (skip + limit).min(total),
            on_record,
            on_set,
        })
    }
}
