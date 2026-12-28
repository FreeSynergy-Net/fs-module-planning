//! The plan of a set of tasks and its chart: placed and unplaced tasks, doubts, milestones, bars, links.
//!
//! Pattern: Table of rows.

mod common;

use common::{at, hours, item, row};
use fs_plannings::{Chart, Doubt, Entry, Label, Mark, Relation, ScheduleError, chart_of, plan_of};

fn entry(uid: &str, long: i64, fixed: Option<i64>) -> Entry {
    Entry {
        item: item(uid, long, fixed),
        doubts: Vec::new(),
    }
}

fn label(uid: &str, progress: u8) -> Label {
    Label {
        uid: uid.into(),
        text: format!("task {uid}"),
        progress,
    }
}

#[test]
fn a_plan_places_what_has_an_anchor_and_lists_the_rest_sorted() {
    let entries = [
        entry("z", 1, None),
        entry("a", 2, Some(0)),
        entry("b", 1, None),
    ];
    let rows = [row("a", "b", Relation::FinishToStart)];
    let plan = plan_of(&entries, &rows).unwrap();
    assert_eq!(plan.planned.len(), 2);
    assert_eq!(plan.unplaced, ["z"]);
    assert!(plan.critical.has_task("b"));
}

#[test]
fn a_cycle_is_a_schedule_error_and_a_doubt_is_kept_with_its_task() {
    let rows = [
        row("a", "b", Relation::FinishToStart),
        row("b", "a", Relation::FinishToStart),
    ];
    let entries = [entry("a", 1, Some(0)), entry("b", 1, None)];
    assert_eq!(
        plan_of(&entries, &rows),
        Err(ScheduleError::Cycle(vec!["a".into(), "b".into()]))
    );
    let mut doubtful = entry("c", 0, None);
    doubtful.doubts = vec![Doubt::NoDuration, Doubt::FloatingStart];
    let plan = plan_of(&[doubtful], &[]).unwrap();
    assert_eq!(
        plan.doubts,
        [
            ("c".to_string(), Doubt::NoDuration),
            ("c".to_string(), Doubt::FloatingStart)
        ]
    );
    assert_eq!(Doubt::FloatingStart.word(), "floating-start");
}

#[test]
fn a_chart_has_one_mark_per_row_and_the_first_doubt_wins() {
    let mut doubtful = entry("d", 1, Some(0));
    doubtful.doubts = vec![Doubt::UnreadableDuration];
    let entries = [
        entry("a", 2, Some(0)),
        entry("m", 0, None),
        entry("u", 1, None),
        doubtful,
    ];
    let rows = [
        row("a", "m", Relation::FinishToStart),
        row("a", "outside", Relation::FinishToStart),
    ];
    let plan = plan_of(&entries, &rows).unwrap();
    let labels = [label("a", 40), label("m", 0), label("u", 0), label("d", 0)];
    let chart = chart_of(&plan, &labels, &rows);
    assert_eq!(chart.span, Some((at(0), at(2))));
    assert_eq!(
        chart.rows[0].mark,
        Mark::Bar {
            start: at(0),
            end: at(2),
            slack: hours(0),
            progress: 40,
            critical: true
        }
    );
    assert_eq!(
        chart.rows[1].mark,
        Mark::Milestone {
            at: at(2),
            critical: true
        }
    );
    assert_eq!(chart.rows[2].mark, Mark::Unplaced);
    assert_eq!(chart.rows[3].mark, Mark::Doubt(Doubt::UnreadableDuration));
    assert_eq!(chart.rows[0].text, "task a");
    // a link whose end is not a row of the chart is left out; the one that is stays and is critical
    assert_eq!(chart.links.len(), 1);
    assert_eq!(
        (chart.links[0].from.as_str(), chart.links[0].to.as_str()),
        ("a", "m")
    );
    assert!(chart.links[0].critical);
}

#[test]
fn an_empty_plan_gives_an_empty_chart() {
    let plan = plan_of(&[], &[]).unwrap();
    assert_eq!(chart_of(&plan, &[], &[]), Chart::default());
}
