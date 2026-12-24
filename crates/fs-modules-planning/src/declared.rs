//! What the module declares about its commands: the form door, and the doors of its own contract (`tasks.capnp`).
//!
//! Pattern: Factory Method over data - both are read from the files the crate embeds (`data/commands.json`, the copy of the
//! installed catalog; `data/doors.json`), never filled by hand. `data/doors.json` names the two keys only `Boards.editColumns`
//! needs: they are no commands of the form door, so the catalog does not offer them.

use fs_kernel_interfaces::module::Declaration;
use fs_kernel_module::{CommandKind, ModuleCatalog, declaration};

const COMMANDS: &str = include_str!("../data/commands.json");
const DOORS: &str = include_str!("../data/doors.json");

fn read(files: &[&str]) -> Declaration {
    // `declaration` reads the key, object, activity and the flags; record or set plays no part in it
    let commands: Vec<_> = files
        .iter()
        .flat_map(|text| {
            ModuleCatalog::parse(text)
                .expect("an embedded command file reads")
                .declared_commands(|_| CommandKind::Set)
        })
        .collect();
    declaration(&commands).expect("the embedded command files declare every command completely")
}

/// The commands of the form door.
pub(crate) fn of_the_form_door() -> Declaration {
    read(&[COMMANDS])
}

/// The keys the contract doors may ask: those of the form door and those of `editColumns`.
pub(crate) fn of_the_contract_doors() -> Declaration {
    read(&[COMMANDS, DOORS])
}
