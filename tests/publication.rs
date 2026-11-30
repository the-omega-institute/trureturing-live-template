use chrono::{TimeZone, Utc};
use live_harness::{Error, Result, publication::*};
use reqwest::Method;
use serde_json::{Value, json};
use std::sync::Mutex;
struct Fake {
    reads: Mutex<Vec<Value>>,
    writes: Mutex<Vec<String>>,
}
impl Api for Fake {
    fn get(&self, _: &str, _: &[(&str, String)]) -> Result<Reading> {
        let mut reads = self.reads.lock().unwrap();
        if reads.is_empty() {
            return Err(Error::Source("GitHub HTTP 404".into()));
        }
        Ok(Reading {
            value: reads.remove(0),
            next: false,
        })
    }
    fn write(&self, path: &str, _: Value, _: Method) -> Result<Value> {
        self.writes.lock().unwrap().push(path.into());
        Ok(json!({"sha":"published"}))
    }
}
fn api(reads: Vec<Value>) -> Fake {
    Fake {
        reads: Mutex::new(reads),
        writes: Mutex::new(vec![]),
    }
}
fn head(s: &str) -> Value {
    json!({"object":{"sha":s}})
}
#[test]
fn human_branch_is_never_overwritten() {
    let a = api(vec![
        head("old"),
        json!({"message":"Human work","parents":[]}),
    ]);
    assert!(
        PointerPublisher::default()
            .publish(
                &a,
                "org/repo",
                "live-data",
                "Live data: ",
                "Live data: now",
                &[]
            )
            .is_err()
    );
    assert!(a.writes.lock().unwrap().is_empty());
}
#[test]
fn parented_branch_is_never_overwritten() {
    let a = api(vec![
        head("old"),
        json!({"message":"Live data: old","parents":[{}]}),
    ]);
    assert!(
        PointerPublisher::default()
            .publish(
                &a,
                "org/repo",
                "live-data",
                "Live data: ",
                "Live data: now",
                &[]
            )
            .is_err()
    );
}
#[test]
fn concurrent_writer_aborts_before_ref_update() {
    let a = api(vec![
        head("old"),
        json!({"message":"Live data: old","parents":[]}),
        head("other"),
    ]);
    assert!(
        PointerPublisher::default()
            .publish(
                &a,
                "org/repo",
                "live-data",
                "Live data: ",
                "Live data: now",
                &[("live.json", "{}".into())]
            )
            .is_err()
    );
    assert_eq!(a.writes.lock().unwrap().len(), 2);
}
#[test]
fn owned_pointer_updates_and_later_writer_is_detected() {
    let a = api(vec![
        head("old"),
        json!({"message":"Live data: old","parents":[]}),
        head("old"),
        head("other"),
    ]);
    let mut p = PointerPublisher::default();
    p.publish(
        &a,
        "org/repo",
        "live-data",
        "Live data: ",
        "Live data: now",
        &[],
    )
    .unwrap();
    assert!(
        p.publish(
            &a,
            "org/repo",
            "live-data",
            "Live data: ",
            "Live data: later",
            &[]
        )
        .is_err()
    );
    assert_eq!(a.writes.lock().unwrap().len(), 3);
}
#[test]
fn source_branch_cannot_be_publication_pointer() {
    for branch in ["main", "dev", "../main", ""] {
        let a = api(vec![]);
        assert!(
            PointerPublisher::default()
                .publish(&a, "org/repo", branch, "Live: ", "Live: now", &[])
                .is_err()
        );
    }
}
#[test]
fn hourly_window_excludes_current_and_counts_successes() {
    let now = Utc.with_ymd_and_hms(2026, 12, 1, 0, 0, 0).unwrap();
    let rows = vec![
        json!({"id":1,"conclusion":"success","updated_at":"2026-11-30T23:00:00Z"}),
        json!({"id":2,"conclusion":"success","updated_at":"2026-11-30T23:59:00Z"}),
        json!({"id":3,"conclusion":"failure","updated_at":"2026-11-30T23:59:00Z"}),
    ];
    assert_eq!(recent_successes(&rows, now, Some(2)), 1);
}
#[test]
fn recovery_uses_immutable_blob_when_contents_is_large() {
    use base64::{Engine, engine::general_purpose::STANDARD};
    let a = api(vec![
        json!({"encoding":"none","sha":"blob"}),
        json!({"content":STANDARD.encode(b"{\"schema\":\"test\"}")}),
    ]);
    assert_eq!(
        recovery(&a, "org/repo", "live-data", "state.json").unwrap()["schema"],
        "test"
    );
}
