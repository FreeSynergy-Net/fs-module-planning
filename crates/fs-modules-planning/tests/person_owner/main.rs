//! The shipped path of the owner: the program asks the person service of the module person (the REAL binary, started by the
//! program itself through `ensure_single`), and "me" is made by that service at its start. Folders are temporary; every child and the
//! person service are ended at the end of the test, also when it fails.
#![cfg(unix)]

#[path = "../common/mod.rs"]
mod common;
mod home;

use std::time::{Duration, Instant};

use fs_interfaces::formsource_capnp::form_source;
use fs_interfaces::tasks_capnp::tasks;
use fs_person_service::COMMAND_CREATE;

use home::{Home, local};

/// P-owner 1/2: the shipped program starts and serves at once (`serve_late`), whether or not the person service of this computer
/// has made "me" at its start: the service of the registry (0.6.x) never births "me" itself (the person's first act does, `me.create`),
/// an older installed one (`modules/person/service`, looked for BEFORE the binary next to the program) still does, so the test must not
/// depend on which of them is found. `me.create` then yields the one person (`me-created` or, if the service made it, `me-exists`), and a
/// second `me.create` finds the same person (`me-exists`, no second write). (Without "me" the program still ends with `owner-no-me`:
/// that is shown with an owner that has none, not with the real person service.)
#[test]
fn the_program_starts_and_serves_with_the_me_the_person_service_made_at_its_start() {
    let home = Home::new();
    let mut child = home.command().spawn().unwrap();
    local(async {
        let until = Instant::now() + Duration::from_secs(30);
        // "Up" means: the socket accepts AND the heartbeat answers. The service opens its heartbeat as the first step after binding
        // (`Serving::with_heartbeat`, fs-rpc), but a caller can still be quicker than that one step, so both are waited for with the same limit
        // (the old test asked the heartbeat once, the moment the socket accepted, and was red when it was not there yet).
        loop {
            let served = fs_rpc::connect::<tasks::Client>(&home.planning_socket())
                .await
                .is_ok();
            if served
                && fs_rpc::ask_beat(&home.planning_socket(), Duration::from_secs(2))
                    .await
                    .is_ok()
            {
                break;
            }
            assert!(
                Instant::now() < until,
                "the program did not come up (socket accepts: {served}, heartbeat answers: no)"
            );
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    });
    assert!(child.try_wait().unwrap().is_none(), "it keeps serving");
    let create = |home: &Home| {
        local(async {
            // the program serves late, so the person service is waited for like the program itself
            let until = Instant::now() + Duration::from_secs(30);
            let c = loop {
                match fs_rpc::connect::<form_source::Client>(&home.person_socket()).await {
                    Ok(c) => break c,
                    Err(e) => {
                        assert!(
                            Instant::now() < until,
                            "the person service is not there: {e}"
                        );
                        tokio::time::sleep(Duration::from_millis(100)).await;
                    }
                }
            };
            // the service found decides: an older installed one takes no argument, since person 0.7.1 `me.create` asks the name of the first
            // person ("your name is needed"), so the name is only given when it is asked for
            let plain = common::invoke(&c.client, COMMAND_CREATE, "", &[]).await;
            if plain.failed && plain.detail.contains("your name is needed") {
                common::invoke(&c.client, COMMAND_CREATE, "", &[("name", "Test Owner")]).await
            } else {
                plain
            }
        })
    };
    let first = create(&home);
    assert!(!first.failed, "{}", first.detail);
    assert!(
        ["me-created", "me-exists"].contains(&first.text.as_str()),
        "{}",
        first.text
    );
    assert!(first.record.starts_with("urn:uuid:"), "{}", first.record);
    let again = create(&home);
    assert!(!again.failed, "{}", again.detail);
    assert_eq!(again.text, "me-exists");
    assert_eq!(again.record, first.record, "the same person");
    let _ = child.kill();
    let _ = child.wait();
}
