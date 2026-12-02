//! The heartbeat of the service (ADR 0104): the program starts it with `Serving::with_heartbeat` of fs-rpc, on every system.
//! The service runs in this process on its own thread and is ended with `stop_self`; the two tests take turns (one stop flag).
//! Pattern: Template method under test - the heartbeat comes with the serving, nothing in this module starts it.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use fs_modules_planning::serve_with;

/// One service at a time: `stop_self` is a flag of the process.
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

/// Serve with `words` (a thread), wait until the heartbeat at `socket` answers, end the service, return its exit code.
fn serve_until_alive(
    words: Vec<std::ffi::OsString>,
    owner: fs_interfaces::owner::fake::FixedOwner,
    socket: &std::path::Path,
) -> i32 {
    let _turn = ONE_AT_A_TIME
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let service = std::thread::spawn(move || serve_with(words, &owner, &mut std::io::sink()));
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let until = Instant::now() + Duration::from_secs(30);
    let alive = runtime.block_on(async {
        loop {
            if fs_rpc::ask_beat(socket, Duration::from_secs(2))
                .await
                .is_ok()
            {
                return true;
            }
            if Instant::now() > until || service.is_finished() {
                return false;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    });
    fs_rpc::stop_self();
    let code = service.join().unwrap();
    assert!(alive, "the heartbeat did not answer (exit code {code})");
    code
}

/// The sample service answers `ask_beat` with `alive`; no `cfg(unix)`: this test runs on the Windows runner too.
#[test]
fn the_sample_service_has_a_heartbeat_on_every_system() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    let words = vec![
        "serve".into(),
        "--sample".into(),
        "--socket".into(),
        dir.path().join("planning-sample.sock").into(),
    ];
    let owner = fs_interfaces::owner::fake::FixedOwner(fs_objects::testing::owner());
    let code = serve_until_alive(words, owner, &dir.path().join("planning-sample.sock"));
    assert_eq!(code, 0);
}

/// The real path (the store is opened after the heartbeat started) answers `alive` too.
#[cfg(unix)]
#[test]
fn the_service_with_a_store_has_a_heartbeat() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    let socket = dir.path().join("planning.sock");
    let words = vec![
        "serve".into(),
        "--socket".into(),
        socket.clone().into(),
        "--data".into(),
        dir.path().join("data").into(),
    ];
    let owner = fs_interfaces::owner::fake::FixedOwner(fs_objects::testing::owner());
    let code = serve_until_alive(words, owner, &socket);
    assert_eq!(code, 0);
}
