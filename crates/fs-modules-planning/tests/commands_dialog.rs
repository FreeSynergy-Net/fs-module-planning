//! `catalog/commands.json` as the dialog reads it: title, access, the fields of each parameter, and that it says what the service does.
//!
//! Pattern: Contract test – the file is read by `fs_kernel_module::read_commands` (the reader of the host; names and types as in the
//! contract of fs-interfaces `fs-module`); the argument lists of the service (`MOVE_ARGS`, `CREATE_ARGS`, `EDIT_ARGS`) and the words of `texts/` are
//! the truth it must agree with.

use std::collections::BTreeSet;

use fs_kernel_module::{Access, CommandKind, ModuleCatalog, ParamKind};
use fs_kernel_types::CheckedName as _;
use fs_module_planning::{
    BOARD_CREATE_ARGS, BOARD_RENAME_ARGS, CREATE_ARGS, EDIT_ARGS, LANE_ADD_ARGS,
    LANE_CLEAR_COLOR_ARGS, LANE_CLEAR_MEASURE_ARGS, LANE_DELETE_ARGS, LANE_MOVE_ARGS,
    LANE_SET_COLOR_ARGS, LANE_SET_MEASURE_ARGS, MOVE_ARGS,
};

const EN: &str = include_str!("../../../texts/en.mf2");
const DE: &str = include_str!("../../../texts/de.mf2");
const FILE: &str = include_str!("../../../catalog/commands.json");

fn kind_of(key: &fs_kernel_types::contract_name::CommandKey) -> CommandKind {
    use fs_kernel_types::CheckedName as _;
    let key = key.as_str();
    if key == "task.create" || key == "board.create" || key == "lane.add" {
        CommandKind::Set
    } else {
        CommandKind::Record
    }
}

fn ids(text: &str) -> BTreeSet<&str> {
    text.lines()
        .filter(|l| !l.starts_with(['#', ' ', '\t']))
        .filter_map(|l| l.split_once(" = ").map(|(id, _)| id))
        .collect()
}

#[test]
fn every_command_has_a_title_and_the_access_it_really_has() {
    let read = ModuleCatalog::parse(FILE)
        .unwrap()
        .declared_commands(kind_of);
    let want = [
        ("card.move", Access::Write),
        ("task.create", Access::Write),
        ("task.edit", Access::Write),
        ("task.delete", Access::Delete),
        ("board.create", Access::Write),
        ("board.rename", Access::Write),
        ("board.delete", Access::Delete),
        ("lane.set-color", Access::Write),
        ("lane.clear-color", Access::Write),
        ("lane.add", Access::Write),
        ("lane.move", Access::Write),
        ("lane.set-measure", Access::Write),
        ("lane.clear-measure", Access::Write),
        ("lane.delete", Access::Delete),
    ];
    let keys: Vec<_> = read.iter().map(|c| c.key.as_str()).collect();
    assert_eq!(keys, want.clone().map(|(k, _)| k));
    for (c, (_, access)) in read.iter().zip(want) {
        assert_eq!(c.access, Some(access), "{}", c.key);
        assert!(c.label.as_deref().unwrap().starts_with("planning.cmd."));
        // nothing takes a move, an edit or a delete back by a command, and the service has no alternatives among its arguments
        assert_eq!(
            c.revert, None,
            "{}: a revert the module does not have",
            c.key
        );
        assert!(c.one_of.is_empty(), "{}", c.key);
    }
}

#[test]
fn the_parameters_are_the_arguments_the_service_takes() {
    let read = ModuleCatalog::parse(FILE)
        .unwrap()
        .declared_commands(kind_of);
    let names = |key: &str| -> Vec<&str> {
        read.iter()
            .find(|c| c.key.as_str() == key)
            .unwrap()
            .params
            .iter()
            .map(|p| p.name.as_str())
            .collect()
    };
    // the argument lists of the service itself (a name the service does not know is refused), as sets
    let same = |key: &str, service: &[&str]| {
        let (a, b): (BTreeSet<_>, BTreeSet<_>) = (
            names(key).into_iter().collect(),
            service.iter().copied().collect(),
        );
        assert_eq!(a, b, "{key}");
        assert_eq!(names(key).len(), service.len(), "{key}: a name twice");
    };
    same("card.move", &MOVE_ARGS);
    same("task.create", &CREATE_ARGS);
    same("task.edit", &EDIT_ARGS);
    same("board.create", &BOARD_CREATE_ARGS);
    same("board.rename", &BOARD_RENAME_ARGS);
    same("lane.set-color", &LANE_SET_COLOR_ARGS);
    same("lane.clear-color", &LANE_CLEAR_COLOR_ARGS);
    same("lane.add", &LANE_ADD_ARGS);
    same("lane.move", &LANE_MOVE_ARGS);
    same("lane.delete", &LANE_DELETE_ARGS);
    same("lane.set-measure", &LANE_SET_MEASURE_ARGS);
    same("lane.clear-measure", &LANE_CLEAR_MEASURE_ARGS);
    assert_eq!(names("board.delete"), Vec::<&str>::new());
    assert_eq!(names("task.delete"), Vec::<&str>::new());
    for c in &read {
        let required: Vec<_> = c
            .params
            .iter()
            .filter(|p| p.required)
            .map(|p| p.name.as_str())
            .collect();
        let want: &[&str] = match c.key.as_str() {
            "card.move" => &["board", "column"],
            "task.create" => &["title"],
            "board.create" | "board.rename" => &["name"],
            "lane.set-color" => &["board", "color"],
            "lane.clear-color" | "lane.move" | "lane.delete" => &["board"],
            "lane.add" | "lane.clear-measure" => &["board", "name"],
            "lane.set-measure" => &["board", "name", "measure"],
            _ => &[],
        };
        assert_eq!(required, want, "{}", c.key);
    }
}

