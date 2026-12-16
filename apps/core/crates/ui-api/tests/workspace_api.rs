#[allow(dead_code)]
mod common;

use core_desk::{Ctx, Desk, DeskEnv, DeskError, DeskIo};
use core_vm::workspace::layouts::LayoutDraft;
use core_vm::workspace::restore::RestoreMode;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use ui_api::cmdhist::CmdHistEntry;
use ui_api::error::{ErrorCode, UiError};
use ui_api::workspace::{history, layouts, restore, SaveOutcome, WorkspaceLink};

struct NoHost;

impl DeskIo for NoHost {
    fn emit(&self, _: &str, _: Value) {}

    fn host(&self, _: u64, _: &str, _: Value) -> Result<Value, DeskError> {
        Ok(Value::Null)
    }
}

struct Link {
    desk: Desk,
    prefs: Mutex<HashMap<String, String>>,
    calls: Mutex<Vec<String>>,
    dir: PathBuf,
}

fn link(name: &str) -> Link {
    let dir = common::tmp(name);
    std::fs::create_dir_all(&dir).unwrap();
    let env = DeskEnv { data_dir: dir.clone(), ..DeskEnv::default() };
    let desk = Desk::standard(&env);
    Link { desk, prefs: Mutex::new(HashMap::new()), calls: Mutex::new(Vec::new()), dir }
}

impl WorkspaceLink for Link {
    fn call(&self, channel: &str, args: Vec<Value>) -> Result<Value, UiError> {
        self.calls.lock().unwrap().push(channel.to_owned());
        self.desk.dispatch_with(&Ctx::new(&NoHost, 1), channel, Value::Array(args)).map_err(|e| UiError::with_detail(ErrorCode::Failed, &e.to_string()))
    }

    fn pref(&self, key: &str) -> Option<String> {
        self.prefs.lock().unwrap().get(key).cloned()
    }

    fn set_pref(&self, key: &str, value: &str) -> bool {
        self.prefs.lock().unwrap().insert(key.to_owned(), value.to_owned());
        true
    }
}

fn project(l: &Link) -> String {
    l.dir.to_string_lossy().to_string()
}

fn draft(project: &str, name: &str) -> LayoutDraft {
    serde_json::from_value(json!({
        "project": project,
        "name": name,
        "panes": {"a": {"kind": "term", "preset": "claude"}, "b": {"kind": "term", "preset": "shell"}},
        "tabs": [{"root": {"dir": "row", "ratio": 0.5, "a": {"pane": "a"}, "b": {"pane": "b"}}, "focus": "a"}]
    }))
    .unwrap()
}

#[test]
fn layouts_round_trip_through_typed_calls() {
    let l = link("ws-layouts");
    let p = project(&l);
    let SaveOutcome::Saved(saved) = layouts::save(&l, &draft(&p, "Dev")).unwrap() else { panic!("saved") };
    assert_eq!(saved.name, "Dev");
    assert!(!saved.id.is_empty());
    assert_eq!(saved.counts().agents, 1);
    let listed = layouts::list(&l, &p).unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, saved.id);
    assert!(layouts::set_open_on_start(&l, &p, Some(&saved.id)).unwrap());
    assert_eq!(layouts::list(&l, &p).unwrap()[0].open_on_start, Some(true));
    assert!(layouts::set_open_on_start(&l, &p, None).unwrap());
    assert_eq!(layouts::list(&l, &p).unwrap()[0].open_on_start, None);
    assert!(layouts::delete(&l, &p, &saved.id).unwrap());
    assert!(!layouts::delete(&l, &p, &saved.id).unwrap());
    assert!(layouts::list(&l, &p).unwrap().is_empty());
}

#[test]
fn layout_save_reports_a_rejected_draft_as_data() {
    let l = link("ws-layouts-bad");
    let p = project(&l);
    let out = layouts::save(&l, &draft(&p, "  ")).unwrap();
    assert_eq!(out, SaveOutcome::Rejected("invalid".into()));
    let mut empty = draft(&p, "x");
    empty.tabs.clear();
    assert_eq!(layouts::save(&l, &empty).unwrap(), SaveOutcome::Rejected("invalid".into()));
}

