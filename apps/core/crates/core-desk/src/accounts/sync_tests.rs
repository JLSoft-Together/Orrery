use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use serde_json::{json, Value};

use super::sync_json::has_duplicate_keys;
use super::*;

struct Env {
    dir: PathBuf,
    d: PathBuf,
    h: PathBuf,
    base: PathBuf,
}

impl Env {
    fn new(tag: &str, file: &str) -> Env {
        let dir =
            std::env::temp_dir().join(format!("core-desk-sync-{tag}-{}", crate::util::uuid()));
        fs::create_dir_all(dir.join("D")).expect("mkdir");
        fs::create_dir_all(dir.join("H")).expect("mkdir");
        Env {
            d: dir.join("D").join(file),
            h: dir.join("H").join(file),
            base: dir.join("base").join(file),
            dir,
        }
    }

    fn run(&self, kind: SyncKind, rules: &SyncRules) -> SyncOutcome {
        sync_file(kind, &self.d, &self.h, &self.base, rules).expect("sync")
    }

    fn json(&self) -> SyncOutcome {
        self.run(SyncKind::Json, &SyncRules::claude_json())
    }
}

impl Drop for Env {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn put(path: &Path, text: &str, age_secs: u64) {
    fs::write(path, text).expect("write");
    set_age(path, age_secs);
}

fn set_age(path: &Path, age_secs: u64) {
    let t = SystemTime::now() - Duration::from_secs(age_secs);
    let f = fs::File::options().write(true).open(path).expect("open");
    f.set_modified(t).expect("mtime");
}

fn put_json(path: &Path, v: &Value, age_secs: u64) {
    put(
        path,
        &serde_json::to_string_pretty(v).expect("ser"),
        age_secs,
    );
}

fn read_json(path: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(path).expect("read")).expect("parse")
}

fn mtime(path: &Path) -> SystemTime {
    fs::metadata(path)
        .and_then(|m| m.modified())
        .expect("mtime")
}

fn seeded(tag: &str) -> Env {
    let env = Env::new(tag, ".claude.json");
    put_json(
        &env.d,
        &json!({"theme": "dark", "oauthAccount": {"id": "A"}, "mcpServers": {"x": {"cmd": "a"}, "y": {"cmd": "y"}},
                "projects": {"a": {"n": 1}, "b": {"n": 2}}}),
        100,
    );
    put_json(
        &env.h,
        &json!({"oauthAccount": {"id": "B"}, "userID": "uB"}),
        100,
    );
    let out = env.json();
    assert!(out.wrote_h && out.wrote_base && !out.wrote_d, "{out:?}");
    env
}

#[test]
fn first_sync_copies_all_but_excluded() {
    let env = seeded("first");
    let h = read_json(&env.h);
    assert_eq!(h["theme"], "dark");
    assert_eq!(h["oauthAccount"]["id"], "B");
    assert_eq!(h["userID"], "uB");
    assert_eq!(h["mcpServers"]["x"]["cmd"], "a");
    assert_eq!(h["projects"]["b"]["n"], 2);
    let base = read_json(&env.base);
    assert!(base.get("oauthAccount").is_none());
    assert_eq!(read_json(&env.d)["oauthAccount"]["id"], "A");
}

#[test]
fn changes_flow_both_ways() {
    let env = seeded("flow");
    let mut h = read_json(&env.h);
    h["mcpServers"]["x"]["cmd"] = json!("b");
    put_json(&env.h, &h, 50);
    let mut d = read_json(&env.d);
    d["theme"] = json!("light");
    put_json(&env.d, &d, 60);
    let out = env.json();
    assert!(out.conflicts.is_empty(), "{out:?}");
    assert!(out.wrote_d && out.wrote_h);
    assert_eq!(read_json(&env.d)["mcpServers"]["x"]["cmd"], "b");
    assert_eq!(read_json(&env.h)["theme"], "light");
    assert_eq!(read_json(&env.d)["oauthAccount"]["id"], "A");
}

#[test]
fn both_changed_newer_wins_with_conflict() {
    let env = seeded("conflict");
    let mut d = read_json(&env.d);
    d["theme"] = json!("from-d");
    d["mcpServers"]["y"]["cmd"] = json!("d");
    put_json(&env.d, &d, 80);
    let mut h = read_json(&env.h);
    h["theme"] = json!("from-h");
    h["mcpServers"]["y"]["cmd"] = json!("h");
    put_json(&env.h, &h, 10);
    let out = env.json();
    assert_eq!(
        out.conflicts,
        vec!["theme".to_string(), "mcpServers.y".to_string()]
    );
    assert_eq!(read_json(&env.d)["theme"], "from-h");
    assert_eq!(read_json(&env.d)["mcpServers"]["y"]["cmd"], "h");
}

