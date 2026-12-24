//! Task outcomes as data: the two percents, the facts an ending needs, readiness through the entries (CUT-tasks-views-sync T1-T3, T9, T10).

use fs_kernel_interfaces::module::{Actor, Caller, Context};
use fs_kernel_interfaces::object::{Command, Stamped};
use fs_kernel_interfaces::owner::fake::person;
use fs_kernel_types::CheckedName as _;
use fs_kernel_types::Utc;
use fs_kernel_types::contract_name::{CommandKey, KindName};
use fs_module_planning_tasks_core::model::{
    Completion, OutcomeFacts, OutcomeProblem, Reason, Relation, Station, Task, TaskOutcomes,
};
use fs_module_planning_tasks_core::plan::{Readiness, readiness_with};

fn stamp() -> Stamped {
    let who = Caller::Connection(fs_kernel_way::Caller::made_up("1000", None));
    let cx = Context::from_connection(
        who,
        Actor::Person,
        person("urn:uuid:018f3a52-7c1e-7b3a-9d4e-5a6b7c8d9e01"),
    );
    let command = Command::new(
        KindName::parse("Task").expect("kind"),
        "Update",
        &CommandKey::parse("task.edit").expect("key"),
    );
    command.stamped_by_connection(cx, Utc::from_millis(1_700_000_000_000))
}

fn facts() -> OutcomeFacts {
    OutcomeFacts {
        reason: Reason::parse("not needed"),
        place: Station::parse("review"),
    }
}

fn end(
    task: &mut Task,
    outcomes: &TaskOutcomes,
    name: &str,
    facts: &OutcomeFacts,
) -> Result<(), OutcomeProblem> {
    let outcome = outcomes.by_name(name).expect("a standard outcome");
    task.end(outcome, facts, &stamp()).map(|_| ())
}

#[test]
fn t1_nine_done_and_one_cancelled_is_90_and_100_percent() {
    let outcomes = TaskOutcomes::standard();
    let mut tasks: Vec<Task> = (0..10).map(|i| Task::new(format!("t{i}"))).collect();
    for t in &mut tasks[..9] {
        end(t, &outcomes, "done", &OutcomeFacts::default()).expect("done needs no facts");
    }
    end(&mut tasks[9], &outcomes, "cancelled", &facts()).expect("cancelled with facts");
    let c = Completion::of(&tasks, &outcomes);
    assert_eq!((c.complete_percent(), c.ended_percent()), (90, 100));
}

#[test]
fn t2_failing_without_reason_or_place_is_refused_and_leaves_the_task() {
    let outcomes = TaskOutcomes::standard();
    for name in ["failed", "cancelled", "skipped"] {
        let mut t = Task::new("x");
        let before = t.progress.clone();
        let no_reason = OutcomeFacts {
            reason: Reason::parse("  "),
            place: Station::parse("here"),
        };
        let no_place = OutcomeFacts {
            reason: Reason::parse("why"),
            place: None,
        };
        for bad in [OutcomeFacts::default(), no_reason, no_place] {
            assert!(
                matches!(
                    end(&mut t, &outcomes, name, &bad),
                    Err(OutcomeProblem::Missing { .. })
                ),
                "{name}"
            );
        }
        assert_eq!(t.progress, before);
        assert!(t.outcome_name().is_none());
    }
}

#[test]
fn t3_a_skipped_dependency_frees_the_next_task_a_failed_or_cancelled_one_does_not() {
    let outcomes = TaskOutcomes::standard();
    for (name, freed) in [
        ("skipped", true),
        ("done", true),
        ("failed", false),
        ("cancelled", false),
    ] {
        let mut first = Task::new("first");
        let next = Task::new("next");
        first.relate(&next.uid, Relation::FinishToStart);
        end(&mut first, &outcomes, name, &facts()).expect("ends");
        let state = readiness_with(&[first, next.clone()], &outcomes)
            .remove(&next.uid)
            .expect("judged");
        if freed {
            assert_eq!(state, Readiness::Ready, "{name}");
        } else {
            assert!(
                matches!(state, Readiness::DependencyCancelled(_)),
                "{name}: {state:?}"
            );
        }
    }
}

#[test]
fn skipped_is_written_as_progress_cancelled_with_the_outcome_member() {
    let outcomes = TaskOutcomes::standard();
    let mut t = Task::new("x");
    end(&mut t, &outcomes, "skipped", &facts()).expect("ends");
    assert_eq!(t.progress.as_deref(), Some("cancelled"));
    assert_eq!(t.outcome_name().as_deref(), Some("skipped"));
    assert_eq!(
        outcomes
            .of(&t)
            .map(fs_module_planning_tasks_core::model::TaskOutcome::frees_dependents),
        Some(true)
    );
    // an old task with only the word reads as the first outcome of that word
    let mut old = Task::new("old");
    old.progress = Some("cancelled".into());
    assert_eq!(
        outcomes
            .of(&old)
            .map(|o| o.name().as_str().to_owned())
            .as_deref(),
        Some("cancelled")
    );
}