#[test]
fn layout_list_skips_entries_it_cannot_read() {
    let raw = json!([{"id": "a", "project": "/p", "name": "n", "updatedAt": "t", "panes": {}, "tabs": []}, 5, {"id": 3}, null]);
    assert_eq!(layouts::parse_list(raw).len(), 1);
    assert!(layouts::parse_list(json!("no")).is_empty());
}

#[test]
fn restore_state_and_missing_dirs() {
    let l = link("ws-restore");
    assert!(restore::run_state(&l).is_ok());
    let here = project(&l);
    let gone = format!("{here}/definitely-missing");
    let dirs = vec![here.clone(), gone.clone(), here.clone()];
    let exists = restore::dirs_exist(&l, &dirs).unwrap();
    assert_eq!(exists, Some(vec![Some(true), Some(false)]));
    let missing = restore::gone(&l, &dirs).unwrap();
    assert_eq!(missing.into_iter().collect::<Vec<_>>(), vec![gone]);
    assert_eq!(restore::dirs_exist(&l, &[]).unwrap(), None);
    assert!(restore::gone(&l, &[]).unwrap().is_empty());
}

#[test]
fn restore_mode_and_login_hint_live_in_prefs() {
    let l = link("ws-restore-mode");
    assert_eq!(restore::mode(&l), RestoreMode::Ask);
    assert!(restore::set_mode(&l, RestoreMode::Auto));
    assert_eq!(restore::mode(&l), RestoreMode::Auto);
    assert_eq!(l.pref("ccm.workspace.restoreMode").as_deref(), Some("auto"));
    l.set_pref("ccm.workspace.restoreMode", "weird");
    assert_eq!(restore::mode(&l), RestoreMode::Ask);
    assert!(!restore::login_hint_off(&l));
    restore::set_login_hint_off(&l, true);
    assert!(restore::login_hint_off(&l));
    assert_eq!(l.pref("ccm.workspace.loginHintOff").as_deref(), Some("1"));
}

#[test]
fn cmdhist_add_list_remove() {
    let l = link("ws-cmdhist");
    let p = project(&l);
    let first = CmdHistEntry { cmd: "git status".into(), code: 0, ms: 12, at: 1 };
    let second = CmdHistEntry { cmd: "npm test".into(), code: 2, ms: 40, at: 2 };
    assert!(history::add(&l, &p, &first).unwrap());
    assert!(history::add(&l, &p, &second).unwrap());
    assert_eq!(history::list(&l, &p).unwrap(), vec![second.clone(), first.clone()]);
    assert!(history::remove(&l, &p, "git status", 1).unwrap());
    assert!(!history::remove(&l, &p, "git status", 1).unwrap());
    assert_eq!(history::list(&l, &p).unwrap(), vec![second]);
}

#[test]
fn every_typed_call_uses_a_declared_channel() {
    let l = link("ws-channels");
    let p = project(&l);
    let _ = layouts::list(&l, &p);
    let _ = layouts::save(&l, &draft(&p, "n"));
    let _ = layouts::delete(&l, &p, "x");
    let _ = layouts::set_open_on_start(&l, &p, None);
    let _ = restore::run_state(&l);
    let _ = restore::dirs_exist(&l, std::slice::from_ref(&p));
    let _ = history::list(&l, &p);
    let _ = history::add(&l, &p, &CmdHistEntry { cmd: "a".into(), code: 0, ms: 0, at: 1 });
    let _ = history::remove(&l, &p, "a", 1);
    let seen = l.calls.lock().unwrap().clone();
    for c in &seen {
        assert!(ui_api::workspace::CHANNELS.contains(&c.as_str()), "{c}");
    }
    for c in ui_api::workspace::CHANNELS {
        assert!(seen.iter().any(|s| s == c), "{c}");
    }
}
