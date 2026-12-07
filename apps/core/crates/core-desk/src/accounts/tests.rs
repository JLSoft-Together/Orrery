use std::fs;
use std::path::PathBuf;

use super::layout::{classify, glob, Kind};
use super::plugins::{rewrite, rewrite_text};
use super::store::{self, Store, PICK_AUTO, PICK_SYSTEM};
use super::*;

pub fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("core-desk-accounts-{name}-{}", crate::util::uuid()));
    fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn accounts_glob_matches() {
    assert!(glob("*.bak*", "settings.json.bak.1"));
    assert!(glob("logs_*.sqlite*", "logs_2.sqlite-wal"));
    assert!(glob("*-locks", "auth-locks"));
    assert!(!glob("*.md", "md"));
    assert!(glob("history.jsonl", "history.jsonl"));
    assert!(!glob("history.jsonl", "history.jsonl.x"));
    assert!(glob("a*b*c", "aXXbYYc"));
    assert!(!glob("a*b*c", "aXXcYYb"));
}

#[test]
fn accounts_layout_codex_sqlite_private() {
    for n in ["state_5.sqlite", "state_5.sqlite-wal", "state_5.sqlite-shm", "thread_history_1.sqlite", "logs_2.sqlite-wal", "goals_1.sqlite-shm"] {
        assert_eq!(classify(Provider::Codex, n, false), Kind::Private, "{n}");
    }
    assert_eq!(classify(Provider::Codex, "sqlite", true), Kind::Private);
    assert_eq!(classify(Provider::Codex, "auth.json", false), Kind::Private);
    assert_eq!(classify(Provider::Codex, "sessions", true), Kind::ShareDir);
    assert_eq!(classify(Provider::Codex, "history.jsonl", false), Kind::ShareHardlink);
    assert_eq!(classify(Provider::Codex, "session_index.jsonl", false), Kind::ShareHardlink);
    assert_eq!(classify(Provider::Codex, "AGENTS.md", false), Kind::ShareHardlink);
    assert_eq!(classify(Provider::Codex, "config.toml", false), Kind::Sync);
    assert_eq!(classify(Provider::Codex, "log", true), Kind::Private);
    assert_eq!(classify(Provider::Codex, "tmp", true), Kind::Private);
    assert_eq!(classify(Provider::Codex, ".tmp", true), Kind::Skip);
    assert_eq!(classify(Provider::Codex, "app-server-x", true), Kind::Private);
    for n in ["secrets", "process_manager", "browser", "pets", "cache", "packages", ".codex-global-state.json", ".codex-provisioning-1.guard"] {
        assert_eq!(classify(Provider::Codex, n, true), Kind::Private, "{n}");
    }
    assert_eq!(classify(Provider::Codex, "sandbox.1.log", false), Kind::Private);
    assert_eq!(classify(Provider::Codex, "x.sqlite-journal", false), Kind::Private);
    assert_eq!(classify(Provider::Claude, "chrome", true), Kind::Private);
    assert_eq!(classify(Provider::Claude, "policy-limits.json.signature.json", false), Kind::Private);
    for n in ["session-env", "jobs", "state"] {
        assert_eq!(classify(Provider::Claude, n, true), Kind::ShareDir, "{n}");
    }
}

#[test]
fn accounts_layout_claude_table() {
    let c = Provider::Claude;
    assert_eq!(classify(c, ".credentials.json", false), Kind::Private);
    assert_eq!(classify(c, ".last-cleanup", false), Kind::Private);
    assert_eq!(classify(c, "statsig", true), Kind::Private);
    assert_eq!(classify(c, "paste-cache", true), Kind::Private);
    assert_eq!(classify(c, "policy-limits.json", false), Kind::Private);
    assert_eq!(classify(c, "policy-limits.json.etag", false), Kind::Private);
    assert_eq!(classify(c, "settings.json", false), Kind::Sync);
    assert_eq!(classify(c, ".claude.json", false), Kind::Sync);
    assert_eq!(classify(c, "CLAUDE.md", false), Kind::ShareImport);
    assert_eq!(classify(c, "RTK.md", false), Kind::ShareHardlink);
    assert_eq!(classify(c, "history.jsonl", false), Kind::ShareHardlink);
    for d in ["projects", "skills", "plugins", "jin", "jin-library", "workflows", "brand-new-dir"] {
        assert_eq!(classify(c, d, true), Kind::ShareDir, "{d}");
    }
    assert_eq!(classify(c, ".hidden-dir", true), Kind::Private);
    assert_eq!(classify(c, "settings.json.bak", false), Kind::Skip);
    assert_eq!(classify(c, "x.ccm-backup", false), Kind::Skip);
    assert_eq!(classify(c, "unknown.bin", false), Kind::Private);
}

