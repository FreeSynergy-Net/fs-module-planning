//! The Gantt renderer: rows, bars, ties and doubts in the vocabulary of the contract, purity, refusal and the kit row.
//!
//! Pattern: Example-based tests over a Strategy (the renderer of key `gantt`).

use fs_kernel_interfaces::module::{Refusal, Value, kinds};
use fs_kernel_interfaces::object::renderer_contract::{gantt, run_renderer_contract};
use fs_kernel_interfaces::object::{Node, Renderer};
use fs_module_planning_tasks_core::gantt::GanttRenderer;
use fs_module_planning_tasks_core::{TASK_TYPE, Zone};

fn with(mut node: Node, values: &[(&str, &str)]) -> Node {
    node.values
        .extend(values.iter().map(|(p, t)| Value::new(p, t)));
    node
}

/// A task node; `start` and `duration` may be missing.
fn task(uid: &str, start: Option<&str>, duration: Option<&str>, ties: Vec<Node>) -> Node {
    let mut node = with(Node::new(TASK_TYPE, uid), &[("title", uid)]);
    if let Some(s) = start {
        node = with(node, &[("start", s), ("timeZone", "Etc/UTC")]);
    }
    if let Some(d) = duration {
        node = with(node, &[("estimatedDuration", d)]);
    }
    node.children = ties;
    node
}

fn tie(other: &str, relation: &str, gap: Option<&str>) -> Node {
    let node = with(Node::new("Relation", other), &[("relation", relation)]);
    gap.map_or(node.clone(), |g| with(node, &[("gap", g)]))
}

fn tasks(children: Vec<Node>) -> Node {
    Node::grouping("Tasks", children)
}

fn value<'a>(node: &'a Node, path: &str) -> Option<&'a str> {
    node.values
        .iter()
        .find(|v| v.path == path)
        .map(|v| v.text.as_str())
}

fn render(tree: &Node) -> Node {
    GanttRenderer::new(None).render(tree).expect("rendered")
}

/// The one child of the row `uid`.
fn mark<'a>(chart: &'a Node, uid: &str) -> &'a Node {
    let row = chart
        .children
        .iter()
        .find(|c| c.id == uid)
        .expect("a row of the task");
    assert_eq!(row.children.len(), 1, "a row has exactly one child");
    &row.children[0]
}

fn edges(chart: &Node) -> Vec<&Node> {
    chart.children.iter().filter(|c| c.id.is_empty()).collect()
}

const START: &str = "2026-01-05T00:00:00";

fn chain() -> Node {
    tasks(vec![
        task(
            "a",
            Some(START),
            Some("P2D"),
            vec![tie("b", "finishtostart", None)],
        ),
        task(
            "b",
            None,
            Some("P3D"),
            vec![tie("c", "finishtostart", None)],
        ),
        task("c", None, Some("P1D"), vec![]),
    ])
}

#[test]
fn a_chain_gives_bars_critical_flags_and_ties_with_rfc_9253_words() {
    let chart = render(&chain());
    assert_eq!(chart.kind, "gantt.chart");
    assert_eq!(value(&chart, "from"), Some("2026-01-05T00:00:00Z"));
    assert_eq!(value(&chart, "to"), Some("2026-01-11T00:00:00Z"));
    let b = mark(&chart, "b");
    assert_eq!(b.kind, "gantt.bar");
    assert_eq!(value(b, "start"), Some("2026-01-07T00:00:00Z"));
    assert_eq!(value(b, "end"), Some("2026-01-10T00:00:00Z"));
    assert_eq!(value(b, "slack"), Some("PT0S"));
    assert_eq!(value(b, "progress"), Some("0"));
    for uid in ["a", "b", "c"] {
        assert_eq!(value(mark(&chart, uid), "critical"), Some("true"), "{uid}");
    }
    let ties = edges(&chart);
    assert_eq!(ties.len(), 2);
    assert_eq!(value(ties[0], "from"), Some("a"));
    assert_eq!(value(ties[0], "to"), Some("b"));
    assert_eq!(value(ties[0], "relation"), Some("FINISHTOSTART"));
    assert_eq!(value(ties[0], "gap"), Some("PT0S"));
    assert_eq!(value(ties[0], "critical"), Some("true"));
}

