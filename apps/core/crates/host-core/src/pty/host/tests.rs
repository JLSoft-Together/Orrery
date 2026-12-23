use super::*;

#[test]
fn a_shell_spawn_is_resolved_in_home_and_counted() {
    let home = std::env::temp_dir();
    let mut panes = Panes::default();
    let reply = answer(&json!({ "t": "resolve", "rid": "r1", "msg": { "preset": "shell", "cols": 80, "rows": 24 } }), &mut panes, &home, None).unwrap();
    assert_eq!(reply["ok"], true);
    assert_eq!(reply["rid"], "r1");
    assert!(reply["file"].as_str().is_some_and(|f| !f.is_empty()));
    assert_eq!(reply["env"]["TERM"], "xterm-256color");
    assert!(reply["env"].get("CCM_APP_KEY").is_none());
    let id = reply["id"].as_str().unwrap().to_owned();
    assert_eq!(panes.live.get(&id), Some(&true));
    assert_eq!(panes.dirs().len(), 1);
    assert!(answer(&json!({ "t": "exited", "id": id, "code": 0 }), &mut panes, &home, None).is_none());
    assert_eq!(panes.live.get(&id), Some(&false));
    assert!(panes.dirs()[0].exited);
    answer(&json!({ "t": "removed", "id": id }), &mut panes, &home, None);
    assert!(panes.live.is_empty() && panes.dirs().is_empty());
}

#[test]
fn without_mcp_the_accounts_come_from_the_data_dir_of_this_core() {
    let data = std::env::temp_dir().join("orrery-own-data");
    assert_eq!(accounts_for(None, Some(&data)), data.join("accounts"));
    let core = std::env::temp_dir().join("missing-core");
    let host = PtyHost::new(Weak::new(), core, Vec::new(), "1".into(), data.join("pty.log"));
    assert_eq!(host.fresh_panes().data.as_deref(), Some(data.as_path()));
}

#[test]
fn bad_spawns_are_refused_with_the_core_error_names() {
    let home = std::env::temp_dir();
    let msg = |m: Value| resolve("r", &m, 0, &home, None).0["message"].clone();
    assert_eq!(msg(json!({ "preset": "deepseek" })), "preset");
    assert_eq!(msg(json!({ "preset": "rm" })), "preset");
    assert_eq!(msg(json!({ "preset": "shell", "cwd": "relative/dir" })), "cwd");
    assert_eq!(msg(json!({ "preset": "shell", "resume": "0f8fad5b-d9cb-469f-a165-70867728950e" })), "preset");
    assert_eq!(msg(json!({ "preset": "claude", "resume": "nope" })), "preset");
    assert_eq!(resolve("r", &json!({ "preset": "shell" }), MAX_LIVE, &home, None).0["message"], "limit");
    let resumed = resolve("r", &json!({ "preset": "claude", "resume": "0f8fad5b-d9cb-469f-a165-70867728950e" }), 0, &home, None).0;
    assert_eq!(resumed["agentSession"], "0f8fad5b-d9cb-469f-a165-70867728950e");
}

#[test]
fn fork_needs_a_resume_id_and_an_agent_preset() {
    let home = std::env::temp_dir();
    let id = "0f8fad5b-d9cb-469f-a165-70867728950e";
    let msg = |m: Value| resolve("r", &m, 0, &home, None).0;
    assert_eq!(msg(json!({ "preset": "claude", "fork": true }))["message"], "preset");
    assert_eq!(msg(json!({ "preset": "shell", "resume": id, "fork": true }))["message"], "preset");
    assert_eq!(msg(json!({ "preset": "deepseek", "resume": id, "fork": true }))["message"], "preset");
    let session = "1a2b3c4d-d9cb-469f-a165-70867728950e";
    let forked = msg(json!({ "preset": "claude", "resume": id, "fork": true, "session": session, "name": "x (fork)" }));
    assert_eq!(forked["agentSession"], session);
    let codex = msg(json!({ "preset": "codex", "resume": id, "fork": true }));
    assert!(codex.get("agentSession").is_none());
}

#[test]
fn cwd_reports_are_validated_and_tracked_per_pane() {
    let home = std::env::temp_dir();
    let mut panes = Panes::default();
    panes.dirs.insert("x".into(), PaneDir { cwd: "/old".into(), live_cwd: None, exited: false });
    let ok = answer(&json!({ "t": "cwd", "rid": "c", "id": "x", "cwd": home.to_string_lossy() }), &mut panes, &home, None).unwrap();
    assert!(ok["cwd"].is_string());
    assert!(panes.dirs["x"].live_cwd.is_some());
    let bad = answer(&json!({ "t": "cwd", "rid": "c", "id": "x", "cwd": "nope" }), &mut panes, &home, None).unwrap();
    assert!(bad["cwd"].is_null());
    assert!(answer(&json!({ "t": "wt", "rid": "w", "msg": { "t": "wt.list" } }), &mut panes, &home, None).is_none());
}

