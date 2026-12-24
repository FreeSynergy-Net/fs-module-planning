//! The suite `module_v1` (level 2) over `Guarded<PlanningCore>` in this process, the check that a command the provider cannot do is
//! refused before `apply`, and the scope of `follows` (`scope.rs`). The service (`Planning`) serves exactly this wrapper.
//!
//! Pattern: Template Method (`run_conformance` is the order of the rules; this file plugs the subject in, as `fs-rpc` `tests/guarded_g8.rs`
//! does for `FakeCore`). Counter-proof by Decorator: the same module with rules "everything is allowed" (a wrong Strategy).
#![cfg(unix)]
#![allow(clippy::unused_async_trait_impl, clippy::result_large_err)]

mod board_owner;
mod command_of;
#[path = "../common/mod.rs"]
mod common;
mod core_calls;
mod edit_expect;
mod fixture;
mod read_right;
mod scope;
mod step_reuse;

use std::cell::Cell;
use std::rc::Rc;

use capnp::capability::FromClientHook;
use common::suite::Planning;
use fixture::{FORM, World, world};
use fs_kernel_decision::{Decide, Ruling};
use fs_kernel_interfaces::Capabilities;
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_kernel_interfaces::module::{
    Actor, Allowed, Applied, Ask, Blob, Caller, ChangeFeed, ChangePage, ChangesQuery,
    ClearedRevert, Context, Declaration, Denied, FeedBreak, Follow, HiddenReason, Invocation,
    ModuleCore, ModuleRead, Page, PageQuery, Refusal, RightsRules, StepRef,
};
use fs_kernel_interfaces::object::{Command, Stamped};
pub(crate) use fs_kernel_interfaces::owner::fake::person;
use fs_kernel_module::conformance::run_conformance;
use fs_kernel_types::CheckedName as _;
use fs_kernel_types::Utc;
use fs_kernel_types::contract_name::{CommandKey, KindName};
use fs_kernel_way::Caller as Peer;
use fs_module_planning::{PlanningCore, PlanningRules};
use fs_rpc::{Guarded, PerConnection, Ports};
use tokio::task::LocalSet;

pub(crate) const OWNER: &str = "urn:uuid:018f3a52-7c1e-7b3a-9d4e-5a6b7c8d9e01";

/// The skips that are right by design (the same reasons as `tests/conformance.rs`): "11 forbidden" (no rights per person: nothing is
/// locked in planning), "L2-9 gone" (the contract has no redaction), "20 blob" (planning has no image field), "9 board." and "9 lane." (rule 9 asks the
/// FIRST form only; the commands of a board are offered at the board list `rows@1.1.0` scope `boards`, their arguments are held strict by `tests/strict.rs`), "W1-W10", "TC1-TC6", "23" (no filter, tree or kinds declared).
const ALLOWED_SKIPS: [&str; 11] = [
    // kit 0.6.17: no form of planning names its type yet
    "T source type",
    "11 forbidden",
    "L2-9 gone",
    "20 blob",
    "9 board.",
    "9 lane.",
    "W1-W10",
    "TC1-TC6",
    "23 function sets",
    // the function set narrowToAi is not declared by planning
    "NA1-NA5",
    // no command of planning is human only: no fixture for the people-only rows
    "HR",
];

fn ports() -> Ports {
    Ports::new(|_: &Peer| Actor::Person, |_: &Peer| Some(person(OWNER)))
}

fn open<M: ModuleCore>(g: &mut Guarded<M>) -> form_source::Client {
    FromClientHook::new(g.bootstrap(&Peer::made_up("1000", None)).hook)
}

/// Pattern: Strategy (the wrong variant of `RightsRules`) - says yes to everything.
struct AllowAll;

impl Decide<Ask<'_>> for AllowAll {
    type Yes = Allowed;
    type No = Denied;

    fn decide(&self, _: &Ask<'_>) -> Ruling<Allowed, Denied> {
        Ruling::Yes(Allowed::new())
    }
}

impl RightsRules for AllowAll {
    fn hidden(&self, _: &Context, _: &str, _: &str) -> Option<HiddenReason> {
        None
    }
}

/// Pattern: Decorator - the planning module, counting `apply`, with its own rules or with `AllowAll`.
struct Counting {
    inner: PlanningCore,
    lax: Option<AllowAll>,
    applied: Rc<Cell<u32>>,
}

impl ModuleRead for Counting {
    fn declared(&self) -> &Declaration {
        self.inner.declared()
    }
    fn level(&self) -> u32 {
        self.inner.level()
    }
    fn provider(&self) -> &str {
        self.inner.provider()
    }
    fn rules(&self) -> &dyn RightsRules {
        match &self.lax {
            Some(lax) => lax,
            None => self.inner.rules(),
        }
    }
    async fn page(&self, cx: &Context, q: PageQuery) -> Result<Page, Refusal> {
        self.inner.page(cx, q).await
    }
    async fn blob(&self, cx: &Context, r: &str, f: &str) -> Result<Blob, Refusal> {
        self.inner.blob(cx, r, f).await
    }
    async fn changes(&self, cx: &Context, q: ChangesQuery) -> Result<ChangePage, Refusal> {
        self.inner.changes(cx, q).await
    }
    fn feed(&self, sink: ChangeFeed) {
        self.inner.feed(sink);
    }
    fn on_feed_break(&self, sink: FeedBreak) {
        self.inner.on_feed_break(sink);
    }
    async fn resolve_scope(
        &self,
        cx: &Context,
        form: &str,
        scope: &str,
    ) -> Result<String, Refusal> {
        self.inner.resolve_scope(cx, form, scope).await
    }
    fn follows(&self, cx: &Context, form: &str, scope: &str) -> Result<Follow, Refusal> {
        self.inner.follows(cx, form, scope)
    }
}

