//! `catalog/types.bin` is the type catalog of the module in the wire form of `types.capnp`: the file equals what the code writes,
//! it reads back to the same description, and every field is one that the service really serves.
//!
//! Pattern: Golden file test – the checked-in file is the expectation; `FS_BLESS=1` renews it, nothing else does.

use std::path::PathBuf;

use fs_kernel_types::DescribesType as _;
use fs_module_planning::{TASK, TaskType, read_type_catalog, type_catalog_bytes};

fn file() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../catalog/types.bin")
}

#[test]
fn the_file_is_what_the_code_writes() {
    let bytes = type_catalog_bytes();
    if std::env::var_os("FS_BLESS").is_some() {
        std::fs::write(file(), &bytes).unwrap();
    }
    let on_disk =
        std::fs::read(file()).expect("catalog/types.bin is missing: FS_BLESS=1 creates it");
    assert!(
        on_disk == bytes,
        "catalog/types.bin differs from the catalog of the code: FS_BLESS=1 renews it"
    );
    assert_eq!(
        type_catalog_bytes(),
        bytes,
        "canonical: the same catalog is the same bytes"
    );
}

#[test]
fn it_reads_back_to_the_description_of_the_module() {
    let registry = read_type_catalog(&std::fs::read(file()).unwrap()).unwrap();
    assert_eq!(registry.len(), 1);
    let read = registry.get(TASK).expect("the task type");
    let described = TaskType::describe();
    assert_eq!(read.name, described.name);
    assert_eq!(read.program, "planning");
    assert_eq!(read.standard, described.standard);
    assert_eq!(read.label, "planning.task");
    assert_eq!(read.fields.len(), described.fields.len());
    for (a, b) in read.fields.iter().zip(&described.fields) {
        assert_eq!(
            (
                &a.name,
                a.basic,
                a.multiple,
                a.read_only,
                &a.label,
                &a.target,
                &a.choices
            ),
            (
                &b.name,
                b.basic,
                b.multiple,
                b.read_only,
                &b.label,
                &b.target,
                &b.choices
            )
        );
    }
}

#[test]
fn only_fields_the_service_serves_are_described() {
    // the facts the form `cards-in-columns` maps (`catalog/forms.json`) are the fields of the task the service serves
    let forms: serde_json::Value =
        serde_json::from_str(include_str!("../../../catalog/forms.json")).unwrap();
    let served = forms[0]["fields"].as_object().unwrap();
    for f in TaskType::describe().fields {
        assert!(
            served.contains_key(&f.name),
            "{} is not served by the form",
            f.name
        );
        assert!(f.label.starts_with("planning.task."), "{}", f.label);
    }
}

#[test]
fn a_damaged_file_is_an_error_not_a_catalog() {
    let mut bytes = type_catalog_bytes();
    bytes.truncate(bytes.len() / 2);
    assert!(read_type_catalog(&bytes).is_err());
    assert!(read_type_catalog(&[]).is_err());
}
