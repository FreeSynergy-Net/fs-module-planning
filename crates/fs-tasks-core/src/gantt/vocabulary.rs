//! Pattern: Value Object (the typed kinds of the contract, resolved once) + Factory for its nodes - the only place that makes a
//! node of the `gantt` vocabulary, so a kind, a path or a word the contract does not declare cannot be emitted.

use fs_interfaces::module::Value;
use fs_interfaces::object::Node;
use fs_interfaces::object::renderer_contract::{ContractProblem, GanttKind, GanttPath, ValueWord};
use fs_kernel_decision::{Decide, Ruling};

/// The kinds of the vocabulary this renderer emits (parsed from the contract's names, which are the only spelling here).
pub(super) struct Vocabulary {
    pub(super) chart: GanttKind,
    pub(super) row: GanttKind,
    pub(super) bar: GanttKind,
    pub(super) milestone: GanttKind,
    pub(super) unplaced: GanttKind,
    pub(super) doubt: GanttKind,
    pub(super) edge: GanttKind,
}

impl Vocabulary {
    /// # Errors
    /// A kind the contract does not declare (cannot happen with a released contract).
    pub(super) fn new() -> Result<Self, ContractProblem> {
        Ok(Self {
            chart: GanttKind::parse("gantt.chart")?,
            row: GanttKind::parse("gantt.row")?,
            bar: GanttKind::parse("gantt.bar")?,
            milestone: GanttKind::parse("gantt.milestone")?,
            unplaced: GanttKind::parse("gantt.unplaced")?,
            doubt: GanttKind::parse("gantt.doubt")?,
            edge: GanttKind::parse("gantt.edge")?,
        })
    }

    /// A node of `kind` (its `role` as the contract says), with the values `(path, text)`; every path must be declared for the
    /// kind and every word must be listed.
    ///
    /// # Errors
    /// [`ContractProblem::Undeclared`] for a path or a word the contract does not declare.
    pub(super) fn node(
        kind: &GanttKind,
        id: &str,
        values: &[(&str, String)],
    ) -> Result<Node, ContractProblem> {
        let mut node = Node::new(kind.as_str(), id);
        node.role = kind.rule().role().to_string();
        for (path, text) in values {
            let declared = GanttPath::of(kind, path)?;
            if !matches!(
                declared.rule().decide(&ValueWord::new(text)),
                Ruling::Yes(_)
            ) {
                return Err(ContractProblem::Undeclared(format!("{declared} = {text}")));
            }
            node.values.push(Value::new(declared.as_str(), text));
        }
        Ok(node)
    }
}
