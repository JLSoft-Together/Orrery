mod common;

use common::{fixture, roundtrip, same, tmp};
use core_desk::{Ctx, Desk, DeskEnv, DeskError, DeskIo};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, OnceLock};
use ui_api::agent_status::CliVersions;
use ui_api::bridge::{HooksState, LineState, WriteResult};
use ui_api::claude_hooks::{HookTestResp, HookToggleResp, HooksListResp};

const BASE: &str = r#"{
  "hooks": {
    "Stop": [{"hooks": [{"type": "command", "command": "echo hi", "timeout": 5}]}],
    "Notification": [{"matcher": "x", "hooks": [{"type": "http", "url": "http://example.com/h?token=abcdefghijklmnop123456", "async": true}]}]
  }
}
"#;

struct Env {
    config: PathBuf,
    project: PathBuf,
}

fn env() -> &'static Env {
    static ENV: OnceLock<Env> = OnceLock::new();
    ENV.get_or_init(|| {
        let root = tmp("p4");
        let (config, project) = (root.join("claude"), root.join("project"));
        std::fs::create_dir_all(&config).unwrap();
        std::fs::create_dir_all(project.join(".claude")).unwrap();
        std::env::set_var("CLAUDE_CONFIG_DIR", &config);
        Env { config, project }
    })
}

fn serial() -> MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    let g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    env();
    g
}

fn settings() -> PathBuf {
    env().config.join("settings.json")
}

fn reset(text: Option<&str>) {
    match text {
        Some(t) => std::fs::write(settings(), t).unwrap(),
        None => {
            let _ = std::fs::remove_file(settings());
        }
    }
    let _ = std::fs::remove_file(env().project.join(".claude/settings.json"));
}

fn read_settings_text() -> Option<String> {
    std::fs::read_to_string(settings()).ok()
}

struct Io {
    confirm: bool,
}

impl DeskIo for Io {
    fn emit(&self, _: &str, _: Value) {}
    fn host(&self, _: u64, method: &str, _: Value) -> Result<Value, DeskError> {
        Ok(match method {
            "statusline.command" | "hooks.command" => json!("bridge-cmd"),
            _ => Value::Bool(self.confirm),
        })
    }
}

fn desks(data: &Path) -> (Desk, Desk) {
    let mk = |sub: &str| {
        let dir = data.join(sub);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        DeskEnv { data_dir: dir, ..DeskEnv::default() }
    };
    let (oe, ne) = (mk("old"), mk("new"));
    let mut old = Desk::new();
    core_desk::agent_status::register(&mut old, &oe);
    core_desk::bridge::register(&mut old, &oe);
    core_desk::claude_hooks::register(&mut old, &oe);
    let mut new = Desk::new();
    ui_api::agent_status::register(&mut new, &ne);
    ui_api::bridge::register(&mut new, &ne);
    ui_api::claude_hooks::register(&mut new, &ne);
    (old, new)
}

fn stash(data: &Path, sub: &str) -> Value {
    let text = std::fs::read_to_string(data.join(sub).join("claude-hooks-stash.json")).unwrap_or_default();
    let mut v: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    if let Some(list) = v.get_mut("entries").and_then(Value::as_array_mut) {
        for e in list {
            if let Some(o) = e.as_object_mut() {
                o.remove("at");
            }
        }
    }
    v
}

fn compare(label: &str, a: Result<Value, DeskError>, b: Result<Value, DeskError>) {
    match (a, b) {
        (Ok(x), Ok(y)) => {
            let mut diffs = Vec::new();
            same(&x, &y, "$", &mut diffs);
            assert!(diffs.is_empty(), "{label}: {diffs:?}");
        }
        (Err(_), Err(_)) => {}
        (x, y) => panic!("{label}: old {x:?} new {y:?}"),
    }
}