#[test]
fn live_roots_keep_start_and_current_folders_of_running_panes() {
    let dirs = vec![
        PaneDir { cwd: "/a".into(), live_cwd: Some("/a/b".into()), exited: false },
        PaneDir { cwd: "/a".into(), live_cwd: None, exited: false },
        PaneDir { cwd: "/gone".into(), live_cwd: Some("/gone/x".into()), exited: true },
    ];
    assert_eq!(live_roots(&dirs), vec!["/a".to_owned(), "/a/b".to_owned()]);
}
#[cfg(windows)]
#[test]
fn an_integrated_shell_gets_a_nonce_and_powershell_keeps_its_marks() {
    let home = std::env::temp_dir();
    let on = resolve("r", &json!({ "preset": "shell", "integrate": true }), 0, &home, None).0;
    let si = on["si"].as_str().unwrap_or_default().to_owned();
    assert!(crate::agent_env::shell_init::is_nonce(&si), "{on}");
    assert_eq!(on["env"]["ORRERY_SI_NONCE"], si.as_str());
    let off = resolve("r", &json!({ "preset": "shell" }), 0, &home, None).0;
    assert!(off.get("si").is_none() && off["env"].get("ORRERY_SI_NONCE").is_none());
    let agent = resolve("r", &json!({ "preset": "claude", "integrate": true }), 0, &home, None).0;
    assert!(agent.get("si").is_none());
}

struct AccFx {
    root: PathBuf,
    accounts: PathBuf,
    shared: PathBuf,
    json: PathBuf,
}

impl AccFx {
    fn new(tag: &str) -> AccFx {
        let root = std::env::temp_dir().join(format!("orrery-pty-acc-{tag}-{}-{}", std::process::id(), uuid()));
        let shared = root.join("shared");
        std::fs::create_dir_all(&shared).unwrap();
        std::fs::write(shared.join("settings.json"), "{}").unwrap();
        let json = root.join("user.claude.json");
        std::fs::write(&json, "{}").unwrap();
        AccFx { accounts: root.join("data").join("accounts"), root, shared, json }
    }

    fn add(&self, p: Provider) -> String {
        core_desk::accounts::store::Store::new(&self.accounts).add_entry(p, "a@b", None, 1.0).unwrap().id
    }

    fn resolve(&self, msg: Value) -> Value {
        let home = std::env::temp_dir();
        let prep = |p: Provider, id: &str| core_desk::accounts::prepare::prepare_in(&self.accounts, p, id, &self.shared, &self.json);
        resolve_with("r", &msg, 0, &home, None, &self.accounts, &prep).0
    }
}