#[test]
fn t9_a_new_entry_in_data_counts_without_a_code_change() {
    let data = format!(
        "{}\n[[outcome]]\nname = \"postponed\"\nword = \"needs-action\"\nends = true\ncompletes = false\nfrees_dependents = true\nneeds = [\"reason\"]\n",
        include_str!("../data/outcomes.toml")
    );
    let outcomes = TaskOutcomes::from_toml(&data).expect("sound data");
    let mut t = Task::new("later");
    let only_reason = OutcomeFacts {
        reason: Reason::parse("next sprint"),
        place: None,
    };
    end(&mut t, &outcomes, "postponed", &only_reason).expect("ends");
    let c = Completion::of(&[t], &outcomes);
    assert_eq!((c.complete_percent(), c.ended_percent()), (0, 100));
}

#[test]
fn damaged_or_doubled_data_is_refused() {
    assert!(TaskOutcomes::from_toml("[facts]\nmax_chars = 10\n[[outcome]]\nname = \"Bad Name\"\nword = \"completed\"\nends = true\ncompletes = true\nfrees_dependents = true\n").is_err());
    assert!(TaskOutcomes::from_toml("[facts]\nmax_chars = 10\n[[outcome]]\nname = \"x\"\nword = \"nonsense\"\nends = true\ncompletes = true\nfrees_dependents = true\n").is_err());
    let head = "[facts]\nmax_chars = 10\n";
    let one = "[[outcome]]\nname = \"x\"\nword = \"completed\"\nends = true\ncompletes = true\nfrees_dependents = true\n";
    assert!(TaskOutcomes::from_toml(&format!("{head}{one}{one}")).is_err());
}

#[test]
fn t10_who_comes_from_the_stamp_and_blocked_is_derived() {
    let outcomes = TaskOutcomes::standard();
    let mut t = Task::new("x");
    end(&mut t, &outcomes, "done", &OutcomeFacts::default()).expect("ends");
    let who = t
        .vendor("freesynergy.net:outcome")
        .and_then(|v| v.get("who"))
        .and_then(|v| v.as_str());
    assert!(who.is_some_and(|w| w.starts_with("urn:uuid:")), "{who:?}");
    let mut first = Task::new("first");
    let next = Task::new("next");
    first.relate(&next.uid, Relation::FinishToStart);
    let state = readiness_with(&[first.clone(), next.clone()], &outcomes)
        .remove(&next.uid)
        .expect("judged");
    assert!(matches!(state, Readiness::Blocked(_)));
    assert!(first.vendor("freesynergy.net:blocked").is_none());
    first.set_progress(None, "2026-12-15T00:00:00Z");
}

#[test]
fn a_reopened_task_is_not_ended_with_its_old_outcome() {
    let outcomes = TaskOutcomes::standard();
    let mut t = Task::new("x");
    end(&mut t, &outcomes, "failed", &facts()).expect("ends");
    assert!(outcomes.of(&t).is_some());
    t.set_progress(
        Some(fs_module_planning_tasks_core::model::Progress::parse("in-process").expect("word")),
        "2026-12-15T00:00:00Z",
    );
    assert!(
        outcomes.of(&t).is_none(),
        "the stored name no longer matches the progress word"
    );
    assert_eq!(Completion::of(&[t], &outcomes).ended_percent(), 0);
}

#[test]
fn a_blank_reason_or_station_is_no_value_and_a_given_one_is_trimmed() {
    assert!(Reason::parse("").is_none());
    assert!(Station::parse(" \t ").is_none());
    assert_eq!(Reason::parse("  why  ").expect("a reason").as_str(), "why");
    assert_eq!(
        Station::parse("review").expect("a station").as_str(),
        "review"
    );
}

#[test]
fn the_facts_are_bounded_by_the_data_and_a_missing_bound_is_refused() {
    let limits = TaskOutcomes::standard().fact_limits();
    assert_eq!(limits.max_chars, 1000, "the shipped bound is data");
    let ok = "r".repeat(limits.max_chars);
    let facts = limits.facts(&ok, " review ").expect("within the bound");
    assert_eq!(facts.get("where"), Some("review"));
    assert_eq!(
        limits
            .facts("  ", "")
            .expect("blank is no fact")
            .get("reason"),
        None
    );
    let long = "r".repeat(limits.max_chars + 1);
    for (reason, place, fact) in [
        (long.as_str(), "x", "reason"),
        ("x", long.as_str(), "where"),
    ] {
        match limits.facts(reason, place) {
            Err(OutcomeProblem::TooLong {
                fact: named,
                max_chars,
            }) => {
                assert_eq!((named.as_str(), max_chars), (fact, limits.max_chars));
            }
            other => panic!("{other:?}"),
        }
    }
    assert!(TaskOutcomes::from_toml("[[outcome]]\nname = \"x\"\nword = \"completed\"\nends = true\ncompletes = true\nfrees_dependents = true\n").is_err());
}

#[test]
fn a_fact_bound_of_zero_is_refused_at_load() {
    let zero = "[facts]\nmax_chars = 0\n[[outcome]]\nname = \"x\"\nword = \"completed\"\nends = true\ncompletes = true\nfrees_dependents = true\n";
    assert!(TaskOutcomes::from_toml(zero).is_err());
}