#[test]
fn types_and_limits_are_the_ones_the_service_checks() {
    let read = ModuleCatalog::parse(FILE)
        .unwrap()
        .declared_commands(kind_of);
    let edit = read.iter().find(|c| c.key.as_str() == "task.edit").unwrap();
    let param = |n: &str| edit.params.iter().find(|p| p.name == n).unwrap();
    // `priority` is a whole number 0 to 9: the service refuses 10 and -1 (tests/edit.rs), so the dialog may say so
    assert_eq!(param("priority").kind, Some(ParamKind::from_word("number")));
    assert_eq!(
        (param("priority").min, param("priority").max),
        (Some(0.0), Some(9.0))
    );
    assert_eq!(param("due").kind, Some(ParamKind::from_word("time")));
    // the people in charge: a reference per person, tied to the type field `assignee`
    let people = param("assignee");
    assert_eq!(people.kind, Some(ParamKind::from_word("reference")));
    assert_eq!(
        (people.field.as_deref(), people.repeats),
        (Some("assignee"), true)
    );
    for c in &read {
        for p in &c.params {
            assert!(
                p.repeats == (p.name == "assignee")
                    && p.choices.is_empty() == (p.name != "progress")
                    && p.default.is_empty(),
                "{}",
                p.name
            );
            if p.name != "priority" {
                assert!(
                    p.min.is_none() && p.max.is_none(),
                    "{}: a limit the service does not check",
                    p.name
                );
            }
            let want = if matches!(p.name.as_str(), "after" | "before" | "assignee" | "move_to") {
                "reference"
            } else if p.name == "progress" {
                "choice"
            } else {
                "text"
            };
            if p.name != "priority" && p.name != "due" {
                assert_eq!(p.kind, Some(ParamKind::from_word(want)), "{}", p.name);
            }
        }
    }
}

#[test]
fn order_rises_groups_are_one_run_and_every_word_exists_in_both_languages() {
    let (en, de) = (ids(EN), ids(DE));
    for c in ModuleCatalog::parse(FILE)
        .unwrap()
        .declared_commands(kind_of)
    {
        let w = c.label.as_deref().unwrap();
        assert!(en.contains(w) && de.contains(w), "{w}");
        let (mut last, mut group, mut seen) = (0.0, None::<&str>, BTreeSet::new());
        for p in &c.params {
            let order = p.order.unwrap_or_else(|| panic!("{}: no order", p.name));
            assert!(order > last, "{}: order does not rise", p.name);
            last = order;
            if p.group.as_deref() != group {
                if let Some(g) = p.group.as_deref() {
                    assert!(seen.insert(g), "{}: group {g} is split", c.key);
                }
                group = p.group.as_deref();
            }
            for w in [p.group.as_deref(), p.hint.as_deref()] {
                let w = w.unwrap_or_else(|| panic!("{}: no group or hint", p.name));
                assert!(en.contains(w) && de.contains(w), "{}: no word {w}", c.key);
            }
        }
    }
}

/// The text of a word id in a `.mf2` file.
fn word<'a>(text: &'a str, id: &str) -> Option<&'a str> {
    text.lines()
        .find_map(|l| l.strip_prefix(id)?.strip_prefix(" = "))
}

#[test]
fn every_parameter_has_a_label_word_in_both_languages() {
    for c in ModuleCatalog::parse(FILE)
        .unwrap()
        .declared_commands(kind_of)
    {
        for p in &c.params {
            let w = p
                .label
                .as_deref()
                .unwrap_or_else(|| panic!("{}: {}: no label", c.key, p.name));
            for text in [EN, DE] {
                let said = word(text, w).unwrap_or_else(|| panic!("{}: no word {w}", p.name));
                assert!(!said.trim().is_empty(), "{w}: empty");
            }
        }
    }
}

#[test]
fn a_delete_without_revert_asks_with_the_name_in_both_languages() {
    for c in ModuleCatalog::parse(FILE)
        .unwrap()
        .declared_commands(kind_of)
    {
        let asks = c.access == Some(Access::Delete) && c.revert.is_none();
        assert_eq!(
            c.question.is_some(),
            asks,
            "{}: question only where it asks",
            c.key
        );
        if let Some(w) = c.question.as_deref() {
            for text in [EN, DE] {
                let said = word(text, w).unwrap_or_else(|| panic!("{}: no word {w}", c.key));
                assert!(said.contains("{$name}"), "{w}: no {{$name}} in {said}");
            }
        }
    }
}

#[test]
fn only_the_board_of_task_create_is_bound_to_the_page_context() {
    let read = ModuleCatalog::parse(FILE)
        .unwrap()
        .declared_commands(kind_of);
    let mut bound = Vec::new();
    for c in &read {
        for p in &c.params {
            if let Some(ctx) = p.context.as_deref() {
                bound.push((c.key.as_str(), p.name.as_str(), ctx));
            }
        }
    }
    assert_eq!(bound, [("task.create", "board", "boards")]);
}
