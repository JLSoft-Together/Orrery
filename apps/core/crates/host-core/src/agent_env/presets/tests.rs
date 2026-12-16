use super::*;

#[test]
fn session_ids_are_bare_uuids() {
    assert!(is_session_id("0f8fad5b-d9cb-469f-a165-70867728950e"));
    assert!(!is_session_id("0f8fad5b-d9cb-469f-a165-70867728950"));
    assert!(!is_session_id("0f8fad5b-d9cb-469f-a165-70867728950e; rm -rf /"));
    assert!(!is_session_id(""));
}

#[test]
fn powershell_gets_utf16_base64() {
    assert_eq!(encode_powershell("ab"), "YQBiAA==");
}

#[test]
fn windows_shell_and_agents_run_in_powershell_with_the_cwd_hook() {
    let env = |k: &str| (k == "SystemRoot").then(|| "D:\\Win".to_owned());
    let shell = preset_command("shell", true, &env, None, None);
    assert_eq!(shell.file, "D:\\Win\\System32\\WindowsPowerShell\\v1.0\\powershell.exe");
    assert_eq!(shell.args[..3], ["-NoLogo", "-NoExit", "-EncodedCommand"]);
    assert_eq!(shell.args[3], encode_powershell(PS_CWD_HOOK));
    let id = "0f8fad5b-d9cb-469f-a165-70867728950e";
    let claude = preset_command("claude", true, &env, None, Some(id));
    assert_eq!(claude.args[3], encode_powershell(&format!("{PS_CWD_HOOK}; claude --session-id {id}")));
    let codex = preset_command("codex", true, &env, Some(id), None);
    assert_eq!(codex.args[3], encode_powershell(&format!("{PS_CWD_HOOK}; codex resume {id}")));
    let bad = preset_command("claude", true, &env, Some("x; calc"), None);
    assert_eq!(bad.args[3], encode_powershell(&format!("{PS_CWD_HOOK}; claude")));
}

#[test]
fn posix_shells_are_checked_and_bash_reports_its_folder() {
    assert_eq!(safe_shell(Some("/usr/local/bin/fish"), true), "/usr/local/bin/fish");
    assert_eq!(safe_shell(Some("fish"), true), "/bin/zsh");
    assert_eq!(safe_shell(Some("/bin/sh; x"), false), "/bin/bash");
    let env = |k: &str| (k == "SHELL").then(|| "/bin/bash".to_owned());
    let shell = preset_command("shell", false, &env, None, None);
    assert_eq!((shell.file.as_str(), shell.args.clone()), ("/bin/bash", vec!["-l".to_owned()]));
    assert_eq!(shell.env, vec![("PROMPT_COMMAND".to_owned(), BASH_PROMPT_COMMAND.to_owned())]);
    let claude = preset_command("claude", false, &env, None, None);
    assert_eq!(claude.args, ["-l", "-i", "-c", "claude; exec /bin/bash -l"]);
}

#[test]
fn agents_get_the_orrery_mcp_flags_like_the_electron_presets() {
    let env = |k: &str| (k == "SHELL").then(|| "/bin/zsh".to_owned());
    let on = AgentOpts { mcp: true, name: Some("Fix 2".into()), ..Default::default() };
    let claude = preset_command_with("claude", false, &env, None, None, &on);
    assert_eq!(claude.args[3], "claude -n 'Fix 2' --mcp-config \"$ORRERY_MCP_CONFIG\"; exec /bin/zsh -l");
    let codex = preset_command_with("codex", false, &env, None, None, &on);
    assert_eq!(codex.args[3], "codex -c \"mcp_servers.orrery.url=$ORRERY_API/mcp\" -c mcp_servers.orrery.bearer_token_env_var=ORRERY_TOKEN; exec /bin/zsh -l");
    let win = preset_command_with("claude", true, &|_| None, None, None, &AgentOpts { mcp: true, name: Some("x'; calc".into()), ..Default::default() });
    assert_eq!(win.args[3], encode_powershell(&format!("{PS_CWD_HOOK}; claude --mcp-config $env:ORRERY_MCP_CONFIG")));
    assert!(!is_pane_name(" a") && !is_pane_name("-a") && is_pane_name("Đức 1"));
}

