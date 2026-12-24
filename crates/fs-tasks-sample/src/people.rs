//! The people of the sample tasks: taken from the person directory sample, never written down here.
//!
//! Pattern: Adapter (stub) over `fs_kernel_person_directory::{sample_ref, sample_name, sample_address}`: the ONE place of the
//! sample names and addresses; a task only holds the reference (the actor IRI) and the name the directory shows.

use fs_kernel_person_directory::{sample_address, sample_name, sample_ref};
use fs_kernel_types::BasicValue;
use fs_module_planning_tasks_core::model::{ActorType, Task};

/// Entry `n` of the person directory sample is responsible for `task` (role `chair`): its reference as the actor IRI,
/// its name, its address (`mailto:`), as the directory has them.
///
/// # Panics
/// If `n` is not an entry of the sample (a typo in this crate).
pub(crate) fn assign(task: &mut Task, n: u8) {
    let who = sample_ref(n).expect("an entry of the person sample");
    let name = sample_name(n).expect("an entry of the person sample");
    let key = task.assign_actor(&who.id.canonical(), ActorType::Person, name);
    if let (Some(address), Some(p)) = (sample_address(n), task.participants.get_mut(&key)) {
        p.calendar_address = Some(address.into());
        p.email = address.strip_prefix("mailto:").map(Into::into);
    }
}

/// The person that owns the sample data: entry 1 of the person directory sample (a person, not a profile).
///
/// # Panics
/// Never: entry 1 is in the sample.
#[must_use]
pub fn sample_owner() -> fs_kernel_types::PersonRef {
    sample_ref(1).expect("an entry of the person sample")
}
