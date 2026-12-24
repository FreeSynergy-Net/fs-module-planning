//! The lane of a board as a stored record: `name`, `color`, one order key (`rank`) and `limit` are stored on the column; `before`, `after`,
//! `count` and `over-limit` are computed and never stored.
//!
//! Pattern: Value object + pure functions over `Board` (Specification for the colour, Fractional Index for the order). The names are those
//! of the lane kind of the board module (`ideas/CUT-lane-object-color-2026-12-23.md` section 2), so the conversion moves them without a mapping.
//! The ONE truth of the order is the key of each lane (`fs_lib_rank::Key`, text): an insert between two neighbours or a move writes ONE
//! key, so no link can dangle, leave a gap or make a cycle. `before` / `after` (as the cards: `after` = the lane it comes right behind,
//! `before` = the lane right before it) and the position are read from the keys. A board that was never keyed (old data, or a client that
//! writes the list in its own order) is keyed by `Board::keyed` on the next write. A key that grew past `LaneLimits::rank_len` makes the
//! write renumber the board once.

use std::collections::{BTreeMap, BTreeSet};

use fs_kernel_types::{BasicValue, Color};
use fs_lib_rank::Key;

use super::{Board, Column};

/// The limits of lane work, as a named default (data, not a rule of the code): how long a key may grow before the board is renumbered,
/// and how deep a count follows subtasks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LaneLimits {
    /// The longest key text; a longer one makes the next write renumber every lane of the board.
    pub rank_len: usize,
    /// The deepest chain of subtasks a count follows; deeper is reported, never cut silently.
    pub depth: usize,
}

impl Default for LaneLimits {
    fn default() -> Self {
        Self {
            rank_len: 64,
            depth: 64,
        }
    }
}

impl Column {
    /// The colour of the lane, if it has one and the stored text is a colour.
    #[must_use]
    pub fn color(&self) -> Option<Color> {
        self.color.as_deref().and_then(|t| Color::parse(t).ok())
    }

    /// Give the lane `color` (stored as the canonical text, so equal colours are equal text) or none.
    pub fn set_color(&mut self, color: Option<Color>) {
        self.color = color.map(|c| c.canonical());
    }

    /// The id a lane of this `name` gets: lower case letters and digits, any run of other characters one `-`; none if nothing is left.
    #[must_use]
    pub fn id_of(name: &str) -> Option<String> {
        let words: Vec<String> = name
            .to_lowercase()
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .map(str::to_owned)
            .collect();
        (!words.is_empty()).then(|| words.join("-"))
    }

    /// What is wrong with the stored colour, if anything: it must be the canonical text of a colour.
    pub(super) fn color_problem(&self) -> Option<String> {
        let text = self.color.as_deref()?;
        match Color::parse(text) {
            Ok(c) if c.canonical() == text => None,
            _ => Some(format!(
                "column {:?}: {text:?} is not a colour in canonical hex",
                self.id
            )),
        }
    }
}

fn key_of(column: &Column) -> Option<Key> {
    Key::from_text(&column.rank).ok()
}

impl Board {
    /// Give every lane a valid key in the order of the list: a lane whose key is missing, not a key, or not after its left neighbour gets
    /// one between its neighbours (the rest stay). Idempotent. A key longer than `limits.rank_len` renumbers the whole board once.
    pub fn keyed(&mut self, limits: &LaneLimits) {
        let mut prev: Option<Key> = None;
        for i in 0..self.columns.len() {
            let after_prev = |k: &Key| prev.as_ref().is_none_or(|p| k > p);
            let key = if let Some(own) = key_of(&self.columns[i]).filter(after_prev) {
                own
            } else {
                let next = self.columns[i + 1..]
                    .iter()
                    .find_map(key_of)
                    .filter(after_prev);
                Key::place(prev.as_ref(), next.as_ref())
                    .unwrap_or_else(|_| prev.as_ref().map_or_else(Key::first, Key::after))
            };
            self.columns[i].rank = key.to_text();
            prev = Some(key);
        }
        if self.columns.iter().any(|c| c.rank.len() > limits.rank_len) {
            let mut last: Option<Key> = None;
            for column in &mut self.columns {
                let key = last.as_ref().map_or_else(Key::first, Key::after);
                column.rank = key.to_text();
                last = Some(key);
            }
        }
    }

