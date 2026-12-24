//! Pattern: Builder (one pass over the plan: the rows, then the ties) - the nodes of the chart, from a [`TaskPlan`].
//! One `gantt.row` per task with exactly ONE child; the edges are children of the root.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Utc};
use fs_kernel_interfaces::object::Node;
use fs_kernel_interfaces::object::renderer_contract::{ContractProblem, GanttRelation};

use super::iso::Spelling;
use super::vocabulary::Vocabulary;
use crate::Task;
use crate::model::{TaskOutcome, TaskOutcomes};
use crate::plan::{Doubt, Planned, TaskPlan, edges_of};
use crate::time::Zone;

/// The chart of one plan.
pub(super) struct ChartBuilder<'a> {
    pub(super) tasks: &'a [Task],
    pub(super) plan: &'a TaskPlan,
    pub(super) viewer: Option<&'a Zone>,
    pub(super) outcomes: &'a TaskOutcomes,
}

impl ChartBuilder<'_> {
    /// The root `gantt.chart` with its rows and edges.
    pub(super) fn build(&self) -> Result<Node, ContractProblem> {
        let vocabulary = Vocabulary::new()?;
        let span = self.span();
        let mut root_values: Vec<(&str, String)> = Vec::new();
        if let Some((from, to)) = span {
            root_values.push(("from", Spelling::instant(from)));
            root_values.push(("to", Spelling::instant(to)));
        }
        if let Some(zone) = self.viewer {
            root_values.push(("zone", zone.name().to_owned()));
        }
        let mut chart = Vocabulary::node(&vocabulary.chart, "", &root_values)?;
        for task in self.tasks {
            chart.children.push(self.row(&vocabulary, task)?);
        }
        chart.children.extend(self.edges(&vocabulary)?);
        Ok(chart)
    }

    /// The earliest start and the latest end of the placed tasks.
    fn span(&self) -> Option<(DateTime<Utc>, DateTime<Utc>)> {
        let from = self.plan.planned.iter().map(|p| p.start).min()?;
        let to = self.plan.planned.iter().map(|p| p.end).max()?;
        Some((from, to))
    }

    fn row(&self, vocabulary: &Vocabulary, task: &Task) -> Result<Node, ContractProblem> {
        let title: Vec<(&str, String)> = task.title.iter().map(|t| ("title", t.clone())).collect();
        let mut row = Vocabulary::node(&vocabulary.row, &task.uid, &title)?;
        row.children.push(self.mark(vocabulary, task)?);
        Ok(row)
    }

    /// The one child of a row: the first doubt of the task wins, then unplaced, then a milestone or a bar.
    fn mark(&self, vocabulary: &Vocabulary, task: &Task) -> Result<Node, ContractProblem> {
        let doubts: BTreeMap<&str, Doubt> =
            self.plan
                .doubts
                .iter()
                .fold(BTreeMap::new(), |mut by_uid, (uid, doubt)| {
                    by_uid.entry(uid.as_str()).or_insert(*doubt);
                    by_uid
                });
        let unplaced: BTreeSet<&str> = self.plan.unplaced.iter().map(String::as_str).collect();
        let uid = task.uid.as_str();
        let critical = Spelling::flag(self.plan.critical.has_task(uid));
        if let Some(doubt) = doubts.get(uid) {
            return Vocabulary::node(&vocabulary.doubt, "", &[("what", doubt.word().to_owned())]);
        }
        let placed = self.plan.planned.iter().find(|p| p.uid == uid);
        match placed {
            _ if unplaced.contains(uid) => Vocabulary::node(&vocabulary.unplaced, "", &[]),
            None => Vocabulary::node(&vocabulary.unplaced, "", &[]),
            Some(p) if p.start == p.end => Vocabulary::node(
                &vocabulary.milestone,
                "",
                &[("at", Spelling::instant(p.start)), ("critical", critical)],
            ),
            Some(p) => self.bar(vocabulary, task, p, critical),
        }
    }

    fn bar(
        &self,
        vocabulary: &Vocabulary,
        task: &Task,
        planned: &Planned,
        critical: String,
    ) -> Result<Node, ContractProblem> {
        let percent = task.percent_complete.unwrap_or_else(|| {
            if self.outcomes.of(task).is_some_and(TaskOutcome::completes) {
                100
            } else {
                0
            }
        });
        Vocabulary::node(
            &vocabulary.bar,
            "",
            &[
                ("start", Spelling::instant(planned.start)),
                ("end", Spelling::instant(planned.end)),
                ("slack", Spelling::duration(planned.slack)),
                ("progress", percent.to_string()),
                ("critical", critical),
            ],
        )
    }

    fn edges(&self, vocabulary: &Vocabulary) -> Result<Vec<Node>, ContractProblem> {
        let known: BTreeSet<&str> = self.tasks.iter().map(|t| t.uid.as_str()).collect();
        edges_of(self.tasks)
            .iter()
            .filter(|e| known.contains(e.from.as_str()) && known.contains(e.to.as_str()))
            .map(|e| {
                let relation =
                    GanttRelation::parse(&e.kind.relation().as_str().to_ascii_uppercase())?;
                Vocabulary::node(
                    &vocabulary.edge,
                    "",
                    &[
                        ("from", e.from.clone()),
                        ("to", e.to.clone()),
                        ("relation", relation.to_string()),
                        ("gap", Spelling::duration(e.gap)),
                        ("critical", Spelling::flag(self.plan.critical.has_edge(e))),
                    ],
                )
            })
            .collect()
    }
}
