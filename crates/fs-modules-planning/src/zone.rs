//! The zone of this computer, in which a due time without a zone is shown.
//!
//! Pattern: Adapter over jiff's `TimeZone::system` (`$TZ`, else `/etc/localtime`). Deviation: it reads the process, so only a
//! composition root calls it (the service, the maker of a linked program, as in the module `event`); [`crate::build_over`] takes
//! the zone as a value. The setting `fs.time.zone` replaces it once a module reads the settings.

use fs_module_planning_tasks_core::Zone;
use jiff::tz::TimeZone;

/// The IANA zone of this computer; `None` when it has no name (then such a due time is shown as its day).
#[must_use]
pub fn computer_zone() -> Option<Zone> {
    Zone::parse(TimeZone::system().iana_name()?).ok()
}
