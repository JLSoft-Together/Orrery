use serde_json::{json, Value};

use super::*;
use crate::text::host_extra::clip;

#[test]
fn ioreg_idle_reads_nanoseconds() {
    let out = "+-o IOHIDSystem\n    {\n      \"HIDIdleTime\" = 2500000000\n    }\n";
    assert_eq!(parse_ioreg_idle(out), Some(2.5));
    assert_eq!(parse_ioreg_idle("nothing"), None);
}

#[test]
fn e2e_idle_needs_a_finite_non_negative_number() {
    assert_eq!(e2e_idle(Some("90".into())), Some(90.0));
    assert_eq!(e2e_idle(Some("".into())), None);
    assert_eq!(e2e_idle(Some("-1".into())), None);
    assert_eq!(e2e_idle(Some("x".into())), None);
    assert_eq!(e2e_idle(None), None);
}

#[test]
fn bridge_commands_come_from_the_install_result() {
    let v = json!({"ok": true, "statusline": {"command": "\"/b\" statusline-bridge"}, "hook": {"command": "\"/b\" hook-bridge"}});
    assert_eq!(bridge_command(&v, "statusline"), json!("\"/b\" statusline-bridge"));
    assert_eq!(bridge_command(&v, "hook"), json!("\"/b\" hook-bridge"));
    assert_eq!(bridge_command(&json!({}), "hook"), Value::Null);
}

#[test]
fn extension_plans_are_read_leniently() {
    let (kind, commands, scope, dir) = ext_plan(&json!({"kind": "weird", "commands": ["a", 1, "b"], "scope": "team", "dir": "/p"}));
    assert_eq!(kind, "install");
    assert_eq!(commands, vec!["a".to_owned(), "b".to_owned()]);
    assert_eq!(scope, None);
    assert_eq!(dir.as_deref(), Some("/p"));
    let t = extra_text("en");
    assert_eq!(t.ext_where(Some("project"), Some("/p")), "/p, shared with the team (.mcp.json / .claude/settings.json, usually committed)");
    assert_eq!(t.ext_where(Some("project"), None), "Claude Code (user settings)");
    let (title, detail, ok) = t.ext("remove", "x", &["c1".into(), "c2".into()]);
    assert_eq!((title.as_str(), ok.as_str()), ("Remove from Claude Code?", "Run"));
    assert!(detail.contains("c1\n\nc2"));
}

#[test]
fn texts_follow_the_locale() {
    let (en, vi) = (extra_text("en"), extra_text("vi"));
    assert_eq!(en.cancel(), "Cancel");
    assert_eq!(vi.cancel(), "Huỷ");
    assert_eq!(en.tg_command(true, "/f").0, "Install the /bot-tele-receive command?");
    assert!(vi.tg_command(false, "/f").1.contains("/f"));
    assert_eq!(en.hooks("/s", "{}", false).2, "Continue");
    assert_eq!(en.hook_toggle(false, "Stop", "/a/settings.json", "d").1.split("\n\n").next().unwrap(), "Orrery will write /a/settings.json. Other keys stay; the old file is kept as settings.json.ccm-backup. The hook is kept in Orrery so it can be turned back on.");
    let items = [json!({"name": "node", "session": true}), json!({"name": "java"})];
    let (title, detail, ok) = en.res_kill(&items, &["a".into()]);
    assert_eq!((title.as_str(), ok.as_str()), ("Stop 2 forgotten processes?", "Stop all"));
    assert!(detail.ends_with("claude --resume."));
    assert_eq!(vi.res_kill(&items[..1], &[]).0, "Tắt node?");
}

#[test]
fn deepseek_plans_get_their_own_text() {
    let t = extra_text("en");
    assert_eq!(t.deepseek(&json!({"kind": "logout"})).2, "Log out");
    assert_eq!(t.deepseek(&json!({"kind": "download", "commands": ["x"]})).0, "Download the Codewhale program?");
    let sync = t.deepseek(&json!({"kind": "sync", "files": [{"file": "a", "action": "create"}], "mcpAdded": ["m"], "outboxAdded": true}));
    assert!(sync.1.starts_with("Create a\n\nMCP servers added to ~/.codewhale/mcp.json: m\n\nconfig.toml"));
    let long = "y".repeat(400);
    assert_eq!(clip(&long).chars().count(), 301);
    assert_eq!(clip("short"), "short");
}

#[test]
fn vietnamese_texts_avoid_banned_words() {
    let vi = extra_text("vi");
    let all = [
        vi.tg_command(true, "f").1,
        vi.statusline("f", "{}", true).1,
        vi.hooks("f", "{}", true).1,
        vi.hook_test("e", "t", "c").1,
        vi.deepseek(&json!({"kind": "sync", "outboxAdded": true})).1,
    ];
    for s in all {
        assert!(!s.contains("trần") && !s.contains("watchdog"), "{s}");
    }
}

#[test]
fn release_bump_confirm_shows_the_diff_and_no_commit() {
    let p = json!({"name": "demo", "file": "/p/pubspec.yaml", "from": {"name": "1.4.2", "code": 37}, "to": {"name": "1.4.3", "code": 38}, "lines": [{"line": 2, "before": "version: 1.4.2+37", "after": "version: 1.4.3+38"}]});
    let (title, detail, ok) = extra_text("en").release_bump(&p);
    assert_eq!((title.as_str(), ok.as_str()), ("Bump demo to 1.4.3+38?", "Write file"));
    assert!(detail.contains("- version: 1.4.2+37\n+ version: 1.4.3+38") && detail.contains("No commit"));
    let (vt, vd, _) = extra_text("vi").release_bump(&json!({"name": "a", "from": {"name": "2.0"}, "to": {"name": "2.1"}}));
    assert_eq!(vt, "Tăng version a lên 2.1?");
    assert!(vd.contains("Không tạo commit"));
}

#[test]
fn prompt_files_save_into_documents_and_disk_open_needs_a_dir() {
    use std::path::PathBuf;
    use std::sync::Arc;

    use crate::core::ShellKind;
    use crate::testing::{lock, temp_core, FakeUi, FakeWorkspace};
    use crate::ui::UserDir;

    let (core, dir) = temp_core("extra-prompts");
    let ui = Arc::new(FakeUi::new().with_main(true));
    core.attach(ui.clone(), ShellKind::Page(Arc::new(FakeWorkspace::new())));
    lock(&ui.dirs).push((UserDir::Document, PathBuf::from("/docs")));
    *lock(&ui.save_answer) = Some(PathBuf::from("/docs/p.json"));
    assert_eq!(call(&core, None, "restore.saveDialog", &json!({})).unwrap().unwrap(), json!("/docs/p.json"));
    let save = lock(&ui.saves)[0].clone();
    assert_eq!(save.start, Some(PathBuf::from("/docs")));
    assert_eq!(save.name.as_deref(), Some("orrery-prompts.json"));
    assert_eq!(call(&core, None, "restore.openDialog", &json!({})).unwrap().unwrap(), Value::Null);
    assert_eq!(call(&core, None, "disk.open", &json!({ "dir": "" })).unwrap().unwrap(), json!(false));
    assert_eq!(call(&core, None, "disk.open", &json!({ "dir": "/d" })).unwrap().unwrap(), json!(true));
    assert_eq!(call(&core, None, "phone.locale", &json!({})).unwrap().unwrap(), json!(core.locale()));
    assert!(call(&core, None, "restore.previous", &json!({})).is_none());
    let _ = std::fs::remove_dir_all(dir);
}
