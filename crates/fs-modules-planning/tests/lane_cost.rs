//! The cost fields of a lane over the service: `lane.set-measure` and `lane.clear-measure`, the fields `multiplier`, `value`, `time` of the
//! lane record, and the computed `rollup` (estimates of the lane's tasks and subtasks times the multiplier; what cannot be planned is said).
//!
//! Pattern: Contract test (the rows of the cut CUT-lane-object-color-2026-12-23, slice 2).
#![cfg(unix)]

mod common;

use common::{call, field, page, serve_repo};
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_module_planning_tasks_core::model::Relation;
use fs_module_planning_tasks_core::{Boards, Task, TaskItems};
use tokio::task::LocalSet;

type Rows = Vec<(String, String, Vec<(String, String)>)>;

async fn lanes(source: &form_source::Client) -> Rows {
    page(source, "rows@1.1.0", "lanes:column:work")
        .await
        .unwrap()
}

fn lane<'a>(rows: &'a Rows, id: &str) -> &'a (String, String, Vec<(String, String)>) {
    rows.iter().find(|r| r.0 == id).unwrap()
}

fn task(uid: &str, estimate: Option<&str>, children: &[&str]) -> Task {
    let mut t = Task::new(uid);
    t.uid = uid.into();
    t.progress = Some("needs-action".into());
    t.estimated_duration = estimate.map(str::to_owned);
    for c in children {
        t.relate(c, Relation::Child);
    }
    t
}

#[tokio::test(flavor = "current_thread")]
async fn the_fields_are_set_read_back_canonical_and_cleared() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(Box::pin(async {
            let (socket, _stop, repo) = serve_repo(dir.path()).await;
            let source = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            repo.board_create("work", None).await.unwrap();
            let s = &source.client;
            let set = |name: &'static str, measure: &'static str| async move {
                let args = [("board", "work"), ("name", name), ("measure", measure)];
                call(s, "lane.set-measure", "doing", &args).await
            };
            set("multiplier", "1.50 ucum:1").await.unwrap();
            set("value", "40 iso4217:EUR").await.unwrap();
            set("time", "2 ucum:h").await.unwrap();
            let rows = lanes(s).await;
            let doing = lane(&rows, "doing");
            assert_eq!(field(doing, "multiplier"), "1.50 ucum:1");
            assert_eq!(field(doing, "value"), "40 iso4217:EUR");
            assert_eq!(field(doing, "time"), "2 ucum:h");
            assert_eq!(
                field(lane(&rows, "todo"), "multiplier"),
                "",
                "only that lane"
            );
            let args = [("board", "work"), ("name", "time")];
            call(s, "lane.clear-measure", "doing", &args).await.unwrap();
            let rows = lanes(s).await;
            assert_eq!(field(lane(&rows, "doing"), "time"), "");
            assert_eq!(
                field(lane(&rows, "doing"), "value"),
                "40 iso4217:EUR",
                "only that field"
            );
        }))
        .await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_bad_measure_name_or_sign_is_refused_and_nothing_is_written() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(Box::pin(async {
            let (socket, _stop, repo) = serve_repo(dir.path()).await;
            let source = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            repo.board_create("work", None).await.unwrap();
            let s = &source.client;
            let cases = [
                ("multiplier", "lots ucum:1"),
                ("multiplier", "1.5"),
                ("multiplier", "0 ucum:1"),
                ("multiplier", "-1 ucum:1"),
                ("value", "-1 iso4217:EUR"),
                ("time", "-2 ucum:h"),
                ("cost", "1 ucum:1"),
            ];
            for (name, measure) in cases {
                let args = [("board", "work"), ("name", name), ("measure", measure)];
                let (kind, why) = call(s, "lane.set-measure", "doing", &args)
                    .await
                    .unwrap_err();
                assert_eq!(kind, "form-source-bad-arguments", "{name} {measure}: {why}");
            }
            let args = [("board", "work"), ("name", "time"), ("measure", "0 ucum:h")];
            call(s, "lane.set-measure", "doing", &args).await.unwrap();
            let args = [("board", "work"), ("name", "time"), ("measure", "1 ucum:h")];
            let (kind, _) = call(s, "lane.set-measure", "nowhere", &args)
                .await
                .unwrap_err();
            assert_eq!(kind, "form-source-unknown-record");
            let rows = lanes(s).await;
            assert!(
                rows.iter()
                    .all(|r| field(r, "multiplier").is_empty() && field(r, "value").is_empty())
            );
        }))
        .await;
}