    /// The lane `id` comes right after (left) and right before (right): the computed `after` and `before` of the record.
    #[must_use]
    pub fn lane_neighbours(&self, id: &str) -> (Option<&str>, Option<&str>) {
        let Some(at) = self.columns.iter().position(|c| c.id == id) else {
            return (None, None);
        };
        let side = |i: Option<usize>| i.and_then(|i| self.columns.get(i)).map(|c| c.id.as_str());
        (side(at.checked_sub(1)), side(Some(at + 1)))
    }

    /// Put `column` right after the lane `after` (none = first): ONE new key between the neighbours, no other lane is written.
    ///
    /// # Errors
    /// `after` is not a lane of the board, or the id is used already.
    pub fn insert_column(
        &mut self,
        mut column: Column,
        after: Option<&str>,
        limits: &LaneLimits,
    ) -> Result<(), String> {
        if self.columns.iter().any(|c| c.id == column.id) {
            return Err(format!("column id {:?} is used already", column.id));
        }
        self.keyed(limits);
        let at = match after {
            None => 0,
            Some(a) => {
                self.columns
                    .iter()
                    .position(|c| c.id == a)
                    .ok_or_else(|| format!("no lane {a:?}"))?
                    + 1
            }
        };
        let lower = at.checked_sub(1).and_then(|i| key_of(&self.columns[i]));
        let upper = self.columns.get(at).and_then(key_of);
        let key = Key::place(lower.as_ref(), upper.as_ref()).map_err(|e| e.to_string())?;
        column.rank = key.to_text();
        self.columns.insert(at, column);
        self.keyed(limits);
        Ok(())
    }

    /// Move the lane `id` right after the lane `after` (none = first): only its own key changes.
    ///
    /// # Errors
    /// `id` or `after` is not a lane of the board, or both are the same.
    pub fn move_column(
        &mut self,
        id: &str,
        after: Option<&str>,
        limits: &LaneLimits,
    ) -> Result<(), String> {
        if after == Some(id) {
            return Err(format!("the lane {id:?} cannot come after itself"));
        }
        let from = self
            .columns
            .iter()
            .position(|c| c.id == id)
            .ok_or_else(|| format!("no lane {id:?}"))?;
        let column = self.columns.remove(from);
        let moved = self.insert_column(column.clone(), after, limits);
        if moved.is_err() {
            self.columns.insert(from, column);
        }
        moved
    }
}

/// How many elements a lane holds, and whether counting met something it could not follow.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LaneCount {
    /// The tasks of the lane and all their subtasks, each once.
    pub count: usize,
    /// Their uids, sorted (the lane's cards and every subtask reached).
    pub members: Vec<String>,
    /// `cycle at <uid>` when a subtask chain comes back to itself, `deeper than <n> at <uid>` when it passes the depth limit; the count
    /// is then what was reached, never a silent zero.
    pub cycle: Option<String>,
}

impl LaneCount {
    /// The count over `cards` (the uids in the lane) and the `children` of every task (uid to child uids; a uid without an entry has none).
    #[must_use]
    pub fn of(
        cards: &[String],
        children: &BTreeMap<String, Vec<String>>,
        limits: &LaneLimits,
    ) -> Self {
        let mut walk = Walk {
            children,
            depth: limits.depth,
            seen: BTreeSet::new(),
            path: Vec::new(),
            cycle: None,
        };
        for card in cards {
            walk.visit(card);
        }
        Self {
            count: walk.seen.len(),
            members: walk.seen.into_iter().collect(),
            cycle: walk.cycle,
        }
    }
}

struct Walk<'a> {
    children: &'a BTreeMap<String, Vec<String>>,
    depth: usize,
    seen: BTreeSet<String>,
    path: Vec<String>,
    cycle: Option<String>,
}

impl Walk<'_> {
    fn visit(&mut self, uid: &str) {
        if self.path.iter().any(|p| p == uid) {
            self.cycle.get_or_insert_with(|| format!("cycle at {uid}"));
            return;
        }
        if self.path.len() >= self.depth {
            let why = format!("deeper than {} at {uid}", self.depth);
            self.cycle.get_or_insert(why);
            return;
        }
        if !self.seen.insert(uid.to_owned()) {
            return;
        }
        self.path.push(uid.to_owned());
        for child in self.children.get(uid).into_iter().flatten() {
            self.visit(child);
        }
        self.path.pop();
    }
}
