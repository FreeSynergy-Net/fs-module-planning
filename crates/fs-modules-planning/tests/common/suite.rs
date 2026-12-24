//! The fixture of the suite `module_v1` for planning: the declared forms and commands of the catalog files and the valid calls, for a
//! client of the service (over a socket in `conformance.rs`, over `Guarded<PlanningCore>` in `guarded_core`). ONE fixture for both.
//!
//! Pattern: Template Method (the rules are the suite's; this file is the fixture).

use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_kernel_module::{
    CommandKind, DeclaredCommand, DeclaredForm, FormSourceFixture, ModuleCatalog, Ordered, Sample,
    ValueField, Verify,
};
use fs_kernel_types::CheckedName as _;

pub const FORM: &str = "cards-in-columns@1.4.0";
const BARS: &str = "bars-in-time@1.1.0";

/// The suite's view of planning: two connections of the same service.
pub struct Planning {
    pub client: form_source::Client,
    pub other: form_source::Client,
    pub uids: Vec<String>,
}

impl FormSourceFixture for Planning {
    fn client(&self) -> form_source::Client {
        self.client.clone()
    }

    fn level(&self) -> u32 {
        fs_module_planning::LEVEL
    }

    fn second(&self) -> Option<form_source::Client> {
        Some(self.other.clone())
    }

    fn provider(&self) -> Option<&str> {
        Some("planning")
    }

    fn forms(&self) -> Vec<DeclaredForm> {
        let forms: serde_json::Value =
            serde_json::from_str(include_str!("../../../../catalog/forms.json")).unwrap();
        let declared = |key: &str, value: &str| {
            let all = forms.as_array().unwrap();
            all.iter().find(|f| f[key] == value).unwrap()
        };
        let boards = declared("type", "Board");
        let names = |form: &serde_json::Value| -> Vec<String> {
            form["fields"]
                .as_object()
                .unwrap()
                .keys()
                .cloned()
                .collect()
        };
        let in_scope = |key: &str, scope: &str, fields: Vec<String>| {
            let mut form = DeclaredForm::new(key, fields);
            scope.clone_into(&mut form.scope);
            form
        };
        vec![
            in_scope(FORM, "work", names(&forms[0])),
            // the boards: the form `rows@1.1.0` of the type `Board`, scope `boards`; the commands of a board are offered there
            in_scope("rows@1.1.0", "boards", names(boards)),
            // the due dates; of the cards of the board only the seeded one has a due
            in_scope(BARS, "work", names(declared("name", "bars-in-time"))),
        ]
    }

    fn commands(&self) -> Vec<DeclaredCommand> {
        // The reader of the host, so the suite sees what the host sees (labels, access, groups, hints).
        ModuleCatalog::parse(include_str!("../../../../catalog/commands.json"))
            .unwrap()
            .declared_commands(|key| {
                if key.as_str() == "task.create" || key.as_str() == "board.create" {
                    CommandKind::Set
                } else {
                    CommandKind::Record
                }
            })
    }

    fn samples(&self) -> Vec<Sample> {
        let call =
            |command: &str, record: &str, args: Vec<(String, String)>, makes: bool, verify| {
                let mut sample = Sample::new(command, record);
                (sample.args, sample.makes_record, sample.verify) = (args, makes, verify);
                sample
            };
        let a = |k: &str, v: &str| (k.to_owned(), v.to_owned());
        let value = |path: &str, text: &str| Verify::Value {
            form: FORM.into(),
            record: None,
            path: path.into(),
            text: text.into(),
        };
        vec![
            call(
                "card.move",
                &self.uids[2],
                vec![
                    a("board", "work"),
                    a("column", "doing"),
                    a("after", ""),
                    a("before", ""),
                ],
                true,
                value("column", "doing"),
            ),
            call(
                "task.create",
                "",
                vec![
                    a("title", "Made"),
                    a("board", "work"),
                    a("column", "todo"),
                    a("before", &self.uids[0]),
                ],
                true,
                value("title", "Made"),
            ),
            call(
                "task.edit",
                &self.uids[0],
                vec![a("title", "Edited"), a("priority", "2")],
                true,
                value("title", "Edited"),
            ),
            // the people in charge: the same command, one argument per person
            call(
                "task.edit",
                &self.uids[0],
                vec![a("assignee", "freesynergy.net:person:ada")],
                true,
                value("assignee", "freesynergy.net:person:ada"),
            ),
            // the boards: read back by the form `rows@1.1.0` scope `boards` in `tests/boards.rs`; here the suite sees that they run
            call(
                "board.create",
                "",
                vec![a("name", "extra")],
                true,
                Verify::None,
            ),
            call(
                "board.rename",
                "extra",
                vec![a("name", "extra-2")],
                true,
                Verify::None,
            ),
            call("board.delete", "extra-2", vec![], false, Verify::None),
            call(
                "task.delete",
                &self.uids[1],
                vec![],
                false,
                Verify::Gone {
                    form: FORM.into(),
                    record: self.uids[1].clone(),
                },
            ),
        ]
    }

    fn time_fields(&self) -> Vec<(String, String)> {
        vec![(BARS.into(), "start".into()), (BARS.into(), "end".into())]
    }

    fn strict_scope(&self) -> bool {
        true
    }

    fn ordered(&self) -> Option<Ordered> {
        let mut ordered = Ordered::new("card.move", FORM, &self.uids[2], &self.uids[0]);
        ordered.args = vec![
            ("board".into(), "work".into()),
            ("column".into(), "todo".into()),
        ];
        Some(ordered)
    }

    fn value_fields(&self) -> Vec<ValueField> {
        [
            ("description", "description"),
            ("color", "color"),
            ("estimatedDuration", "estimated"),
            ("progress", "state"),
            ("timeZone", "time-zone"),
            ("assignee", "assignee"),
            ("column-limit", "column-limit"),
            ("priority", "priority"),
        ]
        .into_iter()
        .map(|(path, check)| ValueField::new(FORM, path, check))
        .collect()
    }
}
