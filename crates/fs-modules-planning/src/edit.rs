//! `task.edit`, the fourth write command of `FormSource.invoke` (split from `write.rs`).
//!
//! Pattern: Command (one function over the core) + Optimistic Lock (the task is written with the revision it was read with).

use fs_module_planning_tasks_core::model::{Assignee, Progress};
use fs_module_planning_tasks_core::{Revision, TaskItems, TaskRepo};
use fs_rpc::Underway;

use crate::args::{Pairs, check_uid, text_args};
use crate::write::{
    BAD_ARGS, Done, Failure, INTERNAL, REJECTED, Ran, UNSUPPORTED, boxed, task_of, to_problem,
};

/// The arguments `task.edit` takes.
pub const EDIT_ARGS: [&str; 6] = [
    "title",
    "description",
    "due",
    "priority",
    PEOPLE,
    "progress",
];
/// The one argument that repeats (`repeats` in the catalog): one value per person in charge.
const PEOPLE: &str = "assignee";

/// The values of [`PEOPLE`] as the people to be in charge: none given = `None` (stays as it is), one empty value = nobody.
fn people_of(values: &[&str]) -> Result<Option<Vec<Assignee>>, Failure> {
    match values {
        [] => Ok(None),
        [only] if only.trim().is_empty() => Ok(Some(Vec::new())),
        many => many
            .iter()
            .map(|v| {
                Assignee::parse(v).map_err(|why| boxed(REJECTED, format!("`{PEOPLE}`: {why}"), 422))
            })
            .collect::<Result<_, _>>()
            .map(Some),
    }
}

/// `task.edit`: change the fields of the task `uid` that are given (`title`, `description`, `due`, `priority`, `assignee`, `progress`), the others stay.
/// `progress` = `completed` marks it done, `needs-action` takes that back. The
/// values of `assignee` (one argument per person, IRIs) replace who is in charge. An
/// empty `description`, `due`, `priority`, `assignee` or `progress` removes it; a `title` cannot be empty. `due` and `priority` are judged by the core as for any
/// task (a local date-time, a whole number 0 to 9), a wrong value is `rejected` and nothing is written. The card stays where it is.
/// No compare-and-set on the `rev` yet: an `expect` is refused (never silently dropped).
pub(crate) async fn edit_task(
    underway: &Underway,
    repo: &TaskRepo,
    uid: &str,
    args: &Pairs,
    expect: Option<u64>,
) -> Result<Ran, Failure> {
    let (people, single): (Vec<_>, Vec<_>) =
        args.iter().cloned().partition(|(path, _)| path == PEOPLE);
    let mut got = text_args(&single, &EDIT_ARGS)?;
    check_uid(uid)?;
    if got.is_empty() && people.is_empty() {
        let why = format!("no field to change (allowed: {})", EDIT_ARGS.join(", "));
        return Err(boxed(BAD_ARGS, why, 400));
    }
    if expect.is_some() {
        let why = "task.edit has no compare-and-set on the rev yet: `expect` is not taken";
        return Err(boxed(UNSUPPORTED, why, 501));
    }
    let values: Vec<&str> = people.iter().map(|(_, v)| v.as_str()).collect();
    let people = people_of(&values)?;
    let entry = task_of(repo, uid).await?;
    let mut task = entry.task.clone();
    // an empty text removes an optional field; the title is never removed
    let some = |text: String| Some(text).filter(|t| !t.trim().is_empty());
    if let Some(title) = got.remove("title") {
        match some(title) {
            Some(t) => task.title = Some(t.trim().to_owned()),
            None => return Err(boxed(BAD_ARGS, "`title` is empty", 400)),
        }
    }
    if let Some(text) = got.remove("description") {
        task.description = some(text);
    }
    if let Some(text) = got.remove("due") {
        task.due = some(text).map(|t| t.trim().to_owned());
    }
    if let Some(text) = got.remove("priority") {
        task.priority =
            match some(text) {
                None => None,
                Some(t) => Some(t.trim().parse::<i32>().map_err(|_| {
                    boxed(BAD_ARGS, "`priority` is a whole number from 0 to 9", 400)
                })?),
            };
    }
    if let Some(people) = people {
        task.set_assignees(&people);
    }
    if let Some(text) = got.remove("progress") {
        let word = some(text);
        let progress = match word.as_deref().map(str::trim) {
            None => None,
            Some(w) => Some(Progress::parse(w).ok_or_else(|| {
                boxed(REJECTED, format!("`progress`: {w:?} is no progress"), 422)
            })?),
        };
        let now = jiff::Timestamp::now().strftime("%Y-%m-%dT%H:%M:%SZ");
        task.set_progress(progress, &now.to_string());
    }
    // written with the revision that was read: a change by someone else in between is a conflict (409), never a lost update
    let (repo, id, read) = (repo.clone(), entry.id, Revision::of(&entry));
    underway
        .run_to_end(async move { repo.edit_checked(id, read, task).await })
        .await
        .map_err(|e| boxed(INTERNAL, e.to_string(), 500))?
        .map_err(to_problem)?;
    Ok(Ran::Done(Done {
        record: uid.to_owned(),
        text: "task-edited",
        head: None,
    }))
}
