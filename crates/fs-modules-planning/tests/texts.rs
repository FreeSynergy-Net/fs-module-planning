//! The words of the module: `texts/en.mf2` and `texts/de.mf2` name the same ids, and cover exactly the labels of the type catalog and
//! the words of `catalog/commands.json`.
//!
//! Pattern: Coverage test – the labels come from `TaskType::describe()` (the one source) and the command file; a missing word or a
//! word without a label is red.

use std::collections::BTreeSet;

use fs_kernel_types::DescribesType as _;
use fs_module_planning::TaskType;

const EN: &str = include_str!("../../../texts/en.mf2");
const DE: &str = include_str!("../../../texts/de.mf2");

fn ids(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter(|l| !l.starts_with(['#', ' ', '\t']) && !l.trim().is_empty())
        .filter_map(|l| l.split_once(" = ").map(|(id, _)| id.to_owned()))
        .collect()
}

/// The words `catalog/commands.json` names: the title, the help text and the question of a command, the group, the hint and the label of a parameter.
fn command_words() -> BTreeSet<String> {
    let v: serde_json::Value =
        serde_json::from_str(include_str!("../../../catalog/commands.json")).unwrap();
    let mut out = BTreeSet::new();
    for c in v["commands"].as_array().unwrap() {
        out.extend(c["label"].as_str().map(str::to_owned));
        out.extend(c["question"].as_str().map(str::to_owned));
        out.extend(c["help"]["text"].as_str().map(str::to_owned));
        for p in c["params"].as_array().unwrap() {
            for key in ["group", "hint", "label"] {
                out.extend(p[key].as_str().map(str::to_owned));
            }
        }
    }
    out
}

fn labels() -> BTreeSet<String> {
    let d = TaskType::describe();
    let mut out = BTreeSet::from([d.label.clone()]);
    out.extend(command_words());
    for f in d.fields {
        out.extend(f.choices.iter().map(|c| format!("{}.{c}", f.label)));
        out.insert(f.label);
    }
    out
}

#[test]
fn the_two_languages_name_the_same_ids_with_a_text_each() {
    assert_eq!(ids(EN), ids(DE));
    for text in [EN, DE] {
        for line in text
            .lines()
            .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        {
            let (_, word) = line.split_once(" = ").unwrap_or_else(|| panic!("{line}"));
            assert!(!word.trim().is_empty(), "{line}");
        }
    }
}

#[test]
fn every_label_has_a_word_in_both_languages_and_no_word_is_left_over() {
    let labels = labels();
    for (language, text) in [("en", EN), ("de", DE)] {
        let words = ids(text);
        let missing: Vec<_> = labels.difference(&words).collect();
        let left_over: Vec<_> = words.difference(&labels).collect();
        assert!(missing.is_empty(), "{language}: no word for {missing:?}");
        assert!(
            left_over.is_empty(),
            "{language}: word without a label {left_over:?}"
        );
    }
}