#[tokio::test(flavor = "current_thread")]
async fn the_rollup_counts_subtasks_times_the_multiplier_and_says_what_it_could_not_plan() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(Box::pin(async {
            let (socket, _stop, repo) = serve_repo(dir.path()).await;
            let source = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            repo.board_create("work", None).await.unwrap();
            let s = &source.client;
            // top (1 h) has the subtask mid (30 min) that has leaf (no estimate); the subtask leaf2 stands in another lane
            repo.create(task("top", Some("PT1H"), &["mid"]))
                .await
                .unwrap();
            repo.create(task("mid", Some("PT30M"), &["leaf"]))
                .await
                .unwrap();
            repo.create(task("leaf", None, &[])).await.unwrap();
            let rows = lanes(s).await;
            let todo = lane(&rows, "todo");
            assert_eq!(field(todo, "count"), "3");
            assert_eq!(
                field(todo, "rollup"),
                "5400 ucum:s",
                "1 h + 30 min, the leaf has none"
            );
            assert_eq!(
                field(todo, "note"),
                "1 task(s) without an estimate are not in the total"
            );
            assert_eq!(
                field(lane(&rows, "doing"), "rollup"),
                "0 ucum:s",
                "an empty lane is zero"
            );
            let args = [
                ("board", "work"),
                ("name", "multiplier"),
                ("measure", "1.5 ucum:1"),
            ];
            call(s, "lane.set-measure", "todo", &args).await.unwrap();
            assert_eq!(
                field(lane(&lanes(s).await, "todo"), "rollup"),
                "8100.0 ucum:s",
                "5400 x 1.5, exact"
            );
            let rate = [
                ("board", "work"),
                ("name", "multiplier"),
                ("measure", "40 iso4217:EUR"),
            ];
            call(s, "lane.set-measure", "todo", &rate).await.unwrap();
            let rows = lanes(s).await;
            let todo = lane(&rows, "todo");
            assert_eq!(
                field(todo, "rollup"),
                "",
                "a rate is not planned here, and is never shown as zero"
            );
            assert!(
                field(todo, "note").contains("not built"),
                "{}",
                field(todo, "note")
            );
        }))
        .await;
}

async fn stored(
    repo: &std::sync::Arc<fs_module_planning_tasks_core::TaskRepo>,
    id: &str,
) -> fs_module_planning_tasks_core::model::Column {
    let board = repo.boards().await.unwrap().remove(0).board;
    board.columns.into_iter().find(|c| c.id == id).unwrap()
}

#[tokio::test(flavor = "current_thread")]
async fn each_sign_and_unit_rule_refuses_alone_leaving_the_lane_as_it_was_and_the_edges_pass() {
    use fs_module_planning_tasks_core::model::LaneCostField as F;
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(Box::pin(async {
            let (socket, _stop, repo) = serve_repo(dir.path()).await;
            let source = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            repo.board_create("work", None).await.unwrap();
            let s = &source.client;
            let set = |name: &'static str, measure: &'static str| async move {
                let args = [("board", "work"), ("name", name), ("measure", measure)];
                call(s, "lane.set-measure", "doing", &args).await
            };
            set("multiplier", "2 ucum:1").await.unwrap();
            let kept = stored(&repo, "doing").await;
            // one rule at a time: zero multiplier, negative multiplier, negative value, negative time, a multiplier in a unit that is no factor and no currency
            let refused = [
                ("multiplier", "0 ucum:1"),
                ("multiplier", "-0.5 ucum:1"),
                ("value", "-1 iso4217:EUR"),
                ("time", "-1 ucum:h"),
                ("multiplier", "2 ucum:h"),
                ("multiplier", "2 rec20:KGM"),
            ];
            for (name, measure) in refused {
                let (kind, why) = set(name, measure).await.unwrap_err();
                assert_eq!(kind, "form-source-bad-arguments", "{name} {measure}: {why}");
                assert_eq!(
                    stored(&repo, "doing").await,
                    kept,
                    "{name} {measure}: the lane changed"
                );
            }
            // the edges pass: zero value, zero time, a small positive factor, a rate in a currency
            set("value", "0 iso4217:EUR").await.unwrap();
            set("time", "0 ucum:h").await.unwrap();
            set("multiplier", "0.01 ucum:1").await.unwrap();
            let lane = stored(&repo, "doing").await;
            assert_eq!(
                lane.measure_text(F::Value).as_deref(),
                Some("0 iso4217:EUR")
            );
            assert_eq!(lane.measure_text(F::Time).as_deref(), Some("0 ucum:h"));
            assert_eq!(
                lane.measure_text(F::Multiplier).as_deref(),
                Some("0.01 ucum:1")
            );
            set("multiplier", "40 iso4217:EUR").await.unwrap();
            assert_eq!(
                stored(&repo, "doing")
                    .await
                    .measure_text(F::Multiplier)
                    .as_deref(),
                Some("40 iso4217:EUR")
            );
        }))
        .await;
}
