//! Every command key of `catalog/commands.json` is on the capability list of fs-interfaces, except the pending ones.
//!
//! Pattern: Contract test – the file is the declaration, `fs_interfaces::capabilities` (the list the host reads) is the
//! contract. A key the list does not know makes the host refuse the module, so it turns red here, not at install time.
//! `board.rename` and `board.delete` are not on the list of 0.4.0 (a change of fs-interfaces, 0.4.1): they are named as pending and
//! the test is red as soon as the list knows one, so the entry is cut then. The pending list is never widened.

use fs_interfaces::capabilities::{is_known, is_well_formed};
use fs_modules_planning_client::Catalog;

const PENDING: [&str; 2] = ["board.delete", "board.rename"];

#[test]
fn every_command_key_is_on_the_capability_list() {
    let catalog = Catalog::bundled();
    let keys: Vec<&str> = catalog.keys().collect();
    assert!(!keys.is_empty(), "the catalog names no command");
    let mut unknown = Vec::new();
    for key in keys {
        assert!(
            is_well_formed(key),
            "`{key}` is not a well-formed capability name"
        );
        if !is_known(key) {
            unknown.push(key);
        }
    }
    unknown.sort_unstable();
    assert_eq!(
        unknown, PENDING,
        "keys not on the capability list of fs-interfaces: exactly the pending ones"
    );
}