#[test]
fn start_to_start_and_finish_to_finish_keep_their_words_and_gaps() {
    let tree = tasks(vec![
        task(
            "a",
            Some(START),
            Some("P4D"),
            vec![
                tie("b", "starttostart", Some("PT4H")),
                tie("c", "finishtofinish", Some("-PT2H")),
            ],
        ),
        task("b", None, Some("P1D"), vec![]),
        task("c", None, Some("P1D"), vec![]),
    ]);
    let chart = render(&tree);
    let find = |to: &str| {
        *edges(&chart)
            .iter()
            .find(|e| value(e, "to") == Some(to))
            .expect("a tie")
    };
    let ss = find("b");
    assert_eq!(value(ss, "relation"), Some("STARTTOSTART"));
    assert_eq!(value(ss, "gap"), Some("PT4H"));
    let ff = find("c");
    assert_eq!(value(ff, "relation"), Some("FINISHTOFINISH"));
    assert_eq!(value(ff, "gap"), Some("-PT2H"));
}

#[test]
fn unplaced_doubt_and_milestone_are_each_the_one_child_of_their_row() {
    let tree = tasks(vec![
        task("lone", None, Some("P1D"), vec![]),
        task("nolen", Some(START), None, vec![]),
        task("zero", Some(START), Some("PT0S"), vec![]),
    ]);
    let chart = render(&tree);
    assert_eq!(mark(&chart, "lone").kind, "gantt.unplaced");
    let doubt = mark(&chart, "nolen");
    assert_eq!(doubt.kind, "gantt.doubt");
    assert_eq!(value(doubt, "what"), Some("no-duration"));
    let milestone = mark(&chart, "zero");
    assert_eq!(milestone.kind, "gantt.milestone");
    assert_eq!(value(milestone, "at"), Some("2026-01-05T00:00:00Z"));
}

#[test]
fn a_floating_start_counts_in_the_zone_of_the_viewer_or_is_a_doubt() {
    let floating = with(
        Node::new(TASK_TYPE, "f"),
        &[("start", START), ("estimatedDuration", "P1D")],
    );
    let tree = tasks(vec![floating]);
    let none = GanttRenderer::new(None).render(&tree).expect("rendered");
    assert_eq!(value(mark(&none, "f"), "what"), Some("floating-start"));
    let zone = Zone::parse("Etc/UTC").expect("zone");
    let seen = GanttRenderer::new(Some(zone))
        .render(&tree)
        .expect("rendered");
    assert_eq!(mark(&seen, "f").kind, "gantt.bar");
    assert_eq!(value(&seen, "zone"), Some("Etc/UTC"));
}

#[test]
fn the_same_tree_twice_gives_the_same_chart() {
    let tree = chain();
    assert_eq!(render(&tree), render(&tree));
}

#[test]
fn a_tree_that_is_no_set_of_tasks_is_refused_as_unsupported() {
    let renderer = GanttRenderer::new(None);
    let refused: Vec<Refusal> = [
        Node::new("Person", "p"),
        tasks(vec![Node::new("Person", "p")]),
        tasks(vec![task("a", None, None, vec![Node::new("Person", "x")])]),
    ]
    .iter()
    .map(|tree| renderer.render(tree).expect_err("refused"))
    .collect();
    assert!(refused.iter().all(|r| r.is(kinds::UNSUPPORTED)));
}

#[test]
fn a_cycle_is_refused_as_invalid() {
    let tree = tasks(vec![
        task(
            "a",
            Some(START),
            Some("P1D"),
            vec![tie("b", "finishtostart", None)],
        ),
        task(
            "b",
            None,
            Some("P1D"),
            vec![tie("a", "finishtostart", None)],
        ),
    ]);
    let refusal = GanttRenderer::new(None).render(&tree).expect_err("refused");
    assert!(refusal.is(kinds::INVALID));
}

#[test]
fn the_kit_row_finds_nothing_undeclared_and_renders_real_trees() {
    let renderer = GanttRenderer::new(None);
    assert!(gantt().renderer().is_key_of(&renderer));
    let inputs = [
        chain(),
        tasks(vec![
            task("lone", None, Some("P1D"), vec![]),
            task("zero", Some(START), Some("PT0S"), vec![]),
            task("nolen", Some(START), None, vec![]),
        ]),
        Node::new("Person", "refused"),
    ];
    let drawn = inputs.iter().filter(|t| renderer.render(t).is_ok()).count();
    assert_eq!(drawn, 2, "the sample trees are really rendered");
    let report = run_renderer_contract(gantt(), &renderer, &inputs);
    assert!(report.failures().is_empty(), "{:?}", report.failures());
}
