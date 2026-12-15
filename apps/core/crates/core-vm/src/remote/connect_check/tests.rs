use std::cell::Cell;

use serde_json::json;

use super::*;

fn good() -> Value {
    json!({ "lan": { "ok": true, "ms": 18 }, "relay": { "state": "online", "ms": 142 }, "push": { "ok": true } })
}

#[test]
fn run_check_returns_first_good_reply() {
    let calls = Cell::new(0);
    let out = run_check(
        || {
            calls.set(calls.get() + 1);
            Some(good())
        },
        |_| {},
        || false,
    );
    assert_eq!(out.map(|s| s.warn), Some(false));
    assert_eq!(calls.get(), 1);
}

#[test]
fn run_check_retries_then_gives_up() {
    let calls = Cell::new(0);
    let sleeps = Cell::new(0);
    let out = run_check(
        || {
            calls.set(calls.get() + 1);
            Some(json!({ "nope": true }))
        },
        |ms| {
            assert_eq!(ms, CHECK_RETRY_MS);
            sleeps.set(sleeps.get() + 1);
        },
        || false,
    );
    assert!(out.is_none());
    assert_eq!((calls.get(), sleeps.get()), (3, 2));
}

#[test]
fn run_check_recovers_after_a_failure_and_stops_when_aborted() {
    let n = Cell::new(0);
    let out = run_check(
        || {
            n.set(n.get() + 1);
            (n.get() > 1).then(good)
        },
        |_| {},
        || false,
    );
    assert!(out.is_some());
    let called = Cell::new(false);
    let out = run_check(
        || {
            called.set(true);
            Some(good())
        },
        |_| {},
        || true,
    );
    assert!(out.is_none() && !called.get());
}
