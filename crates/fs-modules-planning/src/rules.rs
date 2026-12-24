//! The rights of the planning module, for `fs_rpc::Guarded`.
//!
//! Pattern: Strategy (the `RightsRules` of one data kind, asked before every change by the wrapper and by the contract doors, `door.rs`).
//! Honest, as in `write.rs`: the core has no rights per person (only the owner reaches the socket), so what a person may do is what
//! the provider supports (`TaskItems::capabilities`); rights per person (groups, several users) come later and replace this
//! Strategy, not the wrapper. A command that is not a command of this module is NOT refused here: no right is asked for what does
//! not exist, and the core answers `unknown-command` 404 (rules 8 and 17 of the suite). `form.read` (the read right that `Guarded`
//! asks for every record of a page and for a blob) is named and allowed on purpose (`form.read -> Allow`): there are no rights per person
//! yet, only the owner reaches the socket, so reading is what it was; it does not rely on the command being unknown.
//! A command of this module that the provider cannot do is `not-possible` (403, `apply` never runs).
//! `board.delete` is for the owner of the store only (`with_owner`): another person is `not-owner` (403, `apply` never runs); the
//! owner is what `PlanningCore::new` takes from the repo (`TaskRepo::owner`), the person of the connection is `Ask::who.person`.

use fs_kernel_decision::{Decide, Ruling};
use fs_kernel_interfaces::Capabilities;
use fs_kernel_interfaces::module::{Allowed, Ask, Denied, HiddenReason, RightsRules};
use fs_kernel_types::PersonRef;
use fs_rpc::{READ_COMMAND, REVERT_COMMAND, WATCH_COMMAND};

use crate::write::is_known;

/// The rules of planning: the commands of `catalog/commands.json` the provider supports, and taking back and watching.
pub struct PlanningRules {
    caps: Capabilities,
    owner: Option<PersonRef>,
}

impl PlanningRules {
    /// The rules for a provider that says `caps` (`TaskItems::capabilities`).
    #[must_use]
    pub fn new(caps: Capabilities) -> Self {
        Self { caps, owner: None }
    }

    /// The rules for a store of `owner`: `board.delete` is for the owner only (a board is the owner's, and its tasks lose their place on it).
    #[must_use]
    pub fn with_owner(mut self, owner: PersonRef) -> Self {
        self.owner = Some(owner);
        self
    }
}

impl Decide<Ask<'_>> for PlanningRules {
    type Yes = Allowed;
    type No = Denied;

    fn decide(&self, ask: &Ask<'_>) -> Ruling<Allowed, Denied> {
        let command = ask.command;
        if command == REVERT_COMMAND || command == WATCH_COMMAND || command == READ_COMMAND {
            return Ruling::Yes(Allowed::new());
        }
        if is_known(command) && !self.caps.is_supported(command) {
            return Ruling::No(Denied::fixed("not-possible"));
        }
        if command == "board.delete" && self.owner.as_ref().is_some_and(|o| o != ask.who.person()) {
            return Ruling::No(Denied::fixed("not-owner"));
        }
        Ruling::Yes(Allowed::new())
    }
}

impl RightsRules for PlanningRules {
    fn hidden(
        &self,
        _who: &fs_kernel_interfaces::module::Context,
        _record: &str,
        _field: &str,
    ) -> Option<HiddenReason> {
        None
    }
}
