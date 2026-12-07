use std::fs;
use std::path::{Path, PathBuf};

use super::*;
use crate::accounts::link::{is_link_dir, points_to};
use crate::accounts::remove::remove_home;
use crate::accounts::tests::tmp;

struct Fx {
    root: PathBuf,
    accounts: PathBuf,
    shared: PathBuf,
    json_src: PathBuf,
}

impl Fx {
    fn new(name: &str) -> Fx {
        let root = tmp(name);
        let shared = root.join("dot claude");
        fs::create_dir_all(shared.join("skills").join("jin")).unwrap();
        fs::write(shared.join("skills").join("jin").join("SKILL.md"), "# s\n").unwrap();
        fs::write(shared.join("settings.json"), "{\"theme\":\"dark\"}").unwrap();
        let json_src = root.join("user.claude.json");
        fs::write(&json_src, "{\"oauthAccount\":{\"email\":\"d@x\"},\"verbose\":true,\"projects\":{\"/a\":{\"n\":1}}}").unwrap();
        Fx { accounts: root.join("data").join("accounts"), shared, json_src, root }
    }

    fn add(&self, p: Provider) -> String {
        Store::new(&self.accounts).add_entry(p, "h@x", None, 1.0).unwrap().id
    }

    fn run(&self, p: Provider, id: &str) -> io::Result<Option<PathBuf>> {
        prepare_in(&self.accounts, p, id, &self.shared, &self.json_src)
    }
}

impl Drop for Fx {
    fn drop(&mut self) {
        for p in Provider::ALL {
            if let Ok(rd) = fs::read_dir(self.accounts.join(p.as_str())) {
                for e in rd.filter_map(Result::ok) {
                    let _ = remove_home(&e.path().join("home"));
                }
            }
        }
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn read(p: &Path) -> String {
    fs::read_to_string(p).unwrap()
}

#[test]
fn unknown_account_is_missing_not_an_error() {
    let fx = Fx::new("prep-missing");
    assert!(fx.run(Provider::Claude, "zz99zz99").unwrap().is_none());
    assert!(fx.run(Provider::Claude, "../evil").unwrap().is_none());
    let id = fx.add(Provider::Codex);
    assert!(fx.run(Provider::Claude, &id).unwrap().is_none());
}

#[test]
fn claude_home_gets_junctions_and_shared_keys_but_keeps_its_own_login() {
    let fx = Fx::new("prep-claude");
    let id = fx.add(Provider::Claude);
    let home = fx.run(Provider::Claude, &id).unwrap().unwrap();
    assert_eq!(home, fx.accounts.join("claude").join(&id).join("home"));
    assert!(is_link_dir(&home.join("skills")));
    assert!(points_to(&home.join("skills"), &fx.shared.join("skills")));
    let s = read(&home.join("settings.json"));
    assert!(s.contains("theme") && s.contains("dark"), "{s}");
    let h = read(&home.join(".claude.json"));
    assert!(h.contains("verbose") && h.contains("/a"), "{h}");
    assert!(!h.contains("oauthAccount"), "{h}");
    assert!(read(&fx.json_src).contains("d@x"));
}

#[test]
fn the_home_oauth_account_survives_later_syncs() {
    let fx = Fx::new("prep-oauth");
    let id = fx.add(Provider::Claude);
    let home = fx.run(Provider::Claude, &id).unwrap().unwrap();
    let hj = home.join(".claude.json");
    let text = read(&hj).replacen('{', "{\"oauthAccount\":{\"email\":\"mine@x\"},", 1);
    fs::write(&hj, text).unwrap();
    fs::write(&fx.json_src, "{\"oauthAccount\":{\"email\":\"d@x\"},\"verbose\":false,\"projects\":{\"/a\":{\"n\":1}}}").unwrap();
    filetime_bump(&fx.json_src);
    fx.run(Provider::Claude, &id).unwrap();
    let h = read(&hj);
    assert!(h.contains("mine@x") && !h.contains("d@x"), "{h}");
    assert!(h.contains("\"verbose\":false") || h.contains("\"verbose\": false"), "{h}");
}

fn filetime_bump(p: &Path) {
    let f = fs::OpenOptions::new().write(true).open(p).unwrap();
    f.set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(5)).unwrap();
}

#[test]
fn codex_home_syncs_config_toml_and_hooks() {
    let fx = Fx::new("prep-codex");
    fs::write(fx.shared.join("config.toml"), "model = \"gpt\"\n").unwrap();
    fs::write(fx.shared.join("hooks.json"), "{\"hooks\":{}}").unwrap();
    let id = fx.add(Provider::Codex);
    let home = fx.run(Provider::Codex, &id).unwrap().unwrap();
    assert!(read(&home.join("config.toml")).contains("model"));
    assert!(read(&home.join("hooks.json")).contains("hooks"));
}

#[test]
fn a_broken_settings_file_does_not_block_the_spawn() {
    let fx = Fx::new("prep-broken");
    fs::write(fx.shared.join("settings.json"), "{ not json").unwrap();
    let id = fx.add(Provider::Claude);
    assert!(fx.run(Provider::Claude, &id).unwrap().is_some());
    assert_eq!(read(&fx.shared.join("settings.json")), "{ not json");
}

#[test]
fn a_home_that_is_a_link_is_refused() {
    let fx = Fx::new("prep-link");
    let id = fx.add(Provider::Claude);
    let home = fx.run(Provider::Claude, &id).unwrap().unwrap();
    let _ = remove_home(&home);
    let elsewhere = fx.root.join("elsewhere");
    fs::create_dir_all(&elsewhere).unwrap();
    crate::accounts::link::dir_link(&elsewhere, &home).unwrap();
    assert!(fx.run(Provider::Claude, &id).is_err());
    crate::accounts::link::remove_link_dir(&home).unwrap();
}

#[test]
fn claude_json_source_follows_the_config_dir_env() {
    let s = Path::new("/c");
    let h = Path::new("/home/u");
    assert_eq!(claude_json_source(s, None, h), h.join(".claude.json"));
    assert_eq!(claude_json_source(s, Some("  "), h), h.join(".claude.json"));
    assert_eq!(claude_json_source(s, Some("/c"), h), s.join(".claude.json"));
}