#[test]
fn fork_builds_the_per_cli_command_and_needs_a_valid_resume() {
    let env = |k: &str| (k == "SHELL").then(|| "/bin/zsh".to_owned());
    let id = "0f8fad5b-d9cb-469f-a165-70867728950e";
    let new = "1a2b3c4d-d9cb-469f-a165-70867728950e";
    let fork = AgentOpts { fork: true, name: Some("orrery (fork)".into()), ..Default::default() };
    let c = preset_command_with("claude", false, &env, Some(id), Some(new), &fork);
    assert_eq!(c.args[3], format!("claude --resume {id} --fork-session --session-id {new} -n 'orrery (fork)'; exec /bin/zsh -l"));
    let x = preset_command_with("codex", false, &env, Some(id), None, &fork);
    assert_eq!(x.args[3], format!("codex fork {id}; exec /bin/zsh -l"));
    let nofork = preset_command_with("claude", false, &env, None, None, &fork);
    assert_eq!(nofork.args[3], "claude -n 'orrery (fork)'; exec /bin/zsh -l");
    let bad = preset_command_with("claude", false, &env, Some("nope"), None, &fork);
    assert_eq!(bad.args[3], "claude -n 'orrery (fork)'; exec /bin/zsh -l");
    let named = preset_command_with("claude", false, &env, None, None, &AgentOpts { name: Some("quota-fix".into()), ..Default::default() });
    assert_eq!(named.args[3], "claude -n 'quota-fix'; exec /bin/zsh -l");
    let codex_named = preset_command_with("codex", false, &env, None, None, &AgentOpts { name: Some("quota-fix".into()), ..Default::default() });
    assert_eq!(codex_named.args[3], "codex; exec /bin/zsh -l");
    assert!(!is_pane_name("a'b") && !is_pane_name("a;b") && is_pane_name("a (fork)"));
}

#[test]
fn launch_options_are_whitelisted_flags_only() {
    let env = |k: &str| (k == "SHELL").then(|| "/bin/zsh".to_owned());
    let plan = AgentOpts { model: Some("opus".into()), permission: Some("plan".into()), effort: Some("high".into()), ..Default::default() };
    let c = preset_command_with("claude", false, &env, None, None, &plan);
    assert_eq!(c.args[3], "claude --model opus --permission-mode plan --effort high; exec /bin/zsh -l");
    let x = preset_command_with("codex", false, &env, None, None, &AgentOpts { model: Some("gpt-5.1".into()), permission: Some("read-only".into()), effort: Some("high".into()), ..Default::default() });
    assert_eq!(x.args[3], "codex -m gpt-5.1 -s read-only; exec /bin/zsh -l");
    let bad = AgentOpts { model: Some("opus; rm -rf /".into()), permission: Some("bypassPermissions".into()), effort: Some("$(calc)".into()), ..Default::default() };
    assert_eq!(preset_command_with("claude", false, &env, None, None, &bad).args[3], "claude; exec /bin/zsh -l");
    let sh = AgentOpts { model: Some("a b".into()), permission: Some("plan
".into()), ..Default::default() };
    assert_eq!(preset_command_with("claude", false, &env, None, None, &sh).args[3], "claude; exec /bin/zsh -l");
    assert!(!is_model_id("") && !is_model_id("-x") && !is_model_id("a`b") && !is_model_id("a$b") && !is_model_id(&"a".repeat(65)) && is_model_id("claude-opus-4.1"));
    let win = preset_command_with("claude", true, &|_| None, None, None, &plan);
    assert_eq!(win.args[3], encode_powershell(&format!("{PS_CWD_HOOK}; claude --model opus --permission-mode plan --effort high")));
    let resumed = preset_command_with("claude", true, &|_| None, Some("0f8fad5b-d9cb-469f-a165-70867728950e"), None, &plan);
    assert_eq!(resumed.args[3], encode_powershell(&format!("{PS_CWD_HOOK}; claude --resume 0f8fad5b-d9cb-469f-a165-70867728950e")));
}

#[cfg(unix)]
#[test]
fn shell_panes_with_shims_get_the_path_hook_and_the_zsh_wrappers() {
    let on = AgentOpts { shim: true, zsh_init: Some("/data/shell-init-tauri".into()), ..Default::default() };
    let zsh = |k: &str| match k {
        "SHELL" => Some("/bin/zsh".to_owned()),
        "ZDOTDIR" => Some("/home/u/zdot".to_owned()),
        _ => None,
    };
    let spec = preset_command_with("shell", false, &zsh, None, None, &on);
    assert_eq!(spec.env, vec![("ZDOTDIR".to_owned(), "/data/shell-init-tauri".to_owned()), ("AGENT_MONITOR_ZDOTDIR".to_owned(), "/home/u/zdot".to_owned())]);
    let off = preset_command_with("shell", false, &zsh, None, None, &AgentOpts { zsh_init: on.zsh_init.clone(), ..Default::default() });
    assert!(off.env.is_empty());
    let quoted = preset_command_with("shell", false, &zsh, None, None, &AgentOpts { shim: true, zsh_init: Some("/d'x".into()), ..Default::default() });
    assert!(quoted.env.is_empty());
    let agent = preset_command_with("claude", false, &zsh, None, None, &on);
    assert!(agent.env.is_empty());
    assert_eq!(agent.args[3], "claude; PATH=\"$ORRERY_SHIM_DIR:$PATH\" AGENT_MONITOR_ZDOTDIR=\"${ZDOTDIR-}\" ZDOTDIR='/data/shell-init-tauri' exec /bin/zsh -l");
    let bash = |k: &str| (k == "SHELL").then(|| "/bin/bash".to_owned());
    let agent_bash = preset_command_with("codex", false, &bash, None, None, &on);
    assert_eq!(agent_bash.args[3], "codex; PATH=\"$ORRERY_SHIM_DIR:$PATH\" exec /bin/bash -l");
    let mcp_on = AgentOpts { shim: true, mcp: true, ..Default::default() };
    let win_agent = preset_command_with("claude", true, &|_| None, None, None, &mcp_on);
    assert_eq!(win_agent.args[3], encode_powershell(&format!("{PS_CWD_HOOK}; claude --mcp-config $env:ORRERY_MCP_CONFIG\n{}", crate::agent_env::shim::PS_SHIM_FIRST)));
    let plain = preset_command_with("claude", false, &zsh, None, None, &AgentOpts::default());
    assert_eq!(plain.args[3], "claude; exec /bin/zsh -l");
    let win = preset_command_with("shell", true, &|_| None, None, None, &on);
    assert_eq!(win.args[3], encode_powershell(&format!("{PS_CWD_HOOK}\n{}", crate::agent_env::shim::PS_SHIM_FIRST)));
}

#[test]
fn child_env_drops_our_secrets_and_agent_vars() {
    let vars = [("CCM_APP_KEY", "k"), ("Path", "p"), ("ORRERY_TOKEN", "t"), ("CLAUDECODE", "1"), ("NODE_OPTIONS", "x"), ("TERM", "dumb"), ("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS", "y"), ("TERM_PROGRAM", "Apple_Terminal"), ("TERM_PROGRAM_VERSION", "455"), ("TERM_SESSION_ID", "s")];
    let out = child_env(vars.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())));
    let keys: Vec<&str> = out.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(keys, ["Path", "TERM", "COLORTERM", "FORCE_HYPERLINK"]);
    assert_eq!(out[1].1, "xterm-256color");
}