fn run_both(data: &Path, channel: &str, args: Value, settings_text: Option<&str>, confirm: bool) {
    let (old, new) = desks(data);
    let io = Io { confirm };
    let label = format!("{channel} {args} confirm={confirm}");
    reset(settings_text);
    let a = old.dispatch_with(&Ctx::new(&io, 1), channel, args.clone());
    let (a_file, a_stash) = (read_settings_text(), stash(data, "old"));
    reset(settings_text);
    let b = new.dispatch_with(&Ctx::new(&io, 1), channel, args);
    let (b_file, b_stash) = (read_settings_text(), stash(data, "new"));
    compare(&label, a, b);
    assert_eq!(a_file, b_file, "{label}: settings file");
    assert_eq!(a_stash, b_stash, "{label}: stash");
    old.close();
    new.close();
}

fn hook_id(data: &Path, event: &str) -> String {
    let (old, _) = desks(data);
    reset(Some(BASE));
    let out = old.dispatch("ccm:hooks-list", json!([null])).unwrap();
    old.close();
    out["rows"].as_array().unwrap().iter().find(|r| r["event"] == event).unwrap()["id"].as_str().unwrap().to_string()
}

#[test]
fn fixtures_roundtrip_through_the_typed_responses() {
    let check = |name: &str, f: fn(&Value) -> Vec<String>| {
        let (args, output) = fixture(name);
        assert!(args.is_array(), "{name}");
        assert_eq!(f(&output), Vec::<String>::new(), "{name}");
    };
    check("ccm_agent-status-watch.json", roundtrip::<bool>);
    check("ccm_cli-versions.json", roundtrip::<CliVersions>);
    check("ccm_hooks-list.json", roundtrip::<HooksListResp>);
    check("ccm_hooks-toggle.json", roundtrip::<HookToggleResp>);
    check("ccm_hooks-test.json", roundtrip::<HookTestResp>);
    check("ccm_statusline-state.json", roundtrip::<LineState>);
    check("ccm_statusline-enable.json", roundtrip::<WriteResult>);
    check("ccm_hooks-state.json", roundtrip::<HooksState>);
    check("ccm_hooks-set.json", roundtrip::<WriteResult>);
}

#[test]
fn typed_failure_variants_keep_their_error_code() {
    let toggle: HookToggleResp = serde_json::from_value(json!({"ok": false, "error": "readOnly"})).unwrap();
    assert!(matches!(toggle, HookToggleResp::Failed(f) if f.error == ui_api::claude_hooks::HookError::ReadOnly));
    let done: HookToggleResp = serde_json::from_value(json!({"ok": true})).unwrap();
    assert!(matches!(done, HookToggleResp::Done { ok: true }));
    let test: HookTestResp = serde_json::from_value(json!({"ok": false, "error": "notTestable"})).unwrap();
    assert!(matches!(test, HookTestResp::Failed(_)));
    let list: HooksListResp = serde_json::from_value(json!({"ok": false, "error": "invalid"})).unwrap();
    assert!(matches!(list, HooksListResp::Failed(_)));
}

#[test]
fn bridge_state_channels_answer_like_the_old_ones() {
    let _g = serial();
    let data = tmp("bridge-data");
    let other = r#"{"statusLine": {"type": "command", "command": "my-line"}}"#;
    let ours = r#"{"statusLine": {"type": "command", "command": "bridge-cmd"}}"#;
    for text in [None, Some("{}"), Some("not json"), Some(other), Some(BASE), Some(ours), Some("")] {
        for channel in ["ccm:statusline-state", "ccm:hooks-state"] {
            run_both(&data, channel, json!([]), text, true);
            run_both(&data, channel, json!(null), text, true);
        }
    }
}

#[test]
fn bridge_write_channels_answer_like_the_old_ones() {
    let _g = serial();
    let data = tmp("bridge-write");
    let other = r#"{"statusLine": {"type": "command", "command": "my-line"}}"#;
    for confirm in [true, false] {
        for text in [None, Some("{}"), Some("not json"), Some(other), Some(BASE)] {
            run_both(&data, "ccm:statusline-enable", json!([]), text, confirm);
            for on in [json!(true), json!(false), json!("yes"), json!(null), json!(1)] {
                run_both(&data, "ccm:hooks-set", json!([on]), text, confirm);
            }
            run_both(&data, "ccm:hooks-set", json!([]), text, confirm);
        }
    }
}