impl Drop for AccFx {
    fn drop(&mut self) {
        for p in Provider::ALL {
            if let Ok(rd) = std::fs::read_dir(self.accounts.join(p.as_str())) {
                for e in rd.filter_map(Result::ok) {
                    let _ = core_desk::accounts::remove::remove_home(&e.path().join("home"));
                }
            }
        }
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

#[test]
fn a_claude_pane_with_an_account_gets_its_home_and_no_api_key() {
    let fx = AccFx::new("claude");
    let id = fx.add(Provider::Claude);
    let r = fx.resolve(json!({ "preset": "claude", "account": id }));
    assert_eq!(r["ok"], true, "{r}");
    let home = fx.accounts.join("claude").join(&id).join("home");
    assert_eq!(r["env"]["CLAUDE_CONFIG_DIR"], home.to_string_lossy().as_ref());
    for k in ["ANTHROPIC_API_KEY", "ANTHROPIC_AUTH_TOKEN", "CLAUDE_CODE_OAUTH_TOKEN", "AWS_BEARER_TOKEN_BEDROCK"] {
        assert!(r["env"].get(k).is_none(), "{k}");
    }
    assert!(r.get("accountMissing").is_none());
    assert!(home.is_dir());
}

#[test]
fn a_codex_pane_with_an_account_gets_codex_home_and_other_presets_ignore_the_field() {
    let fx = AccFx::new("codex");
    let id = fx.add(Provider::Codex);
    let r = fx.resolve(json!({ "preset": "codex", "account": id }));
    assert_eq!(r["env"]["CODEX_HOME"], fx.accounts.join("codex").join(&id).join("home").to_string_lossy().as_ref());
    assert!(r["env"].get("OPENAI_API_KEY").is_none() && r["env"].get("CODEX_API_KEY").is_none());
    let shell = fx.resolve(json!({ "preset": "shell", "account": id }));
    assert_eq!(shell["ok"], true);
    assert!(shell["env"].get("CODEX_HOME").is_none() && shell["env"].get("CLAUDE_CONFIG_DIR").is_none());
}

#[test]
fn no_account_or_system_leaves_the_env_exactly_as_before() {
    let fx = AccFx::new("system");
    let strip = |mut r: Value| {
        r["id"] = Value::Null;
        r
    };
    let plain = strip(fx.resolve(json!({ "preset": "claude" })));
    assert_eq!(strip(fx.resolve(json!({ "preset": "claude", "account": "system" }))), plain);
    assert_eq!(strip(fx.resolve(json!({ "preset": "claude", "account": "" }))), plain);
    assert!(plain.get("accountMissing").is_none());
    assert!(!fx.accounts.exists());
}

#[test]
fn a_removed_account_opens_with_the_system_login_and_says_so() {
    let fx = AccFx::new("missing");
    let plain = fx.resolve(json!({ "preset": "claude" }));
    let r = fx.resolve(json!({ "preset": "claude", "account": "zz99zz99" }));
    assert_eq!(r["ok"], true);
    assert_eq!(r["accountMissing"], true);
    assert_eq!(r["env"], plain["env"]);
    let shell = fx.resolve(json!({ "preset": "shell", "account": "zz99zz99" }));
    assert!(shell.get("accountMissing").is_none());
}

#[test]
fn an_account_whose_home_cannot_be_prepared_fails_with_account() {
    let fx = AccFx::new("broken");
    let id = fx.add(Provider::Claude);
    let home = fx.accounts.join("claude").join(&id).join("home");
    let elsewhere = fx.root.join("elsewhere");
    std::fs::create_dir_all(&elsewhere).unwrap();
    std::fs::create_dir_all(home.parent().unwrap()).unwrap();
    core_desk::accounts::link::dir_link(&elsewhere, &home).unwrap();
    let r = fx.resolve(json!({ "preset": "claude", "account": id }));
    assert_eq!((r["ok"].clone(), r["message"].clone()), (json!(false), json!("account")));
    let _ = core_desk::accounts::link::remove_link_dir(&home);
}

#[test]
fn init_lists_the_app_the_remote_and_the_native_origin() {
    let origins = app_origins("http://127.0.0.1:4317");
    let msg = init_message("tok", &origins, "1.2.3");
    assert_eq!(msg["t"], "init");
    assert_eq!(msg["token"], "tok");
    assert_eq!(msg["appVersion"], "1.2.3");
    assert_eq!(msg["origins"], json!(["http://127.0.0.1:4317", REMOTE_ORIGIN, NATIVE_ORIGIN]));
}

#[test]
fn the_core_owns_a_pty_host_that_points_back_without_a_cycle() {
    let (core, dir) = crate::testing::temp_core("pty-host");
    assert_eq!(core.pty.origins, app_origins(&core.origin));
    assert!(core.pty.core.upgrade().is_some_and(|c| Arc::ptr_eq(&c, &core)));
    assert!(core.pty.census(Duration::from_millis(10)).is_some_and(|rows| rows.is_empty()));
    let weak = Arc::downgrade(&core);
    drop(core);
    assert!(weak.upgrade().is_none());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn prepare_starts_no_core_and_each_core_tries_its_own_fresh_spawn() {
    let (a, dir_a) = crate::testing::temp_core("pty-fresh-a");
    let (b, dir_b) = crate::testing::temp_core("pty-fresh-b");
    assert!(lock(&a.pty.host).is_none());
    let err = a.pty.endpoint().err().unwrap_or_default();
    assert!(err.starts_with("orrery-core not found at "), "{err}");
    assert!(lock(&a.pty.host).is_none());
    assert!(lock(&b.pty.host).is_none());
    a.pty.stop();
    assert_eq!(a.pty.endpoint().err().as_deref(), Some("pty host stopped"));
    assert!(b.pty.endpoint().is_err_and(|e| e.starts_with("orrery-core not found")));
    let _ = std::fs::remove_dir_all(dir_a);
    let _ = std::fs::remove_dir_all(dir_b);
}

#[test]
fn the_ui_may_name_a_new_pane_but_never_one_that_exists() {
    let home = std::env::temp_dir();
    let want = "0f8fad5b-d9cb-469f-a165-70867728950e";
    let named = |p: &str| resolve("r", &json!({ "preset": "shell", "pane": p }), 0, &home, None).0["id"].as_str().unwrap().to_owned();
    assert_eq!(named(want), want);
    assert_ne!(named("../x"), "../x");
    let mut panes = Panes::default();
    let ask = json!({ "t": "resolve", "rid": "r", "msg": { "preset": "shell", "pane": want } });
    let first = answer(&ask, &mut panes, &home, None).unwrap();
    let second = answer(&ask, &mut panes, &home, None).unwrap();
    assert_eq!(first["id"], want);
    assert_ne!(second["id"], want);
    assert_eq!(second["ok"], true);
}