#[test]
fn delete_propagates_and_excluded_stay_per_side() {
    let env = seeded("delete");
    let mut h = read_json(&env.h);
    h["projects"]
        .as_object_mut()
        .expect("obj")
        .shift_remove("a");
    h["oauthAccount"] = json!({"id": "B2"});
    h["cachedGrowthBookFeatures"] = json!({"f": 1});
    put_json(&env.h, &h, 10);
    let out = env.json();
    assert!(out.wrote_d, "{out:?}");
    let d = read_json(&env.d);
    assert!(d["projects"].get("a").is_none());
    assert_eq!(d["projects"]["b"]["n"], 2);
    assert_eq!(d["oauthAccount"]["id"], "A");
    assert!(d.get("cachedGrowthBookFeatures").is_none());
    assert_eq!(read_json(&env.h)["oauthAccount"]["id"], "B2");
}

#[test]
fn no_change_means_no_write() {
    let env = seeded("nochange");
    set_age(&env.d, 30);
    set_age(&env.h, 30);
    set_age(&env.base, 30);
    let (d0, h0, b0) = (mtime(&env.d), mtime(&env.h), mtime(&env.base));
    let out = env.json();
    assert_eq!(out, SyncOutcome::default());
    assert_eq!(
        (mtime(&env.d), mtime(&env.h), mtime(&env.base)),
        (d0, h0, b0)
    );
}

#[test]
fn case_variant_keys_survive_and_exact_duplicates_skip() {
    let env = Env::new("case", ".claude.json");
    put(
        &env.d,
        "{\n  \"projects\": {\n    \"F:/x\": {\"n\": 1},\n    \"f:/x\": {\"n\": 2}\n  }\n}\n",
        100,
    );
    put(&env.h, "{\n  \"theme\": \"dark\"\n}\n", 100);
    let out = env.json();
    assert!(out.wrote_h && out.skipped_reason.is_none(), "{out:?}");
    let h = read_json(&env.h);
    assert_eq!(h["projects"]["F:/x"]["n"], 1);
    assert_eq!(h["projects"]["f:/x"]["n"], 2);

    let before = fs::read(&env.h).expect("read");
    put(
        &env.d,
        "{\"projects\": {\"F:/x\": {\"n\": 1}, \"F:/x\": {\"n\": 3}}, \"theme\": \"x\"}",
        5,
    );
    let out = env.json();
    assert_eq!(out.skipped_reason.as_deref(), Some("duplicate_keys"));
    assert_eq!(fs::read(&env.h).expect("read"), before);
}