#[test]
fn cwd_must_be_an_absolute_existing_folder() {
    let home = std::env::temp_dir();
    assert_eq!(resolve_cwd(None, &home), Some(home.clone()));
    assert_eq!(resolve_cwd(Some(""), &home), Some(home.clone()));
    assert_eq!(resolve_cwd(Some("relative"), &home), None);
    assert_eq!(resolve_cwd(Some("\\\\server\\share"), &home), None);
    let dir = resolve_cwd(Some(&home.to_string_lossy()), &home).unwrap();
    assert!(dir.is_dir());
    assert!(!dir.to_string_lossy().starts_with("\\\\?\\"));
    let file = home.join(format!("orrery-shell-cwd-{}", std::process::id()));
    std::fs::write(&file, "x").unwrap();
    assert_eq!(resolve_cwd(Some(&file.to_string_lossy()), &home), None);
    let _ = std::fs::remove_file(file);
}

#[test]
fn integrated_shells_get_the_marks_script_and_the_nonce_only_for_shell_panes() {
    let n = "0123456789abcdef0123456789abcdef";
    let dir = std::env::temp_dir().join("shell-init-tauri").to_string_lossy().into_owned();
    let on = AgentOpts { nonce: Some(n.into()), zsh_init: Some(dir.clone()), ..Default::default() };
    let win = preset_command_with("shell", true, &|_| None, None, None, &on);
    assert!(win.integrated);
    assert_eq!(win.args[3], encode_powershell(&format!("{PS_CWD_HOOK}\n{PS_SHELL_INTEGRATION}")));
    assert_eq!(win.env, vec![("ORRERY_SI_NONCE".to_owned(), n.to_owned())]);
    let agent = preset_command_with("claude", true, &|_| None, None, None, &on);
    assert!(!agent.integrated && agent.env.is_empty());
    let bad = preset_command_with("shell", true, &|_| None, None, None, &AgentOpts { nonce: Some("x; calc".into()), ..Default::default() });
    assert!(!bad.integrated && bad.env.is_empty());
    let bash = |k: &str| (k == "SHELL").then(|| "/bin/bash".to_owned());
    let b = preset_command_with("shell", false, &bash, None, None, &on);
    assert!(b.integrated);
    assert_eq!(b.args, vec!["--init-file".to_owned(), Path::new(&dir).join(BASH_INIT_FILE).to_string_lossy().into_owned(), "-i".to_owned()]);
    assert!(b.env.contains(&("ORRERY_SI_NONCE".to_owned(), n.to_owned())) && b.env.iter().any(|(k, _)| k == "PROMPT_COMMAND"));
    let no_dir = preset_command_with("shell", false, &bash, None, None, &AgentOpts { nonce: Some(n.into()), ..Default::default() });
    assert!(!no_dir.integrated && no_dir.args == ["-l"]);
    let zsh = |k: &str| (k == "SHELL").then(|| "/bin/zsh".to_owned());
    let z = preset_command_with("shell", false, &zsh, None, None, &on);
    assert!(z.integrated && z.args == ["-l"]);
    assert!(z.env.contains(&("ZDOTDIR".to_owned(), dir.clone())) && z.env.contains(&("ORRERY_SI_NONCE".to_owned(), n.to_owned())));
    let fish = |k: &str| (k == "SHELL").then(|| "/usr/bin/fish".to_owned());
    assert!(!preset_command_with("shell", false, &fish, None, None, &on).integrated);
}
