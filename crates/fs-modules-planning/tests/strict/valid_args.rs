//! The arguments that make each command of `catalog/commands.json` succeed on the board `work` (split from `main.rs`, no change).
//!
//! Pattern: Object Mother (one valid argument list per command key).

/// Arguments that make `key` succeed on the board `work` (`record` is the card to move or delete, empty for a create).
pub(super) fn valid(key: &str) -> Vec<(&'static str, &'static str)> {
    match key {
        "card.move" => vec![
            ("board", "work"),
            ("column", "doing"),
            ("after", ""),
            ("before", ""),
        ],
        "task.create" => vec![
            ("title", "Probe"),
            ("board", "work"),
            ("column", "doing"),
            ("after", ""),
            ("before", ""),
        ],
        "task.edit" => vec![
            ("title", "Edited"),
            ("description", "A note"),
            ("due", "2026-12-01T09:00:00"),
            ("priority", "3"),
            ("assignee", "freesynergy.net:person:ada"),
            ("progress", "completed"),
        ],
        "board.create" => vec![("name", "extra"), ("label", "")],
        "board.rename" => vec![("name", "renamed")],
        "lane.set-color" => vec![("board", "work"), ("color", "#f00")],
        "lane.clear-color" => vec![("board", "work")],
        "lane.add" => vec![("board", "work"), ("name", "Review"), ("after", "")],
        "lane.delete" => vec![("board", "work"), ("move_to", "")],
        "lane.move" => vec![("board", "work"), ("after", "")],
        "lane.set-measure" => vec![
            ("board", "work"),
            ("name", "multiplier"),
            ("measure", "1.5 ucum:1"),
        ],
        "lane.clear-measure" => vec![("board", "work"), ("name", "multiplier")],
        _ => vec![],
    }
}

pub(super) fn record_of(key: &str, uid: &str) -> String {
    if key == "task.create" || key == "board.create" || key == "lane.add" {
        String::new()
    } else if key == "board.rename" {
        "extra".to_owned()
    } else if key == "board.delete" {
        "renamed".to_owned()
    } else if key == "lane.delete" {
        "closed".to_owned()
    } else if key.starts_with("lane.") {
        "todo".to_owned()
    } else {
        uid.to_owned()
    }
}
