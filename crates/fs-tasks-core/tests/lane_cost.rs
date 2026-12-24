//! The cost fields of a lane (`multiplier`, `value`, `time`) and the rollup over its tasks.
//!
//! Pattern: Contract test (the rows of CUT-lane-object-color-2026-12-23, pure over `Column` and `LaneRollup`).

use std::collections::BTreeMap;

use fs_kernel_types::{BasicValue, Measure};
use fs_module_planning_tasks_core::model::{Board, Column, LaneCostField, LaneRollup};

fn measure(text: &str) -> Measure {
    Measure::parse(text).unwrap()
}

fn members(m: &[&str]) -> Vec<String> {
    m.iter().map(|s| (*s).to_owned()).collect()
}

fn seconds(e: &[(&str, Option<i64>)]) -> BTreeMap<String, Option<i64>> {
    e.iter().map(|(k, v)| ((*k).to_owned(), *v)).collect()
}

#[test]
fn the_three_fields_have_their_names_and_round_trip_as_canonical_text() {
    for (word, field) in [
        ("multiplier", LaneCostField::Multiplier),
        ("value", LaneCostField::Value),
        ("time", LaneCostField::Time),
    ] {
        assert_eq!(LaneCostField::parse(word), Some(field));
        assert_eq!(field.name(), word);
    }
    assert_eq!(LaneCostField::parse("cost"), None);
    let mut c = Column::new("a", "A", &[]);
    for f in LaneCostField::ALL {
        assert_eq!(c.measure(f), None, "no value: none");
    }
    c.set_measure(LaneCostField::Multiplier, Some(&measure("1.50 ucum:1")));
    c.set_measure(LaneCostField::Value, Some(&measure("40 iso4217:EUR")));
    c.set_measure(LaneCostField::Time, Some(&measure("2 ucum:h")));
    let again: Column = serde_json::from_value(serde_json::to_value(&c).unwrap()).unwrap();
    assert_eq!(
        again.measure_text(LaneCostField::Multiplier),
        Some("1.50 ucum:1".to_owned())
    );
    assert_eq!(
        again.measure(LaneCostField::Value),
        Some(measure("40 iso4217:EUR"))
    );
    assert_eq!(
        again.measure(LaneCostField::Time),
        Some(measure("2 ucum:h"))
    );
    c.set_measure(LaneCostField::Time, None);
    assert_eq!(c.measure(LaneCostField::Time), None);
    assert_eq!(
        c.measure(LaneCostField::Value),
        Some(measure("40 iso4217:EUR")),
        "only that field"
    );
}

#[test]
fn a_stored_measure_that_is_not_canonical_or_not_a_measure_is_a_problem() {
    let mut b = Board::standard("w");
    assert_eq!(b.problem(), None);
    b.columns[0].set_measure(LaneCostField::Multiplier, Some(&measure("1.5 ucum:1")));
    assert_eq!(b.problem(), None);
    b.columns[0].multiplier = Some(fs_module_planning_tasks_core::model::MeasureText {
        value: "+1.5".into(),
        unit: "ucum:1".into(),
    });
    assert!(b.problem().is_some(), "not canonical");
    b.columns[0].multiplier = Some(fs_module_planning_tasks_core::model::MeasureText {
        value: "lots".into(),
        unit: "ucum:1".into(),
    });
    assert!(b.problem().is_some(), "not a number");
}

#[test]
fn the_rollup_sums_the_estimates_and_multiplies_exactly() {
    let m = members(&["a", "b"]);
    let s = seconds(&[("a", Some(3600)), ("b", Some(5400))]);
    let got = LaneRollup::of(&m, &s, Some(&measure("1.5 ucum:1")));
    assert_eq!(got.total, Some(measure("13500 ucum:s")));
    assert_eq!(got.note, None);
    let plain = LaneRollup::of(&m, &s, None);
    assert_eq!(
        plain.total,
        Some(measure("9000 ucum:s")),
        "no multiplier is exactly 1"
    );
    let third = LaneRollup::of(
        &members(&["a"]),
        &seconds(&[("a", Some(1))]),
        Some(&measure("0.333 ucum:1")),
    );
    assert_eq!(
        third.total,
        Some(measure("0.333 ucum:s")),
        "exact decimals, no float"
    );
}

#[test]
fn an_empty_lane_is_zero_and_a_task_without_estimate_is_said_never_a_silent_zero() {
    let none = LaneRollup::of(&[], &seconds(&[]), None);
    assert_eq!(none.total, Some(measure("0 ucum:s")));
    assert_eq!(none.note, None);
    let m = members(&["a", "b", "c"]);
    let partly = LaneRollup::of(&m, &seconds(&[("a", Some(60)), ("b", None)]), None);
    assert_eq!(partly.total, Some(measure("60 ucum:s")));
    assert_eq!(
        partly.note.as_deref(),
        Some("2 task(s) without an estimate are not in the total")
    );
    let nothing = LaneRollup::of(&m, &seconds(&[]), None);
    assert_eq!(nothing.total, None, "nothing to plan is not zero");
    assert!(
        nothing
            .note
            .as_deref()
            .is_some_and(|n| n.contains("3 task(s) without an estimate"))
    );
}

#[test]
fn a_rate_as_multiplier_is_unplannable_here_and_says_so() {
    let m = members(&["a"]);
    let s = seconds(&[("a", Some(3600))]);
    let got = LaneRollup::of(&m, &s, Some(&measure("40 iso4217:EUR")));
    assert_eq!(got.total, None);
    assert!(
        got.note
            .as_deref()
            .is_some_and(|n| n.contains("iso4217:EUR") && n.contains("not built")),
        "{got:?}"
    );
}