#[test]
fn bridge_without_a_host_fails_in_both() {
    let _g = serial();
    let data = tmp("bridge-nohost");
    let (old, new) = desks(&data);
    reset(Some("{}"));
    for channel in ["ccm:statusline-enable", "ccm:hooks-set"] {
        assert!(old.dispatch(channel, json!([true])).is_err());
        assert!(new.dispatch(channel, json!([true])).is_err());
    }
}

#[test]
fn hooks_list_answers_like_the_old_one() {
    let _g = serial();
    let data = tmp("hooks-list");
    let project = env().project.to_string_lossy().to_string();
    let missing = env().project.join("nope").to_string_lossy().to_string();
    for text in [None, Some(BASE), Some("not json")] {
        for args in [json!([]), json!([null]), json!([""]), json!([project]), json!([missing]), json!(["relative/dir"]), json!([7]), json!([{"a": 1}]), json!(["/"]), json!(null)] {
            run_both(&data, "ccm:hooks-list", args, text, true);
        }
    }
}

#[test]
fn hooks_list_output_masks_secrets() {
    let _g = serial();
    let data = tmp("hooks-secret");
    let (_, new) = desks(&data);
    reset(Some(BASE));
    let text = new.dispatch("ccm:hooks-list", json!([null])).unwrap().to_string();
    assert!(!text.contains("abcdefghijklmnop123456"), "{text}");
    assert!(text.contains("••••"), "{text}");
    new.close();
}

#[test]
fn hooks_toggle_answers_like_the_old_one() {
    let _g = serial();
    let data = tmp("hooks-toggle");
    let (stop, http) = (hook_id(&data, "Stop"), hook_id(&data, "Notification"));
    let project = env().project.to_string_lossy().to_string();
    for confirm in [true, false] {
        for id in [json!(stop), json!(http), json!("0123456789abcdef01234567"), json!("short"), json!(5), json!(null)] {
            for on in [json!(false), json!(true), json!("no"), json!(null)] {
                run_both(&data, "ccm:hooks-toggle", json!([{"id": id, "on": on}]), Some(BASE), confirm);
            }
        }
        run_both(&data, "ccm:hooks-toggle", json!([{"id": stop, "on": false, "dir": project}]), Some(BASE), confirm);
        run_both(&data, "ccm:hooks-toggle", json!([{"id": stop, "on": false, "dir": "relative"}]), Some(BASE), confirm);
        run_both(&data, "ccm:hooks-toggle", json!([{"id": stop, "on": false, "dir": 3}]), Some(BASE), confirm);
        run_both(&data, "ccm:hooks-toggle", json!([]), Some(BASE), confirm);
        run_both(&data, "ccm:hooks-toggle", json!([7]), Some(BASE), confirm);
        run_both(&data, "ccm:hooks-toggle", json!(null), None, confirm);
    }
}

#[test]
fn hooks_test_answers_like_the_old_one() {
    let _g = serial();
    let data = tmp("hooks-test");
    let (stop, http) = (hook_id(&data, "Stop"), hook_id(&data, "Notification"));
    for confirm in [true, false] {
        for id in [json!(stop), json!(http), json!("0123456789abcdef01234567"), json!("short"), json!(null)] {
            let (old, new) = desks(&data);
            let io = Io { confirm };
            reset(Some(BASE));
            let (a, b) = (
                old.dispatch_with(&Ctx::new(&io, 1), "ccm:hooks-test", json!([{"id": id}])),
                new.dispatch_with(&Ctx::new(&io, 1), "ccm:hooks-test", json!([{"id": id}])),
            );
            let strip = |r: Result<Value, DeskError>| {
                r.map(|mut v| {
                    if let Some(o) = v.as_object_mut() {
                        o.remove("ms");
                    }
                    v
                })
            };
            compare(&format!("hooks-test {id} confirm={confirm}"), strip(a), strip(b));
            old.close();
            new.close();
        }
    }
    for args in [json!([]), json!(null), json!([{"id": stop, "dir": "relative"}]), json!([{"id": stop, "dir": 4}])] {
        run_both(&data, "ccm:hooks-test", args, Some(BASE), true);
    }
}

