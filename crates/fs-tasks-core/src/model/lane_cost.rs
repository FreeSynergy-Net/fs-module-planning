//! The cost fields of a lane (`multiplier`, `value`, `time`, each one `fs_kernel_types::Measure`, stored) and the rollup (computed, never stored).
//!
//! Pattern: Value object (parse once at the edge: the typed `<number> <unit>` becomes a `Measure`, only its canonical parts are stored) +
//! pure functions. The rollup is the sum of the estimates (`estimatedDuration`, exact seconds) of the lane's tasks (subtasks included)
//! times the lane multiplier; a missing multiplier is exactly 1. What it cannot plan it SAYS (`note`): a task without an estimate, a
//! multiplier that is a rate (the calculator for rates, LN-7, is not built), a count that met a cycle; it is never a silent zero.
//! Parent and subtask estimates are ADDED (each task once): a parent whose estimate already includes its subtasks is counted twice, and nothing here
//! guesses which was meant. The share and the actor multiplier of the cut are not here (LN-5/LN-6).

use std::collections::BTreeMap;

use fs_kernel_types::{BasicValue, Decimal, Measure, UnitRef};
use serde::{Deserialize, Serialize};

use super::Column;

/// A measure as stored: the two text parts of `Measure::to_parts`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MeasureText {
    /// The number (`"1.5"`), exact.
    pub value: String,
    /// The unit (`"ucum:1"`).
    pub unit: String,
}

/// Which cost field of a lane: a closed set of three, named in one place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaneCostField {
    /// The factor (or rate) the lane multiplies the work in it with.
    Multiplier,
    /// The value per element of the lane.
    Value,
    /// The time per element of the lane.
    Time,
}

impl LaneCostField {
    /// The three fields.
    pub const ALL: [Self; 3] = [Self::Multiplier, Self::Value, Self::Time];

    /// The field name of the lane record.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Multiplier => "multiplier",
            Self::Value => "value",
            Self::Time => "time",
        }
    }

    /// The field of this name.
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.name() == word)
    }
}

impl Column {
    fn slot(&self, field: LaneCostField) -> Option<&MeasureText> {
        match field {
            LaneCostField::Multiplier => self.multiplier.as_ref(),
            LaneCostField::Value => self.value.as_ref(),
            LaneCostField::Time => self.time.as_ref(),
        }
    }

    /// The measure of `field`, if the lane has one and the stored parts are a measure.
    #[must_use]
    pub fn measure(&self, field: LaneCostField) -> Option<Measure> {
        let stored = self.slot(field)?;
        Measure::from_parts(&stored.value, &stored.unit).ok()
    }

    /// Give the lane `measure` as `field` (stored as its canonical parts) or none.
    pub fn set_measure(&mut self, field: LaneCostField, measure: Option<&Measure>) {
        let stored = measure.map(|m| {
            let (value, unit) = m.to_parts();
            MeasureText { value, unit }
        });
        match field {
            LaneCostField::Multiplier => self.multiplier = stored,
            LaneCostField::Value => self.value = stored,
            LaneCostField::Time => self.time = stored,
        }
    }

    /// The canonical text of `field` (`1.5 ucum:1`) for the record.
    #[must_use]
    pub fn measure_text(&self, field: LaneCostField) -> Option<String> {
        self.measure(field).map(|m| m.canonical())
    }

    /// What is wrong with a stored measure, if anything: it must be the canonical parts of a measure.
    pub(super) fn measure_problem(&self) -> Option<String> {
        LaneCostField::ALL.into_iter().find_map(|f| {
            let stored = self.slot(f)?;
            let canonical = Measure::from_parts(&stored.value, &stored.unit)
                .ok()
                .map(|m| m.to_parts());
            (canonical.as_ref() != Some(&(stored.value.clone(), stored.unit.clone()))).then(|| {
                format!(
                    "column {:?}: {} is not a measure in canonical form",
                    self.id,
                    f.name()
                )
            })
        })
    }
}

/// The unit of the rollup: seconds, exact.
const SECONDS: &str = "ucum:s";
/// The unit of a plain factor.
const FACTOR: &str = "ucum:1";

/// The planned time of a lane and what could not be planned.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LaneRollup {
    /// The total, in seconds (`<n> ucum:s`), when something could be planned; none when nothing could.
    pub total: Option<Measure>,
    /// Why the total is partial or missing; none when everything was planned.
    pub note: Option<String>,
}

impl LaneRollup {
    /// The rollup of `members` (task uids, subtasks included): `seconds` has the estimate of every task that was read (none = no
    /// estimate), `multiplier` is the lane's (none = exactly 1).
    #[must_use]
    pub fn of(
        members: &[String],
        seconds: &BTreeMap<String, Option<i64>>,
        multiplier: Option<&Measure>,
    ) -> Self {
        let Ok(seconds_unit) = UnitRef::parse(SECONDS) else {
            return Self {
                total: None,
                note: Some("the unit of seconds is not readable".to_owned()),
            };
        };
        let factor = match multiplier {
            None => Decimal::from_i64(1),
            Some(m) if m.unit.canonical() == FACTOR => m.value,
            Some(m) => {
                let note = format!(
                    "the multiplier counts in {}: a rate needs the effective-cost calculator, which is not built",
                    m.unit.canonical()
                );
                return Self {
                    total: None,
                    note: Some(note),
                };
            }
        };
        let estimates: Vec<i64> = members
            .iter()
            .filter_map(|m| seconds.get(m).copied().flatten())
            .collect();
        let missing = members.len() - estimates.len();
        let sum = estimates
            .iter()
            .try_fold(
                Measure::new(Decimal::from_i64(0), seconds_unit.clone()),
                |acc, s| {
                    acc.checked_add(&Measure::new(Decimal::from_i64(*s), seconds_unit.clone()))
                },
            )
            .and_then(|total| total.scaled(&factor));
        match sum {
            Err(problem) => Self {
                total: None,
                note: Some(format!("the rollup overflows: {problem:?}")),
            },
            Ok(_) if estimates.is_empty() && missing > 0 => Self {
                total: None,
                note: Some(format!(
                    "{missing} task(s) without an estimate: nothing to plan"
                )),
            },
            Ok(total) => Self {
                total: Some(total),
                note: (missing > 0)
                    .then(|| format!("{missing} task(s) without an estimate are not in the total")),
            },
        }
    }
}
