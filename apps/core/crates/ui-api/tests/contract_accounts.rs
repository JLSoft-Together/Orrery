#[allow(dead_code)]
mod common;
#[allow(dead_code)]
mod rd;

use rd::{assert_rows, assert_same, check_fixtures, record, run_pairs, s, Row, Step};
use serde_json::{json, Value};
use ui_api::accounts::*;
use ui_api::git::fwd::NoArgs;
use ui_api::wire::StrArg;

fn steps() -> Vec<Step> {
    vec![
        s("ccm:accounts-list", json!([])),
        s("ccm:accounts-add", json!(["claude"])),
        s("ccm:accounts-add", json!(["bogus"])),
        s("ccm:accounts-add", json!([null])),
        s("ccm:accounts-list", json!([])),
        s("ccm:accounts-relogin", json!(["claude", "system"])),
        s("ccm:accounts-relogin", json!(["codex", "missing"])),
        s("ccm:accounts-relogin", json!(["bogus", "x"])),
        s("ccm:accounts-cancel", json!(["claude", "missing"])),
        s("ccm:accounts-cancel", json!(["claude", null])),
        s("ccm:accounts-pick", json!(["claude", "system"])),
        s("ccm:accounts-pick", json!(["claude", "ghost"])),
        s("ccm:accounts-pick", json!(["codex", "auto"])),
        s("ccm:accounts-pick", json!(["bogus", "auto"])),
        s("ccm:accounts-remove", json!(["claude", "system", []])),
        s("ccm:accounts-remove", json!(["claude", "ghost", []])),
        s("ccm:accounts-remove", json!(["codex", "ghost", ["ghost"]])),
        s("ccm:accounts-remove", json!(["codex", null, []])),
        s("ccm:accounts-list", json!([])),
    ]
}

fn table() -> Vec<Row> {
    vec![
        row!("ccm:accounts-list", NoArgs, CliAccounts),
        row!("ccm:accounts-add", StrArg, Option<CliAccountAdded>),
        row!("ccm:accounts-relogin", AccountsRefReq, CliAccountResult),
        row!("ccm:accounts-cancel", AccountsRefReq, CliAccountResult),
        row!("ccm:accounts-pick", AccountsPickReq, CliAccountResult),
        row!("ccm:accounts-remove", AccountsRemoveReq, CliAccountResult),
    ]
}

fn inline() -> Vec<(&'static str, Value, Value)> {
    let groups = json!({
        "claude": {"pick": "auto", "list": [
            {"id": "system", "email": null, "plan": null, "loggedIn": false, "homeKey": "k0"},
            {"id": "a1", "email": "dev@example.com", "plan": "max", "loggedIn": true, "homeKey": "k1", "loginExpiresAt": 1700000000000.0}
        ]},
        "codex": {"pick": "system", "list": [{"id": "system", "email": "x@example.com", "plan": "plus", "loggedIn": true, "homeKey": "k2"}]}
    });
    vec![
        ("ccm:accounts-list", json!([]), groups),
        ("ccm:accounts-add", json!(["claude"]), json!({"id": "a2"})),
        ("ccm:accounts-remove", json!(["claude", "a1", ["a1"]]), json!({"ok": false, "error": "busy"})),
        ("ccm:accounts-remove", json!(["claude", "a1", []]), json!({"ok": true})),
    ]
}

#[test]
fn typed_handlers_match_the_old_ones() {
    let outs = run_pairs(&steps(), false, ui_api::accounts::register);
    assert_same(&outs);
    record(&outs);
}

#[test]
fn fixtures_roundtrip_through_the_typed_structs() {
    let checked = check_fixtures(&table(), &inline());
    assert!(checked >= 6, "only {checked} fixtures");
}

#[test]
fn every_accounts_channel_has_a_typed_row() {
    assert_rows(ui_api::accounts::channels(), &table(), 6);
}
