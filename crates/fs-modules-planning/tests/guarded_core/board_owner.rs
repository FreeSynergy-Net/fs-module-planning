//! `board.delete` is for the owner of the store only: another person is refused with 403 before `apply` runs, the owner may.
//!
//! Pattern: Scenario test over the Strategy `PlanningRules` (the wrapper `Guarded` asks it; two persons on the same store).

use fs_kernel_interfaces::module::Actor;
use fs_kernel_way::Caller as Peer;
use fs_module_planning::PlanningCore;
use fs_rpc::{Guarded, Ports};
use tokio::task::LocalSet;

use super::fixture::world;
use super::{OWNER, open, person};

const OTHER: &str = "urn:uuid:018f3a52-7c1e-7b3a-9d4e-5a6b7c8d9e99";

#[tokio::test(flavor = "current_thread")]
async fn only_the_owner_may_delete_a_board() {
    LocalSet::new()
        .run_until(async {
            let w = world().await;
            for (who, ok) in [(OTHER, false), (OWNER, true)] {
                let ports = Ports::new(|_: &Peer| Actor::Person, move |_: &Peer| Some(person(who)));
                let mut g = Guarded::new(PlanningCore::new(w.repo.clone()), ports);
                let client = open(&mut g);
                let made =
                    super::common::invoke(&client, "board.create", "", &[("name", "mine")]).await;
                // creating a board is not restricted
                assert!(!made.failed, "{made:?}");
                let a = super::common::invoke(&client, "board.delete", &made.record, &[]).await;
                if ok {
                    assert!(!a.failed, "the owner may delete: {a:?}");
                } else {
                    assert!(a.failed && a.kind == "form-source-forbidden", "{a:?}");
                    // and the board is still there
                    let rows = super::common::page(&client, "rows@1.1.0", "boards")
                        .await
                        .unwrap();
                    assert!(
                        rows.iter()
                            .any(|r| super::common::field(r, "label") == "mine")
                    );
                }
            }
        })
        .await;
}
