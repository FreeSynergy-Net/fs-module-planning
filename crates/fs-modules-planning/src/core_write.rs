//! The changing half of the planning module: a command, taking it back, and which command made a change.
//!
//! Pattern: Template Method (steps) - the `ModuleCore` steps of `PlanningCore` (`core.rs`); check -> change -> record -> report
//! stands once in `Guarded`.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use fs_kernel_interfaces::module::{
    Applied, ClearedRevert, Context, ModuleCore, Refusal, StepRef, Value, kinds,
};
use fs_kernel_interfaces::object::Stamped;
use fs_kernel_types::contract_name::CommandKey;
use fs_kernel_types::{CheckedName as _, Utc};

use crate::args::{Pairs, parse_expect, parse_step};
use crate::changes::{Reverted, UNKNOWN_CHANGE, command_made, revert_of, seen, seen_of_head};
use crate::commands::dispatch;
use crate::core::{PlanningCore, activity_id};
use crate::core_conv::{applied, clash, refusal_of};
use crate::write::{Ran, known, problem, to_problem};

fn pairs(args: &[Value]) -> Vec<(String, String)> {
    args.iter()
        .map(|v| (v.path.clone(), v.text.clone()))
        .collect()
}

impl ModuleCore for PlanningCore {
    async fn apply(&self, sent: &Stamped) -> Result<Applied, Refusal> {
        let (cx, c) = (sent.who(), sent.command().what.clone());
        let plain = |p: Box<fs_rpc::Problem>| refusal_of(&p);
        let expect = parse_expect(c.expect.as_ref().map_or("", |t| t.wire())).map_err(plain)?;
        let step = match &c.step {
            Some(s) => parse_step(&s.run, &s.step).map_err(plain)?,
            None => None,
        };
        known(&c.command).map_err(plain)?;
        let command = CommandKey::parse(&c.command)
            .map_err(|_| Refusal::saying(&kinds::BAD_ARGUMENTS, "not a command key"))?;
        let repo = self
            .backing
            .handle(cx, step.as_ref(), &c.canonical())?
            .for_command(&command);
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