impl ModuleCore for Counting {
    async fn apply(&self, sent: &Stamped) -> Result<Applied, Refusal> {
        self.applied.set(self.applied.get() + 1);
        self.inner.apply(sent).await
    }
    async fn revert(
        &self,
        cleared: ClearedRevert<'_>,
        s: StepRef,
        at: Utc,
    ) -> Result<Applied, Refusal> {
        self.inner.revert(cleared, s, at).await
    }
    async fn command_of(&self, cx: &Context, change: &str) -> Result<Option<String>, Refusal> {
        self.inner.command_of(cx, change).await
    }
}

/// The provider that cannot delete: every command but `task.delete`.
fn caps_without_delete() -> Capabilities {
    let mut caps = Capabilities::new("fs-tasks");
    for id in ["card.move", "task.create"] {
        caps.supported(id);
    }
    caps
}

#[tokio::test(flavor = "current_thread")]
async fn the_suite_of_module_v1_passes_over_guarded_planning_core() {
    LocalSet::new()
        .run_until(async {
            let w = world().await;
            let mut g = Guarded::new(PlanningCore::new(w.repo.clone()), ports());
            let fx = Planning {
                client: open(&mut g),
                other: open(&mut g),
                uids: w.uids.clone(),
            };
            let report = run_conformance(&fx).await;
            assert!(report.failures().is_empty(), "{:#?}", report.failures());
            assert!(
                report
                    .skipped()
                    .iter()
                    .all(|s| ALLOWED_SKIPS.iter().any(|a| s.as_str().starts_with(a))),
                "{:#?}",
                report.skipped()
            );
            assert!(report.checked() > 30, "{}", report.checked());
            eprintln!("skipped: {:#?}", report.skipped());
        })
        .await;
}

/// `task.delete` against a provider that cannot delete: 403 in the answer, `apply` never ran, the card is still there.
/// Returns whether that held (the counter-proof flips the rules and expects `false`).
async fn unsupported_is_refused_before_apply(lax: bool) -> bool {
    let w: World = world().await;
    let rules = PlanningRules::new(caps_without_delete());
    let applied = Rc::new(Cell::new(0));
    let core = Counting {
        inner: PlanningCore::with_rules(w.repo.clone(), rules),
        lax: lax.then_some(AllowAll),
        applied: applied.clone(),
    };
    let mut g = Guarded::new(core, ports());
    let client = open(&mut g);
    let a = common::invoke(&client, "task.delete", &w.uids[1], &[]).await;
    let still = common::page(&client, FORM, "work")
        .await
        .unwrap()
        .iter()
        .any(|r| r.0 == w.uids[1]);
    a.failed && a.kind == "form-source-forbidden" && applied.get() == 0 && still
}

#[tokio::test(flavor = "current_thread")]
async fn a_command_the_provider_cannot_do_is_403_and_apply_is_not_called() {
    LocalSet::new()
        .run_until(async { assert!(unsupported_is_refused_before_apply(false).await) })
        .await;
}

/// Counter-proof: with rules "everything is allowed" the same check fails (the ban comes from `PlanningRules`).
#[tokio::test(flavor = "current_thread")]
async fn counter_proof_rules_that_allow_everything_let_apply_run() {
    LocalSet::new()
        .run_until(async { assert!(!unsupported_is_refused_before_apply(true).await) })
        .await;
}

#[tokio::test(flavor = "current_thread")]
async fn the_page_offers_only_what_the_provider_supports() {
    LocalSet::new()
        .run_until(async {
            let w = world().await;
            let core =
                PlanningCore::with_rules(w.repo.clone(), PlanningRules::new(caps_without_delete()));
            let mut g = Guarded::new(core, ports());
            let (set, records) = common::may_of(&open(&mut g), FORM, "work").await;
            assert_eq!(set, ["task.create"]);
            assert!(
                records.iter().all(|(_, may)| may == &["card.move"]),
                "{records:?}"
            );
        })
        .await;
}

fn cx() -> Context {
    let who = Caller::Connection(fs_kernel_way::Caller::made_up("1000", None));
    Context::from_connection(who, Actor::Person, person(OWNER))
}

fn inv(command: &str, record: &str, args: &[(&str, &str)]) -> Invocation {
    let mut i = Invocation::default();
    i.command = command.into();
    i.record = (!record.is_empty()).then(|| record.to_owned());
    i.args = args
        .iter()
        .map(|(p, t)| fs_kernel_interfaces::module::Value::new(p, t))
        .collect();
    i
}

/// What the wrapper would hand the module for `what`, sent by `who`.
fn stamped(who: &Context, what: Invocation) -> Stamped {
    let mut command = Command::new(
        KindName::parse("Task").expect("a kind name"),
        "Update",
        &CommandKey::parse(&what.command).expect("a command key"),
    );
    command.what = what;
    command.stamped_by_connection(who.clone(), Utc::from_millis(0))
}