#[test]
fn duplicate_tokenizer_scope() {
    let nested = vec!["projects".to_string()];
    assert!(has_duplicate_keys(r#"{"a":1,"a":2}"#, &nested));
    assert!(has_duplicate_keys(
        r#"{"projects":{"p":{},"p":{}}}"#,
        &nested
    ));
    assert!(!has_duplicate_keys(
        r#"{"projects":{"p":{"k":1,"k":2}}}"#,
        &nested
    ));
    assert!(!has_duplicate_keys(r#"{"other":{"p":1,"p":2}}"#, &nested));
    assert!(!has_duplicate_keys(
        r#"{"s":"a\"b:","t":["a","a"],"u":{"a":1}}"#,
        &nested
    ));
    assert!(has_duplicate_keys(r#"{"\u0061":1,"a":2}"#, &nested));
}

#[test]
fn broken_json_writes_nothing() {
    let env = seeded("broken");
    let h_before = fs::read(&env.h).expect("read");
    put(&env.d, "{\"theme\": ", 1);
    let out = env.json();
    assert_eq!(out.skipped_reason.as_deref(), Some("parse_error:d"));
    assert_eq!(fs::read(&env.h).expect("read"), h_before);
}

#[test]
fn bom_crlf_and_missing_side() {
    let env = Env::new("bom", ".claude.json");
    put(
        &env.d,
        "\u{feff}{\r\n\t\"theme\": \"dark\",\r\n\t\"oauthAccount\": {}\r\n}",
        100,
    );
    let out = env.json();
    assert!(out.wrote_h && !out.wrote_d, "{out:?}");
    let h = fs::read_to_string(&env.h).expect("read");
    assert!(
        h.starts_with('\u{feff}') && h.contains("\r\n\t\"theme\"") && !h.contains("oauthAccount")
    );
    let mut d = fs::read_to_string(&env.d).expect("read");
    d = d.replace("dark", "light");
    put(&env.d, &d, 10);
    set_age(&env.h, 50);
    let out = env.json();
    assert!(out.wrote_h && !out.wrote_d, "{out:?}");
    let d_after = fs::read_to_string(&env.d).expect("read");
    assert_eq!(d_after, d);
    fs::remove_file(&env.h).expect("rm");
    let out = env.json();
    assert_eq!(out, SyncOutcome::default());
}

#[test]
fn only_h_exists_seeds_d() {
    let env = Env::new("onlyh", ".claude.json");
    put_json(&env.h, &json!({"theme": "h", "userID": "u"}), 10);
    let out = env.json();
    assert!(out.wrote_d && !out.wrote_h, "{out:?}");
    let d = read_json(&env.d);
    assert_eq!(d["theme"], "h");
    assert!(d.get("userID").is_none());
}

#[test]
fn corrupt_base_resets_to_first_sync() {
    let env = seeded("badbase");
    put(&env.base, "{oops", 10);
    let out = env.json();
    assert!(out.base_reset && out.wrote_base, "{out:?}");
    assert!(read_json(&env.base).get("theme").is_some());
}

#[test]
fn changed_during_sync_skips() {
    let env = seeded("race");
    let mut d = read_json(&env.d);
    d["theme"] = json!("new");
    put_json(&env.d, &d, 20);
    let h_before = fs::read(&env.h).expect("read");
    let d_path = env.d.clone();
    let out = sync_file_with(
        SyncKind::Json,
        &env.d,
        &env.h,
        &env.base,
        &SyncRules::claude_json(),
        &mut || set_age(&d_path, 1),
    )
    .expect("sync");
    assert_eq!(out.skipped_reason.as_deref(), Some("changed_during_sync"));
    assert_eq!(fs::read(&env.h).expect("read"), h_before);
}

#[test]
fn toml_merges_project_tables() {
    let env = Env::new("toml", "config.toml");
    let rules = SyncRules::codex_toml();
    put(
        &env.d,
        "model = \"gpt\"\n\n[projects.\"F:\\\\a\"]\ntrust_level = \"trusted\"\n",
        100,
    );
    put(&env.h, "", 100);
    let out = env.run(SyncKind::Toml, &rules);
    assert!(out.wrote_h, "{out:?}");
    assert!(fs::read_to_string(&env.h)
        .expect("read")
        .contains("[projects.\"F:\\\\a\"]"));

    let mut h = fs::read_to_string(&env.h).expect("read");
    h.push_str("\n[projects.\"p\"]\ntrust_level = \"untrusted\"\n");
    put(&env.h, &h, 10);
    let d_before = fs::read_to_string(&env.d).expect("read");
    put(&env.d, &d_before.replace("gpt", "gpt-5"), 20);
    let out = env.run(SyncKind::Toml, &rules);
    assert!(
        out.wrote_d && out.wrote_h && out.conflicts.is_empty(),
        "{out:?}"
    );
    let d = fs::read_to_string(&env.d).expect("read");
    assert!(
        d.contains("[projects.p]") || d.contains("[projects.\"p\"]"),
        "{d}"
    );
    assert!(d.contains("trust_level = \"untrusted\""));
    assert!(fs::read_to_string(&env.h)
        .expect("read")
        .contains("model = \"gpt-5\""));

    let d_mtime = mtime(&env.d);
    let out = env.run(SyncKind::Toml, &rules);
    assert!(!out.wrote_d && !out.wrote_h, "{out:?}");
    assert_eq!(mtime(&env.d), d_mtime);
}

#[test]
fn broken_toml_writes_nothing() {
    let env = Env::new("tomlbad", "config.toml");
    put(&env.d, "model = \"gpt\"\n", 100);
    put(&env.h, "[projects\n", 100);
    let out = env.run(SyncKind::Toml, &SyncRules::codex_toml());
    assert_eq!(out.skipped_reason.as_deref(), Some("parse_error:h"));
    assert!(!env.base.exists());
}

#[test]
fn an_account_reset_to_defaults_does_not_wipe_the_machine_config() {
    for reset in [json!({"oauthAccount": {"id": "B"}, "numStartups": 1}), json!({})] {
        let env = seeded("massdel");
        put_json(&env.h, &reset, 10);
        let out = env.json();
        assert_eq!(out.guarded, vec!["mass_delete:h".to_string()], "{out:?}");
        let d = read_json(&env.d);
        assert_eq!(d["theme"], "dark");
        assert_eq!(d["mcpServers"]["x"]["cmd"], "a");
        assert_eq!(d["projects"]["b"]["n"], 2);
        let h = read_json(&env.h);
        assert_eq!(h["theme"], "dark");
        assert_eq!(h["projects"]["a"]["n"], 1);
        let again = env.json();
        assert!(again.guarded.is_empty() && !again.wrote_d && !again.wrote_h, "{again:?}");
    }
}

#[test]
fn losing_a_whole_nested_map_is_guarded_but_small_deletes_flow() {
    let env = seeded("massnested");
    let mut d = read_json(&env.d);
    d["projects"] = json!({"a": {"n": 1}, "b": {"n": 2}, "c": {"n": 3}, "e": {"n": 4}});
    put_json(&env.d, &d, 50);
    assert!(env.json().wrote_h);
    let mut h = read_json(&env.h);
    h.as_object_mut().expect("obj").shift_remove("projects");
    put_json(&env.h, &h, 10);
    let out = env.json();
    assert_eq!(out.guarded, vec!["mass_delete:h".to_string()], "{out:?}");
    assert_eq!(read_json(&env.d)["projects"]["e"]["n"], 4);
    assert_eq!(read_json(&env.h)["projects"]["c"]["n"], 3);
    let mut d = read_json(&env.d);
    d["mcpServers"].as_object_mut().expect("obj").shift_remove("y");
    put_json(&env.d, &d, 5);
    let out = env.json();
    assert!(out.guarded.is_empty() && out.wrote_h, "{out:?}");
    assert!(read_json(&env.h)["mcpServers"].get("y").is_none());
}

#[test]
fn a_change_that_keeps_the_mtime_but_not_the_size_is_not_overwritten() {
    let env = seeded("samemtime");
    let mut d = read_json(&env.d);
    d["theme"] = json!("new");
    put_json(&env.d, &d, 20);
    let h_path = env.h.clone();
    let out = sync_file_with(
        SyncKind::Json,
        &env.d,
        &env.h,
        &env.base,
        &SyncRules::claude_json(),
        &mut || {
            let before = mtime(&h_path);
            let mut h = read_json(&h_path);
            h["mine"] = json!("claude wrote this");
            fs::write(&h_path, serde_json::to_string_pretty(&h).expect("ser")).expect("write");
            fs::File::options().write(true).open(&h_path).expect("open").set_modified(before).expect("mtime");
        },
    )
    .expect("sync");
    assert_eq!(out.skipped_reason.as_deref(), Some("changed_during_sync"), "{out:?}");
    assert_eq!(read_json(&env.h)["mine"], "claude wrote this");
}

#[test]
fn settings_auth_never_crosses_between_machine_and_account() {
    let env = Env::new("settings", "settings.json");
    let rules = SyncRules::claude_settings();
    put_json(
        &env.d,
        &json!({"model": "opus", "apiKeyHelper": "/bin/key", "env": {"ANTHROPIC_API_KEY": "sk-d", "ANTHROPIC_CUSTOM_HEADERS": "Authorization: Bearer d", "FOO": "1"}}),
        100,
    );
    let out = env.run(SyncKind::Json, &rules);
    assert!(out.wrote_h, "{out:?}");
    let h = read_json(&env.h);
    assert_eq!(h["model"], "opus");
    assert_eq!(h["env"], json!({"FOO": "1"}));
    assert!(h.get("apiKeyHelper").is_none());
    let base = fs::read_to_string(&env.base).expect("read");
    assert!(!base.contains("sk-d") && !base.contains("Bearer") && !base.contains("/bin/key"), "{base}");
    let mut h = read_json(&env.h);
    h["env"]["CLAUDE_CODE_OAUTH_TOKEN"] = json!("tok-h");
    h["env"]["BAR"] = json!("2");
    put_json(&env.h, &h, 10);
    env.run(SyncKind::Json, &rules);
    let d = read_json(&env.d);
    assert_eq!(d["env"]["BAR"], "2");
    assert_eq!(d["env"]["ANTHROPIC_API_KEY"], "sk-d");
    assert!(d["env"].get("CLAUDE_CODE_OAUTH_TOKEN").is_none());
    assert_eq!(d["apiKeyHelper"], "/bin/key");
    let mut h = read_json(&env.h);
    h.as_object_mut().expect("obj").shift_remove("env");
    put_json(&env.h, &h, 5);
    env.run(SyncKind::Json, &rules);
    let d = read_json(&env.d);
    assert_eq!(d["env"], json!({"ANTHROPIC_API_KEY": "sk-d", "ANTHROPIC_CUSTOM_HEADERS": "Authorization: Bearer d"}));
}
