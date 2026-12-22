//! From tasks to a plan: starts, durations, ties, the critical path and what cannot be placed.

use chrono::{Duration, TimeZone, Utc};
use fs_module_planning_tasks_core::plan::{Doubt, plan_of};
use fs_module_planning_tasks_core::{Relation, Task};

fn task(uid: &str, start: Option<&str>, duration: Option<&str>) -> Task {
    let mut t = Task::new(uid);
    t.uid = uid.into();
    t.start = start.map(str::to_owned);
    t.time_zone = start.map(|_| "Etc/UTC".to_owned());
    t.estimated_duration = duration.map(str::to_owned);
    t
}

#[test]
fn tasks_become_a_plan_with_a_critical_path_and_unplaced_ones() {
    let mut a = task("a", Some("2026-01-05T00:00:00"), Some("P2D"));
    let b = task("b", None, Some("P5D"));
    let c = task("c", None, Some("P1D"));
    let lone = task("lone", None, Some("P1D"));
    a.relate("b", Relation::FinishToStart);
    a.relate("c", Relation::FinishToStart);
    let plan = plan_of(&[a, b, c, lone], None).expect("plan");
    let start = Utc
        .with_ymd_and_hms(2026, 1, 5, 0, 0, 0)
        .single()
        .expect("date");
    let b_planned = plan
        .planned
        .iter()
        .find(|p| p.uid == "b")
        .expect("b placed");
    assert_eq!(b_planned.start, start + Duration::days(2));
    assert_eq!(b_planned.end, start + Duration::days(7));
    assert!(plan.critical.has_task("b"));
    assert!(!plan.critical.has_task("c"), "the short branch has slack");
    assert_eq!(plan.unplaced, ["lone"]);
}

#[test]
fn a_task_with_no_duration_is_a_milestone_and_a_cycle_is_refused() {
    let mut a = task("a", Some("2026-01-05T00:00:00"), None);
    let mut b = task("b", None, Some("P1D"));
    let plan = plan_of(&[a.clone(), b.clone()], None).expect("plan");
    assert_eq!(plan.planned[0].end, plan.planned[0].start);
    a.relate("b", Relation::FinishToStart);
    b.relate("a", Relation::FinishToStart);
    assert!(plan_of(&[a, b], None).is_err());
}

#[test]
fn nothing_is_zeroed_or_dropped_silently() {
    let no_duration = task("n", Some("2026-01-05T00:00:00"), None);
    let bad_duration = task("d", Some("2026-01-05T00:00:00"), Some("two days"));
    let mut bad_zone = task("z", Some("2026-01-05T00:00:00"), Some("P1D"));
    bad_zone.time_zone = Some("Nowhere/Land".into());
    let bad_start = task("s", Some("yesterday"), Some("P1D"));
    let mut floating = task("f", Some("2026-01-05T00:00:00"), Some("P1D"));
    floating.time_zone = None;
    let fine = task("ok", Some("2026-01-05T00:00:00"), Some("P1D"));
    let plan = plan_of(
        &[
            no_duration,
            bad_duration,
            bad_zone,
            bad_start,
            floating,
            fine,
        ],
        None,
    )
    .expect("plan");
    assert_eq!(
        plan.doubts,
        [
            ("n".into(), Doubt::NoDuration),
            ("d".into(), Doubt::UnreadableDuration),
            ("z".into(), Doubt::UnreadableZone),
            ("s".into(), Doubt::UnreadableStart),
            ("f".into(), Doubt::FloatingStart),
        ]
    );
    // the doubtful starts are not placed, and they are named as unplaced too
    assert_eq!(plan.unplaced, ["f", "s", "z"]);
}