#[test]
fn accounts_paths_and_ids() {
    let id = store::new_id();
    assert!(valid_id(&id), "{id}");
    assert_ne!(store::new_id(), store::new_id());
    assert!(!valid_id("../evil1"));
    assert!(!valid_id("ABCDEFGH"));
    let acc = PathBuf::from("x").join("accounts");
    assert_eq!(home_path(&acc, Provider::Claude, "ab12cd34"), Some(acc.join("claude").join("ab12cd34").join("home")));
    assert_eq!(home_path(&acc, Provider::Claude, "system"), None);
    assert_eq!(id_of_home(&acc.join("codex").join("ab12cd34").join("home")).as_deref(), Some("ab12cd34"));
    let home = PathBuf::from("h");
    assert_eq!(root_from(Provider::Claude, None, &home), home.join(".claude"));
    assert_eq!(root_from(Provider::Codex, Some("  ".into()), &home), home.join(".codex"));
    assert_eq!(root_from(Provider::Claude, Some("C:/cfg dir".into()), &home), PathBuf::from("C:/cfg dir"));
}

#[test]
fn accounts_store_roundtrip_pick_and_active() {
    let dir = tmp("store");
    let s = Store::new(dir.join("accounts"));
    assert_eq!(s.load().accounts, store::Accounts::default());
    let a = s.add_entry(Provider::Claude, "a@x.io", Some("max"), 1.0).unwrap();
    let b = s.add_entry(Provider::Claude, "b@x.io", None, 2.0).unwrap();
    let loaded = s.load();
    assert!(!loaded.broken);
    assert_eq!(loaded.accounts.claude.list.len(), 2);
    assert_eq!(loaded.accounts.claude.list[0].plan.as_deref(), Some("max"));
    assert_eq!(fs::read_to_string(s.active_file(Provider::Claude)).unwrap(), "\n");
    assert!(s.set_pick(Provider::Claude, &b.id).unwrap());
    let active = fs::read_to_string(s.active_file(Provider::Claude)).unwrap();
    assert_eq!(active.trim_end(), s.home_of(Provider::Claude, &b.id).unwrap().to_string_lossy());
    assert!(!s.set_pick(Provider::Claude, "zzzzzzzz").unwrap());
    assert!(s.set_pick(Provider::Claude, PICK_AUTO).unwrap());
    assert!(s.set_last_picked(Provider::Claude, &a.id).unwrap());
    let active = fs::read_to_string(s.active_file(Provider::Claude)).unwrap();
    assert!(active.contains(&a.id), "{active}");
    assert!(s.remove_entry(Provider::Claude, &a.id).unwrap());
    let g = s.load().accounts.claude;
    assert_eq!(g.pick, PICK_AUTO);
    assert_eq!(g.last_picked, PICK_SYSTEM);
    assert_eq!(fs::read_to_string(s.active_file(Provider::Claude)).unwrap(), "\n");
    assert_eq!(fs::read_to_string(s.active_file(Provider::Codex)).unwrap(), "\n");
    let text = fs::read_to_string(s.file()).unwrap();
    assert!(text.starts_with("{\n  \"version\": 1,\n  \"claude\""), "{text}");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn accounts_store_broken_file_kept() {
    let dir = tmp("broken");
    let s = Store::new(dir.join("accounts"));
    fs::create_dir_all(s.dir()).unwrap();
    fs::write(s.file(), "{not json").unwrap();
    let l = s.load();
    assert!(l.broken);
    assert_eq!(l.accounts, store::Accounts::default());
    assert_eq!(fs::read_to_string(s.file()).unwrap(), "{not json");
    assert_eq!(fs::read_to_string(s.dir().join("accounts.json.broken")).unwrap(), "{not json");
    s.add_entry(Provider::Codex, "c@x.io", None, 3.0).unwrap();
    assert!(!s.load().broken);
    assert_eq!(fs::read_to_string(s.dir().join("accounts.json.broken")).unwrap(), "{not json");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn accounts_store_keeps_unknown_entry_fields() {
    let text = r#"{"version":1,"claude":{"pick":"auto","lastPicked":"a1b2c3d4","list":[{"id":"a1b2c3d4","email":"x@y.z","addedAt":5,"plan":"max","note":"keep"}]},"codex":{"pick":"system","lastPicked":"system","list":[]}}"#;
    let a = store::parse(text).unwrap();
    assert_eq!(a.claude.resolved(), Some("a1b2c3d4"));
    let back = store::to_json(&a).to_string();
    assert!(back.contains("\"note\":\"keep\""), "{back}");
    assert!(store::parse(r#"{"version":2}"#).is_none());
}

#[test]
fn accounts_plugins_rewrite_prefix() {
    let (h, d) = if cfg!(windows) {
        ("C:\\data\\accounts\\claude\\ab12cd34\\home\\plugins", "C:\\Users\\me\\.claude\\plugins")
    } else {
        ("/data/accounts/claude/ab12cd34/home/plugins", "/home/me/.claude/plugins")
    };
    let path = format!("{h}{}cache{}x", std::path::MAIN_SEPARATOR, std::path::MAIN_SEPARATOR);
    let out = rewrite(&path, h, d).unwrap();
    assert!(out.starts_with(d), "{out}");
    assert!(out.ends_with("x"));
    assert!(rewrite(&format!("{h}-other"), h, d).is_none());
    assert!(rewrite("unrelated", h, d).is_none());
    if cfg!(windows) {
        let fwd = "c:/DATA/accounts/claude/ab12cd34/home/plugins/cache/y";
        assert_eq!(rewrite(fwd, h, d).unwrap(), "C:/Users/me/.claude/plugins/cache/y");
    }
}

#[test]
fn accounts_plugins_rewrite_keeps_key_order() {
    let h = if cfg!(windows) { "C:\\acc\\home\\plugins" } else { "/acc/home/plugins" };
    let d = if cfg!(windows) { "C:\\root\\plugins" } else { "/root/plugins" };
    let sep = std::path::MAIN_SEPARATOR;
    let src = serde_json::json!({
        "version": 2,
        "zeta": 1,
        "plugins": { "p@m": [ { "scope": "user", "installPath": format!("{h}{sep}cache{sep}p"), "alpha": true } ] },
        "beta": format!("{h}{sep}marketplaces{sep}m")
    });
    let text = format!("{}\n", serde_json::to_string_pretty(&src).unwrap());
    let out = rewrite_text(&text, h, d).unwrap();
    assert!(out.ends_with('\n'));
    let keys: Vec<&str> = ["\"version\"", "\"zeta\"", "\"plugins\"", "\"scope\"", "\"installPath\"", "\"alpha\"", "\"beta\""].to_vec();
    let pos: Vec<usize> = keys.iter().map(|k| out.find(k).unwrap()).collect();
    assert!(pos.windows(2).all(|w| w[0] < w[1]), "{out}");
    assert!(!out.contains("acc"), "{out}");
    assert_eq!(out.matches("root").count(), 2);
    assert!(rewrite_text(&out, h, d).is_none());
}

#[test]
fn accounts_store_concurrent_updates_keep_every_entry() {
    let root = tmp("store-race");
    let s = Store::new(root.join("accounts"));
    std::thread::scope(|sc| {
        for t in 0..8 {
            let s = s.clone();
            sc.spawn(move || {
                for i in 0..6 {
                    s.add_entry(Provider::Claude, &format!("u{t}-{i}@x.io"), None, 1.0).unwrap();
                    let _ = s.set_pick(Provider::Codex, PICK_AUTO);
                }
            });
        }
    });
    let loaded = s.load();
    assert!(!loaded.broken);
    assert_eq!(loaded.accounts.claude.list.len(), 48);
    let left: Vec<_> = fs::read_dir(s.dir()).unwrap().filter_map(Result::ok).map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| n.ends_with(".tmp")).collect();
    assert!(left.is_empty(), "{left:?}");
    let _ = fs::remove_dir_all(&root);
}
