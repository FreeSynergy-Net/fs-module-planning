//! The service as the program runs it: the owner is read once before anything is bound or opened, and the heartbeat comes with the
//! serving (ADR 0104), on every system. A service is ended with the stop of ITS serving.
//!
//! Pattern: Scenario test over the composition root.

use std::ffi::OsString;
use std::path::Path;
use std::time::{Duration, Instant};

use fs_interfaces::owner::fake::{FixedOwner, NoOwner};
use fs_interfaces::owner::{LocalOwner, OwnerProblem};
use fs_modules_planning::socket_program;
#[cfg(unix)]
use fs_person_service::PersonServiceOwner;
#[cfg(unix)]
use fs_rpc::{RestartTimes, SingleTimes};

use crate::serve::{serve_waiting, serving, take_sample};
use crate::wait_owner::{OWNER_RETRY_EVERY, OWNER_RETRY_FOR};

/// Serve with `words` (a thread), wait until the heartbeat at `socket` answers, end the service, return its exit code.
fn serve_until_alive(words: Vec<OsString>, socket: &Path) -> i32 {
    let serving = serving();
    let stop = serving.stop.clone();
    let service = std::thread::spawn(move || {
        let owner = FixedOwner(fs_objects::testing::owner());
        let times = (OWNER_RETRY_EVERY, OWNER_RETRY_FOR);
        serve_waiting(words, &owner, &mut std::io::sink(), times, serving)
    });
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
    stop.request();
    let code = service.join().unwrap();
    assert!(alive, "the heartbeat did not answer (exit code {code})");
    code
}

/// The sample service answers `ask_beat` with `alive`; no `cfg(unix)`: this test runs on the Windows runner too.
#[test]
fn the_sample_service_has_a_heartbeat_on_every_system() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    let socket = dir.path().join("planning-sample.sock");
    let words = vec![
        "serve".into(),
        "--sample".into(),
        "--socket".into(),
        socket.clone().into(),
    ];
    assert_eq!(serve_until_alive(words, &socket), 0);
}

/// The real path (the store is opened after the heartbeat started) answers `alive` too.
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
    assert_eq!(serve_until_alive(words, &socket), 0);
}

fn args(dir: &Path) -> Vec<OsString> {
    vec![
        "serve".into(),
        "--socket".into(),
        dir.join("planning.sock").into(),
        "--data".into(),
        dir.join("data").into(),
    ]
}

/// The exit code and the words on stderr of a service that is expected to end by itself.
fn ends(words: Vec<OsString>, owner: &dyn LocalOwner) -> (i32, String) {
    let times = (Duration::from_millis(5), Duration::from_millis(20));
    let mut err = Vec::new();
    let code = serve_waiting(words, owner, &mut err, times, serving());
    (code, String::from_utf8(err).unwrap())
}

/// Without a "me" the service does not start and says `owner-no-me`; nothing is bound or opened.
#[test]
fn no_owner_means_the_service_does_not_start_and_says_owner_no_me() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    let owner = NoOwner(OwnerProblem::NoMe {
        hint: "create the person \"me\" in the module person".into(),
    });
    let (code, text) = ends(args(dir.path()), &owner);
    assert_eq!(code, 1, "{text}");
    assert!(text.contains("owner-no-me"), "{text}");
    assert!(!dir.path().join("planning.sock").exists());
    assert!(!dir.path().join("data").exists());
}

#[test]
fn help_needs_no_owner() {
    let owner = NoOwner(OwnerProblem::NoMe { hint: "x".into() });
    assert_eq!(ends(vec!["--help".into()], &owner), (0, String::new()));
}

/// A module person that cannot be reached (no program to start) is `owner-unreachable` with the socket as the reason, and nothing
/// is bound or opened.
#[cfg(unix)]
#[test]
fn an_unreachable_module_person_stops_the_service_with_its_reason() {
    let ms = Duration::from_millis;
    let times = SingleTimes {
        handshake: RestartTimes {
            call: ms(300),
            stop: ms(500),
            start: ms(800),
        },
        overall: Duration::from_secs(4),
        ..SingleTimes::default()
    };
    let dir = tempfile::Builder::new().prefix("po").tempdir().unwrap();
    let owner = PersonServiceOwner::new(dir.path().join("p.sock"), dir.path().join("none"))
        .with_times(times);
    let (code, text) = ends(args(dir.path()), &owner);
    assert_eq!(code, 1, "{text}");
    assert!(text.contains("owner-unreachable"), "{text}");
    assert!(
        text.contains("p.sock"),
        "the reason names the socket: {text}"
    );
    assert!(!dir.path().join("planning.sock").exists());
    assert!(!dir.path().join("data").exists());
}

#[test]
fn the_word_sample_is_taken_out_and_gives_its_own_socket() {
    let (sample, rest) = take_sample(vec!["serve".into(), "--sample".into()]);
    assert!(sample);
    assert_eq!(rest, vec![OsString::from("serve")]);
    assert_eq!(socket_program(true), "planning-sample");
    assert_eq!(socket_program(false), "planning");
}
