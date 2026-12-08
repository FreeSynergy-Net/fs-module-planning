//! The planning module as a `ModuleCore` for `fs_rpc::Guarded`: reading, changing, taking back and following, and nothing else.
//!
//! Pattern: Template Method (steps) - this delivers only the steps; check -> change -> record -> report stands once in
//! `Guarded<PlanningCore>`. Adapter: the bodies read and write through the
//! values of `fs_interfaces::module` (`forms.rs`, `page_data.rs`, `changes.rs`, `commands.rs`). Rights are NOT asked here (`rules.rs`). Who writes: the actor is the IRI of the system id of the
//! connection (`cx.caller()`, the same text as `actor_of`), the origin is what the program said of itself (`cx.claimed()`), the owner is
//! the owner of the store (the repo says it); a module keeps no "current user".
//!
//! Served by `root.rs` as `Guarded<PlanningCore>`. `feed` needs the `LocalSet` of the program (it spawns a local task).

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use fs_interfaces::module::{
    Applied, Blob, ChangeFeed, ChangePage, ChangesQuery, ClearedRevert, Context, Declaration,
    FeedBreak, FeedLoss, Follow, ModuleCore, ModuleRead, Page, PageQuery, RecordView, Refusal,
    RightsRules, StepRef, Value,
};
use fs_interfaces::object::Stamped;
use fs_objects::{ActivityId, Origin};
use fs_rpc::Underway;
use fs_tasks_core::{TaskItems, TaskRepo};
use fs_types::Utc;
use tokio::task::JoinHandle;

use crate::args::{Pairs, parse_expect, parse_step};
use crate::backing::Backing;
use crate::changes::{Reverted, UNKNOWN_CHANGE, command_made, revert_of, seen, seen_of_head};
use crate::commands::dispatch;
use crate::core_conv::{applied, change_ref, clash, refusal_of, refusal_of_error};
use crate::declared;
use crate::feed::pump;
use crate::forms::{
    LEVEL, PROVIDER, Reading, UNKNOWN_FORM, limit_of, offset_of, serves, unwatchable_form_why,
};
use crate::rules::PlanningRules;
use crate::scope::scopes_of;
use crate::write::{Ran, known, problem, to_problem};

/// The planning module over one store.
pub struct PlanningCore {
    pub(crate) backing: Rc<Backing>,
    declared: Declaration,
    broke: RefCell<Option<Rc<FeedBreak>>>,
    feeds: RefCell<Vec<JoinHandle<()>>>,
}

impl PlanningCore {
    /// The module over `repo` (its owner is the owner of the store); the rules say what the provider of `repo` supports.
    #[must_use]
    pub fn new(repo: Arc<TaskRepo>) -> Self {
        let rules = PlanningRules::new(repo.capabilities()).with_owner(repo.owner().clone());
        Self::with_rules(repo, rules)
    }

    /// The module with other rules (a provider with fewer commands, or a test).
    #[must_use]
    pub fn with_rules(repo: Arc<TaskRepo>, rules: PlanningRules) -> Self {
        Self {
            backing: Rc::new(Backing::new(repo, rules)),
            declared: declared::of_the_form_door(),
            broke: RefCell::default(),
            feeds: RefCell::default(),
        }
    }

    /// The same module whose writes of several steps are handed to `underway`: the one of the start value, which the root waits
    /// for when the module ends. Without it the module has a registry of its own that nobody waits for (tests).
    ///
    /// # Panics
    /// Never in practice: the backing is shared only once the module is wrapped, and wrapping takes the module.
    #[must_use]
    pub fn finishing(mut self, underway: Underway) -> Self {
        Rc::get_mut(&mut self.backing)
            .expect("the backing is shared only once the module is wrapped")
            .underway = underway;
        self
    }

    /// The readers of the level 1 service over the handle of this connection (one body of reading, not two).
    fn source(&self, cx: &Context) -> Result<Reading, Refusal> {
        let origin = Origin::new(
            &cx.claimed().program,
            &cx.claimed().instance,
            &cx.claimed().device,
        );
        Ok(Reading {
            repo: Arc::new(self.backing.handle(cx, None, &[])?),
            origin,
        })
    }
}

