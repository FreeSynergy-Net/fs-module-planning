//! The maker of the planning module for a program that links it in.
//!
//! Pattern: Abstract Factory (`fs_rpc::Maker`, key = provider id) over the one [`build`]. It needs the module `person` made
//! first (the root learns the owner there); it holds no link to it. The catalog is compiled in from copies inside the crate
//! (`data/`), each held byte for byte equal to the installed file by a test.

use std::io;
use std::pin::Pin;

use fs_interfaces::object::Keyed;
use fs_rpc::{CatalogFile, Made, Maker, Start};

use crate::build::build;
use crate::forms::PROVIDER;
use crate::root::Planning;

/// The files an installed module has in its folder.
const CATALOG: [CatalogFile; 4] = [
    CatalogFile::new("commands.json", include_bytes!("../data/commands.json")),
    CatalogFile::new("forms.json", include_bytes!("../data/forms.json")),
    CatalogFile::new("settings.toml", include_bytes!("../data/settings.toml")),
    CatalogFile::new("types.bin", include_bytes!("../data/types.bin")),
];

/// The maker of the module `planning` (always over its store, never over the sample data).
#[derive(Clone, Copy, Debug, Default)]
pub struct PlanningMaker;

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
        &CATALOG
    }

    fn make(&self, start: Start) -> Pin<Box<dyn Future<Output = io::Result<Box<dyn Made>>> + '_>> {
        Box::pin(async move {
            let made: Box<dyn Made> = Box::new(build(&start).await?);
            Ok(made)
        })
    }
}

impl Made for Planning {}
