//! The two commands of the cost fields of a lane: `lane.set-measure` and `lane.clear-measure`.
//!
//! Pattern: Command (one function per command over the core) + Parse once at the edge (the typed `<number> <unit>` becomes an
//! `fs_kernel_types::Measure` here; only its canonical parts are stored). `name` is one of the three fields (`multiplier`, `value`, `time`).
//! The lane is the RECORD (its column id), the board an argument, as for `lane.set-color`. A multiplier must be above zero, a value and a
//! time may not be negative. A generic settings command replaces these two when the settings profile of a lane exists.

use fs_kernel_types::{BasicValue, Measure};
use fs_module_planning_tasks_core::TaskRepo;
use fs_module_planning_tasks_core::model::LaneCostField;
use fs_rpc::Underway;

use crate::args::{Pairs, check_uid, take, text_args};
use crate::lane_cmds::{change_board, lane_of};
use crate::write::{BAD_ARGS, Failure, Ran, boxed};

/// The arguments `lane.set-measure` takes.
pub const LANE_SET_MEASURE_ARGS: [&str; 3] = ["board", "name", "measure"];
/// The arguments `lane.clear-measure` takes.
pub const LANE_CLEAR_MEASURE_ARGS: [&str; 2] = ["board", "name"];

fn field_of(word: &str) -> Result<LaneCostField, Failure> {
    LaneCostField::parse(word).ok_or_else(|| {
        let why = format!("`name` {word:?} is no cost field of a lane (multiplier, value, time)");
        boxed(BAD_ARGS, why, 400)
    })
}

/// `lane.set-measure`: the field `name` of the lane `record` of `board` becomes `measure` (`<number> <unit>`, for example `1.5 ucum:1`).
pub(crate) async fn set_measure(
    underway: &Underway,
    repo: &TaskRepo,
    record: &str,
    args: &Pairs,
) -> Result<Ran, Failure> {
    let mut got = text_args(args, &LANE_SET_MEASURE_ARGS)?;
    check_uid(record)?;
    let field = field_of(&take(&mut got, "name")?)?;
    let text = take(&mut got, "measure")?;
    let measure = Measure::parse(&text).map_err(|e| {
        boxed(
            BAD_ARGS,
            format!("`measure` {text:?} is not `<number> <unit>`: {e:?}"),
            400,
        )
    })?;
    let bad = match field {
        LaneCostField::Multiplier => measure.value.is_zero() || measure.value.is_negative(),
        LaneCostField::Value | LaneCostField::Time => measure.value.is_negative(),
    };
    if bad {
        let why = format!(
            "`measure` {text:?}: a {} must be above zero, a value or a time not below",
            field.name()
        );
        return Err(boxed(BAD_ARGS, why, 400));
    }
    // a multiplier is a factor (`ucum:1`) or a rate in a currency (`iso4217:EUR`); a rate of any other unit has nothing to multiply with yet
    if field == LaneCostField::Multiplier
        && measure.unit.canonical() != "ucum:1"
        && !measure.unit.is_currency()
    {
        let why = format!(
            "`measure` {text:?}: a multiplier counts in `ucum:1` (a factor) or in a currency (`iso4217:...`), not in {}",
            measure.unit.canonical()
        );
        return Err(boxed(BAD_ARGS, why, 400));
    }
    let board = take(&mut got, "board")?;
    change_board(underway, repo, &board, "lane-measured", |stored| {
        lane_of(stored, record, &board)?.set_measure(field, Some(&measure));
        Ok(record.to_owned())
    })
    .await
}

/// `lane.clear-measure`: the field `name` of the lane `record` of `board` has no value any more (a multiplier is then exactly 1).
pub(crate) async fn clear_measure(
    underway: &Underway,
    repo: &TaskRepo,
    record: &str,
    args: &Pairs,
) -> Result<Ran, Failure> {
    let mut got = text_args(args, &LANE_CLEAR_MEASURE_ARGS)?;
    check_uid(record)?;
    let field = field_of(&take(&mut got, "name")?)?;
    let board = take(&mut got, "board")?;
    change_board(underway, repo, &board, "lane-unmeasured", |stored| {
        lane_of(stored, record, &board)?.set_measure(field, None);
        Ok(record.to_owned())
    })
    .await
}