#[test]
fn hooks_test_output_masks_secrets() {
    let _g = serial();
    let data = tmp("hooks-test-secret");
    let text = r#"{"hooks": {"Stop": [{"hooks": [{"type": "command", "command": "echo Bearer abcdefghijklmnop"}]}]}}"#;
    let (old, new) = desks(&data);
    reset(Some(text));
    let id = old.dispatch("ccm:hooks-list", json!([null])).unwrap()["rows"][0]["id"].as_str().unwrap().to_string();
    let io = Io { confirm: true };
    let out = new.dispatch_with(&Ctx::new(&io, 1), "ccm:hooks-test", json!([{"id": id}])).unwrap().to_string();
    assert!(!out.contains("abcdefghijklmnop"), "{out}");
    old.close();
    new.close();
}

#[test]
fn agent_status_watch_answers_like_the_old_one() {
    let _g = serial();
    let data = tmp("agent-status");
    let (old, new) = desks(&data);
    let dir = env().project.to_string_lossy().to_string();
    let long = "k".repeat(129);
    let calls = [
        json!(["claude:s1", dir]),
        json!(["claude:s1", dir]),
        json!(["claude:s2", null]),
        json!(["", dir]),
        json!([long, dir]),
        json!([7, dir]),
        json!(["claude:s3"]),
        json!([]),
        json!(null),
    ];
    for args in calls {
        compare(&format!("agent-status-watch {args}"), old.dispatch("ccm:agent-status-watch", args.clone()), new.dispatch("ccm:agent-status-watch", args));
    }
    old.close();
    new.close();
}

#[test]
fn agent_status_watch_emits_the_same_events() {
    let _g = serial();
    let data = tmp("agent-status-emit");
    let project = tmp("agent-status-project");
    std::fs::create_dir_all(project.join(".orrery")).unwrap();
    std::fs::write(project.join(".orrery/status.json"), r#"{"phase": "build", "progress": 0.5, "note": "x"}"#).unwrap();
    let dir = project.to_string_lossy().to_string();
    let collect = |desk: &Desk| {
        let seen = std::sync::Arc::new(Mutex::new(Vec::<Value>::new()));
        let s = seen.clone();
        desk.set_sink(std::sync::Arc::new(move |event: &str, payload: Value| {
            if event == "ccm:agent-status" {
                s.lock().unwrap().push(payload);
            }
        }));
        desk.dispatch("ccm:agent-status-watch", json!(["claude:s1", dir])).unwrap();
        for _ in 0..100 {
            if !seen.lock().unwrap().is_empty() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        let out = seen.lock().unwrap().clone();
        out
    };
    let (old, new) = desks(&data);
    let (a, b) = (collect(&old), collect(&new));
    assert!(!a.is_empty(), "old emitted nothing");
    compare("agent-status events", Ok(json!(a)), Ok(json!(b)));
    old.close();
    new.close();
    let _ = std::fs::remove_dir_all(&project);
}

#[test]
fn cli_versions_answers_like_the_old_one() {
    let _g = serial();
    let data = tmp("cli-versions");
    let (old, new) = desks(&data);
    compare("cli-versions", old.dispatch("ccm:cli-versions", json!([])), new.dispatch("ccm:cli-versions", json!([])));
    old.close();
    new.close();
}

#[test]
fn typed_toggle_and_test_really_run_with_a_confirming_host() {
    let _g = serial();
    let data = tmp("sanity");
    let stop = hook_id(&data, "Stop");
    let (_, new) = desks(&data);
    let io = Io { confirm: true };
    reset(Some(BASE));
    let ran = new.dispatch_with(&Ctx::new(&io, 1), "ccm:hooks-test", json!([{"id": stop}])).unwrap();
    assert_eq!(ran["ok"], json!(true), "{ran}");
    assert_eq!(ran["stdout"].as_str().map(str::trim), Some("hi"));
    let off = new.dispatch_with(&Ctx::new(&io, 1), "ccm:hooks-toggle", json!([{"id": stop, "on": false}])).unwrap();
    assert_eq!(off, json!({"ok": true}));
    assert!(!read_settings_text().unwrap().contains("echo hi"));
    let hooks = new.dispatch_with(&Ctx::new(&io, 1), "ccm:hooks-set", json!([true])).unwrap();
    assert_eq!(hooks, json!("ok"));
    new.close();
}
