//! Every command key of `catalog/commands.json` is on the capability list of fs-interfaces, except the pending ones.
//!
//! Pattern: Contract test – the file is the declaration, `fs_kernel_interfaces::capabilities` (the list the host reads) is the
//! contract. A key the list does not know makes the host refuse the module, so it turns red here, not at install time.
//! `board.rename` and `board.delete` were pending until fs-interfaces 0.4.1; the list knows them now, so the pending list held only
//! the lane keys of the lane record slice (a card at fs-interfaces); every other key must be known.

use fs_kernel_interfaces::capabilities::{is_known, is_well_formed};
use fs_module_planning_client::Catalog;

/// `lane.set-color`, `lane.clear-color`, `lane.add` and `lane.move` are not on the capability list of fs-interfaces 0.7.x yet (a change of THAT repo; the host drops a
/// command it does not know, so the module does not ship before the list has them). The test is red as soon as the list knows one:
/// this list is cut then, never widened.
const PENDING: [&str; 7] = [
    "lane.add",
    "lane.clear-color",
    "lane.clear-measure",
    "lane.delete",
    "lane.move",
    "lane.set-color",
    "lane.set-measure",
];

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