impl Drop for PlanningCore {
    fn drop(&mut self) {
        for task in self.feeds.borrow().iter() {
            task.abort();
        }
    }
}

fn pairs(args: &[Value]) -> Vec<(String, String)> {
    args.iter()
        .map(|v| (v.path.clone(), v.text.clone()))
        .collect()
}

fn activity_id(change: &str) -> Option<ActivityId> {
    let id = uuid::Uuid::parse_str(change).ok()?;
    ActivityId::from_uuid(id).ok()
}

impl ModuleRead for PlanningCore {
    fn level(&self) -> u32 {
        LEVEL
    }

    fn provider(&self) -> &str {
        PROVIDER
    }

    fn declared(&self) -> &Declaration {
        &self.declared
    }

    fn rules(&self) -> &dyn RightsRules {
        &self.backing.rules
    }

    async fn page(&self, cx: &Context, q: PageQuery) -> Result<Page, Refusal> {
        let me = self.source(cx)?;
        let skip = offset_of(q.cursor.as_bytes()).map_err(|e| refusal_of_error(&e))?;
        let data = me
            .page_data(&q.form, &q.scope, skip, q.limit)
            .await
            .map_err(|e| refusal_of_error(&e))?;
        let mut page = Page::default();
        page.records = data
            .rows
            .iter()
            .map(|row| {
                let mut view = RecordView::default();
                view.id.clone_from(&row[0].1);
                view.may = data.on_record.iter().map(|c| (*c).to_owned()).collect();
                view.values = row[1..].iter().map(|(p, t)| Value::new(p, t)).collect();
                view
            })
            .collect();
        page.total = Some(data.total as u64);
        page.may = data.on_set.iter().map(|c| (*c).to_owned()).collect();
        if data.end < data.total {
            page.next = data.end.to_string();
        }
        Ok(page)
    }

    async fn blob(&self, _cx: &Context, _record: &str, _field: &str) -> Result<Blob, Refusal> {
        Err(refusal_of(&problem(
            "form-source-unsupported",
            "this module has no image or file field",
            501,
        )))
    }

    async fn changes(&self, cx: &Context, q: ChangesQuery) -> Result<ChangePage, Refusal> {
        let me = self.source(cx)?;
        let skip = offset_of(q.cursor.as_bytes()).map_err(|e| refusal_of_error(&e))?;
        let (list, more) = me
            .changes_page(&q.scope, &q.run, skip, limit_of(q.limit))
            .await
            .map_err(|e| refusal_of_error(&e))?;
        let mut page = ChangePage::default();
        for a in &list {
            let mut change = change_ref(a, &seen(&me.repo, a).await);
            if !q.scope.is_empty() {
                // the scope of the query is the board id `resolve_scope` gave: `Follow::in_scope` asks `scopes` of every change
                change = change.in_scopes(scopes_of(&me.repo, a).await);
            }
            page.changes.push(change);
        }
        if more {
            page.next = (skip + list.len()).to_string();
        }
        Ok(page)
    }

    /// # Panics
    /// Outside a `LocalSet`: the pump of the store is a local task (`tokio::task::spawn_local`). `Guarded::new` calls this, so build the
    /// wrapper inside the `LocalSet` of the program.
    fn feed(&self, sink: ChangeFeed) {
        // the wrapper registered `on_feed_break` before `feed` (the contract)
        let broke = self.broke.borrow().clone();
        let lost = move |loss: FeedLoss| {
            if let Some(b) = &broke {
                b(loss);
            }
        };
        let Ok(rx) = self.backing.repo.subscribe_changes() else {
            lost(FeedLoss::Closed);
            return;
        };
        let task = pump(self.backing.repo.clone(), rx, sink, lost);
        self.feeds.borrow_mut().push(task);
    }

    fn on_feed_break(&self, sink: FeedBreak) {
        *self.broke.borrow_mut() = Some(Rc::new(sink));
    }

