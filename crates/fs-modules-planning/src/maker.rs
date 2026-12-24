//! The maker of the planning module for a program that links it in.
//!
//! Pattern: Abstract Factory (`fs_rpc::Maker`, key = provider id) over the one [`build`]. It needs the module `person` made
//! first (the root learns the owner there); it holds no link to it. A due time without
//! a zone is shown in the zone of this computer ([`computer_zone`](crate::computer_zone)), as the module `event` does. The catalog is compiled in from copies inside the crate
//! (`data/`), each held byte for byte equal to the installed file by a test; the words (`data/texts/`) are packed from
//! `texts/` as the packaging step packs them, held by `tests/packed_texts.rs`.

use std::io;
use std::pin::Pin;

use fs_kernel_interfaces::object::Keyed;
use fs_rpc::{CatalogFile, Made, Maker, Start};

use crate::build::{build_over, open};
use crate::forms::PROVIDER;
use crate::root::Planning;
use crate::zone::computer_zone;

/// The files an installed module has in its folder, with its packed words (installed below `texts/`). The list is generated.
const CATALOG: &[CatalogFile] = &include!("../data/catalog.rs");

/// The maker of the module `planning` (always over its store, never over the sample data).
#[derive(Clone, Copy, Debug, Default)]
pub struct PlanningMaker;

/// The entry point every linked module has at its lib root: what a generated program lists.
#[must_use]
pub fn maker() -> Box<dyn Maker> {
    Box::new(PlanningMaker)
}

impl Keyed for PlanningMaker {
    fn key(&self) -> &str {
        PROVIDER
    }
}

impl Maker for PlanningMaker {
    fn needs(&self) -> &[&str] {
        &["person"]
    }

    fn catalog(&self) -> &'static [CatalogFile] {
        CATALOG
    }

    fn make(&self, start: Start) -> Pin<Box<dyn Future<Output = io::Result<Box<dyn Made>>> + '_>> {
        Box::pin(async move {
            let repo = open(&start).await?;
            let made: Box<dyn Made> = Box::new(build_over(repo, &start, computer_zone())?);
            Ok(made)
        })
    }
}

impl Made for Planning {}
