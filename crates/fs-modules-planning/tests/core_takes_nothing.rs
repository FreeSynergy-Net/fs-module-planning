//! The library takes nothing from its process (cut CUT-linked-stage1 §2): no program start, no environment variable, no user or
//! process id, no static, no `process::exit`, no clock of its own, no question to another module. That code stands in the
//! composition root (`main.rs`, `service/`).
//!
//! Pattern: Specification (a list of forbidden words held against every source file of the library); counter-proof: the same check
//! finds them in the files of the composition root. Deviation: it reads words, not the syntax tree, so it cannot see what a
//! dependency does (`fs-tasks-core` reads the system clock itself).

use std::path::{Path, PathBuf};

const FORBIDDEN: [&str; 25] = [
    "env",
    "process",
    "static",
    "thread_local",
    "lazy_static",
    "OnceLock",
    "LazyLock",
    "OnceCell",
    "libc",
    "rustix",
    "nix",
    "getuid",
    "geteuid",
    "getpid",
    "SystemTime",
    "default_socket",
    "default_data_dir",
    "OsUserIsPerson",
    "ServerOptions",
    "CommandStarter",
    "ensure_single",
    "Command::new",
    "LocalOwner",
    "fs_person_service",
    "run_until_signal_serving",
];

/// What belongs to a composition root, relative to the source folder.
const ROOTS: [&str; 3] = ["main.rs", "bin_fixed_owner.rs", "service"];

/// The forbidden words of `source`; comments, `'static` and the compile-time `env!` are no reads.
fn found(source: &str) -> Vec<&'static str> {
    let mut hits = Vec::new();
    for line in source.lines() {
        let code = line.split("//").next().unwrap_or_default();
        let code = code.replace("'static", "").replace("env!", "");
        // text between quotes is data, not a read (`"in-process"`)
        let code: String = code.split('"').step_by(2).collect::<Vec<_>>().join(" ");
        for word in code.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == ':')) {
            let parts = word.split("::");
            hits.extend(
                FORBIDDEN
                    .iter()
                    .filter(|f| **f == word || parts.clone().any(|p| p == **f)),
            );
        }
    }
    hits
}

fn sources(dir: &Path, skip: &[&str], into: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        // the test files of the library are no part of it
        if skip.contains(&name.as_str()) || name.ends_with("_tests.rs") {
            continue;
        }
        if path.is_dir() {
            sources(&path, skip, into);
        } else {
            into.push(path);
        }
    }
}

#[test]
fn the_library_reads_nothing_of_its_process() {
    let mut files = Vec::new();
    sources(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &ROOTS,
        &mut files,
    );
    assert!(files.len() > 30, "the sources were not found: {files:?}");
    for file in files {
        let source = std::fs::read_to_string(&file).unwrap();
        assert_eq!(found(&source), Vec::<&str>::new(), "{}", file.display());
    }
}

#[test]
fn the_check_sees_what_a_composition_root_does() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let read = |name: &str| found(&std::fs::read_to_string(src.join(name)).unwrap());
    assert!(read("main.rs").contains(&"process"));
    assert!(read("main.rs").contains(&"env"));
    // the start is the shell's now (`serve_late`); the root still names the owner source it asks for "me" (the shell's `installation_source`)
    assert!(
        std::fs::read_to_string(src.join("main.rs"))
            .unwrap()
            .contains("installation_source")
    );
    for planted in [
        "static X: u8 = 0;",
        "let h = std::env::var(\"HOME\");",
        "std::process::exit(1);",
        "let t = std::time::SystemTime::now();",
    ] {
        assert!(!found(planted).is_empty(), "{planted}");
    }
}