    /// Pattern: Repository (lookup by key); the id or the name of a board becomes the id of the board, so a subscription survives a rename.
    async fn resolve_scope(
        &self,
        cx: &Context,
        _form: &str,
        scope: &str,
    ) -> Result<String, Refusal> {
        if scope.is_empty() {
            return Ok(String::new());
        }
        let board = self
            .source(cx)?
            .board_of(scope)
            .await
            .map_err(|e| refusal_of_error(&e))?;
        // 404 for a name that is no board (and 409 for a name two boards have, `board_named`): never passed through
        board
            .map(|b| b.0.to_string())
            .ok_or_else(|| Refusal::unknown_scope("no such scope"))
    }

    fn follows(&self, _cx: &Context, form: &str, scope: &str) -> Result<Follow, Refusal> {
        if !form.is_empty() && !serves(form) {
            return Err(refusal_of(&problem(
                UNKNOWN_FORM,
                unwatchable_form_why(),
                404,
            )));
        }
        // `scope` is the id `resolve_scope` returned (empty = all)
        Ok(Follow::in_scope(scope))
    }
}

impl ModuleCore for PlanningCore {
    async fn apply(&self, sent: &Stamped) -> Result<Applied, Refusal> {
        let (cx, c) = (sent.who(), sent.command().what.clone());
        let plain = |p: Box<fs_rpc::Problem>| refusal_of(&p);
        let expect = parse_expect(c.expect.as_deref().unwrap_or("")).map_err(plain)?;
        let step = match &c.step {
            Some(s) => parse_step(&s.run, &s.step).map_err(plain)?,
            None => None,
        };
        known(&c.command).map_err(plain)?;
        let repo = self
            .backing
            .handle(cx, step.as_ref(), &c.canonical())?
            .for_command(&c.command);
        let args = pairs(&c.args);
        let args: &Pairs = &args;
        let record = c.record.unwrap_or_default();
        match dispatch(
            &repo,
            &self.backing.underway,
            &c.command,
            record,
            args,
            expect,
        )
        .await
        {
            Ok(Ran::Done(done)) => {
                let head = seen_of_head(&repo, done.head.as_deref()).await;
                Ok(applied(&done, &head))
            }
            Ok(Ran::Clash(by, paths)) => Err(clash(&by, &seen(&repo, &by).await, &paths)),
            Err(why) => Err(plain(why)),
        }
    }

    async fn revert(
        &self,
        cleared: ClearedRevert<'_>,
        step: StepRef,
        _at: Utc,
    ) -> Result<Applied, Refusal> {
        let (cx, change) = (cleared.cx(), cleared.change());
        let unknown = || refusal_of(&problem(UNKNOWN_CHANGE, "no such change", 404));
        let id = activity_id(change).ok_or_else(unknown)?;
        let step = parse_step(&step.run, &step.step).map_err(|p| refusal_of(&p))?;
        // the store fingerprints a revert itself (it knows the whole request: the change); the bytes here only name it
        let repo = self.backing.handle(cx, step.as_ref(), change.as_bytes())?;
        match revert_of(&repo, id).await {
            Reverted::Done(made) => {
                let head = seen_of_head(&repo, made.head.as_deref()).await;
                Ok(applied(&made, &head))
            }
            Reverted::Clash(by, paths) => Err(clash(&by, &seen(&repo, &by).await, &paths)),
            Reverted::Failed(why) => Err(refusal_of(&why)),
        }
    }

    /// A connection reads every record and every change of this store (`rules.rs`), so only a sender that is no connection gets
    /// nothing; a text that is no change id and a change without a noted command are `None` like an unknown one.
    async fn command_of(&self, cx: &Context, change: &str) -> Result<Option<String>, Refusal> {
        let (Ok(me), Some(id)) = (self.source(cx), activity_id(change)) else {
            return Ok(None);
        };
        command_made(&me.repo, id)
            .await
            .map_err(|e| refusal_of(&to_problem(e)))
    }
}
