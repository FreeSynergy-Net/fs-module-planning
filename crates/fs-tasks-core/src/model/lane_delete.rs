//! Taking a lane away from a board: an empty lane goes, a lane that holds cards goes only with a lane to move them to.
//!
//! Pattern: Command object over `Board` (one pure function that changes the board as a whole; the caller writes it in ONE write, so the cards
//! and the lane are one unit). The refusal is a typed problem, never text built from data: the count of held cards is the only number it
//! carries and no card is named. The order keys of the other lanes are not touched (one key leaves with its lane).

use super::Board;

/// Why a lane could not be deleted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaneDeleteProblem {
    /// The board has no such lane.
    UnknownLane,
    /// A board keeps at least one lane.
    LastLane,
    /// The lane holds cards and no lane to move them to was named; says how many.
    NotEmpty(usize),
    /// `move_to` is no lane of this board.
    UnknownTarget,
    /// `move_to` is the lane itself.
    TargetIsTheLane,
}

impl Board {
    /// Delete the lane `id`. `held` are the cards in it (uids, top to bottom, as the layout shows them); with `move_to` they are put at the
    /// end of that lane in the same order, with it they are not and the lane must be empty.
    ///
    /// # Errors
    /// [`LaneDeleteProblem`]; the board is unchanged when it is refused.
    pub fn delete_lane(
        &mut self,
        id: &str,
        move_to: Option<&str>,
        held: &[String],
    ) -> Result<(), LaneDeleteProblem> {
        if !self.columns.iter().any(|c| c.id == id) {
            return Err(LaneDeleteProblem::UnknownLane);
        }
        if let Some(target) = move_to {
            if target == id {
                return Err(LaneDeleteProblem::TargetIsTheLane);
            }
            if !self.columns.iter().any(|c| c.id == target) {
                return Err(LaneDeleteProblem::UnknownTarget);
            }
        }
        if self.columns.len() <= 1 {
            return Err(LaneDeleteProblem::LastLane);
        }
        match (move_to, held.is_empty()) {
            (None, false) => return Err(LaneDeleteProblem::NotEmpty(held.len())),
            (Some(target), false) => {
                let mut moved = self.clone();
                for uid in held {
                    moved
                        .move_card(uid, target, None)
                        .map_err(|_| LaneDeleteProblem::UnknownTarget)?;
                }
                *self = moved;
            }
            _ => {}
        }
        self.remove_column(id);
        Ok(())
    }
}
