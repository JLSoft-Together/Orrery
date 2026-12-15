use serde_json::json;

use super::*;

fn temp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("orrery-shim-{tag}-{}-{}", std::process::id(), core_desk::util::now_ms() as u64));
    std::fs::create_dir_all(&d).unwrap();
    std::fs::canonicalize(&d).unwrap()
}

#[test]
fn path_gets_the_shim_dir_first_once_under_the_existing_key() {
    let mut env = Map::new();
    env.insert("Path".into(), json!("C:\\a;c:\\SHIM;C:\\b;"));
    apply_shim_env(&mut env, true, "C:\\shim");
    assert_eq!(env["Path"], "C:\\shim;C:\\a;C:\\b");
    assert_eq!(env["ORRERY_SHIM_DIR"], "C:\\shim");
    assert!(!env.contains_key("PATH"));
    let mut unix = Map::new();
    apply_shim_env(&mut unix, false, "/s");
    assert_eq!(unix["PATH"], "/s");
    unix.insert("PATH".into(), json!("/a::/s:/b"));
    apply_shim_env(&mut unix, false, "/s");
    assert_eq!(unix["PATH"], "/s:/a:/b");
}

#[test]
fn agent_panes_name_the_shim_dir_but_keep_path_for_their_own_first_launch() {
    let mut agent = Map::new();
    agent.insert("Path".into(), json!("C:\\a"));
    apply_pane_shim_env(&mut agent, "claude", true, "C:\\shim");
    assert_eq!((agent["Path"].as_str(), agent["ORRERY_SHIM_DIR"].as_str()), (Some("C:\\a"), Some("C:\\shim")));
    let mut shell = Map::new();
    shell.insert("Path".into(), json!("C:\\a"));
    apply_pane_shim_env(&mut shell, "shell", true, "C:\\shim");
    assert_eq!(shell["Path"], "C:\\shim;C:\\a");
}

#[test]
fn loopback_skips_the_proxy_only_when_a_proxy_is_set() {
    let mut none = Map::new();
    none.insert("Path".into(), json!("C:\\a"));
    apply_loopback_no_proxy(&mut none, true);
    assert!(!none.contains_key("NO_PROXY"));
    let mut win = Map::new();
    win.insert("https_proxy".into(), json!("http://10.0.0.1:7890"));
    win.insert("No_Proxy".into(), json!("corp.local, LOCALHOST"));
    apply_loopback_no_proxy(&mut win, true);
    assert_eq!(win["No_Proxy"], "corp.local,LOCALHOST,127.0.0.1");
    assert!(!win.contains_key("NO_PROXY"));
    let mut fresh = Map::new();
    fresh.insert("HTTP_PROXY".into(), json!("http://p:1"));
    apply_loopback_no_proxy(&mut fresh, true);
    assert_eq!(fresh["NO_PROXY"], "127.0.0.1,localhost");
    let mut unix = Map::new();
    unix.insert("ALL_PROXY".into(), json!("socks5://p:1"));
    apply_loopback_no_proxy(&mut unix, false);
    assert_eq!((unix["NO_PROXY"].as_str(), unix["no_proxy"].as_str()), (Some("127.0.0.1,localhost"), Some("127.0.0.1,localhost")));
    let mut star = Map::new();
    star.insert("HTTPS_PROXY".into(), json!("http://p:1"));
    star.insert("no_proxy".into(), json!("*"));
    apply_loopback_no_proxy(&mut star, false);
    assert_eq!(star["no_proxy"], "*");
    assert!(!star.contains_key("NO_PROXY"));
    let mut empty = Map::new();
    empty.insert("HTTPS_PROXY".into(), json!(" "));
    apply_loopback_no_proxy(&mut empty, false);
    assert!(empty.len() == 1);
}

#[test]
fn powershell_shells_route_claude_and_codex_through_the_shim_ahead_of_ps1_files() {
    assert!(PS_SHIM_FIRST.contains("function global:claude { & (Join-Path $env:ORRERY_SHIM_DIR 'claude.cmd') @args }"));
    assert!(PS_SHIM_FIRST.contains("function global:codex { & (Join-Path $env:ORRERY_SHIM_DIR 'codex.cmd') @args }"));
    assert!(PS_SHIM_FIRST.starts_with("if ($env:ORRERY_SHIM_DIR) {"));
}

#[test]
fn the_files_are_named_per_platform_and_windows_ones_use_crlf() {
    let names: Vec<String> = shim_files(false).into_iter().map(|f| f.0).collect();
    assert_eq!(names, ["claude", "codex"]);
    let win = shim_files(true);
    assert_eq!(win[0].0, "claude.cmd");
    assert!(win[0].1.contains("where \"$PATH:claude\""));
    assert!(win[0].1.contains("\r\n") && !win[0].1.replace("\r\n", "").contains('\n'));
    assert!(win[0].1.contains("if \"%__orr_a:~0,9%\"==\"--resume=\" set \"__orr_keep=1\""));
    assert!(win[1].1.contains("mcp_servers.orrery.bearer_token_env_var=ORRERY_TOKEN %*"));
    assert!(win[0].1.contains("exit /b 9009"));
}

#[test]
fn shims_are_written_once_and_the_zsh_wrappers_hand_zdotdir_back() {
    let base = temp("write");
    let dir = base.join("shell-shim");
    assert!(write_shims(&dir, false));
    assert!(write_shims(&dir, false));
    assert!(dir.join("claude").is_file() && dir.join("codex").is_file());
    let init = base.join("shell-init-tauri");
    assert!(write_zsh_init(&init));
    let rc = std::fs::read_to_string(init.join(".zshrc")).unwrap();
    assert!(rc.contains("ORRERY_SHIM_DIR") && rc.contains("add-zsh-hook precmd __agent_monitor_cwd"));
    assert!(std::fs::read_to_string(init.join(".zshenv")).unwrap().contains("builtin source \"$ZDOTDIR/.zshenv\""));
    assert_eq!(shim_dir_for(&base.join("orrery-mcp.json")), Some(base.join("shell-shim")));
    assert_eq!(shim_dir_for(Path::new("relative.json")), None);
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn wrappers_read_the_active_pointer_and_respect_a_user_chosen_dir() {
    let sh = shim_files(false);
    assert!(sh[0].1.contains("IFS= read -r acc < \"$ORRERY_ACCOUNTS_DIR/claude.active\""));
    assert!(sh[0].1.contains("[ \"${CLAUDE_CONFIG_DIR-}\" = \"${ORRERY_INJECTED_CLAUDE_DIR-}\" ]"));
    assert!(sh[1].1.contains("codex.active") && sh[1].1.contains("export CODEX_HOME") && !sh[1].1.contains("CLAUDE_CONFIG_DIR"));
    let win = shim_files(true);
    assert!(win[0].1.contains("set /p __orr_acc=<\"%ORRERY_ACCOUNTS_DIR%\\claude.active\""));
    assert!(win[0].1.contains("if /i not \"%CLAUDE_CONFIG_DIR%\"==\"%ORRERY_INJECTED_CLAUDE_DIR%\" goto acc_done"));
    assert!(win[1].1.contains("codex.active") && win[1].1.contains("set \"CODEX_HOME=%__orr_acc%\""));
    let mut env = Map::new();
    apply_accounts_env(&mut env, "/d/accounts");
    assert_eq!(env["ORRERY_ACCOUNTS_DIR"], "/d/accounts");
}

#[cfg(windows)]
mod run_win {
    use std::process::Command;

    use super::*;

    fn rig(tag: &str) -> (PathBuf, PathBuf, PathBuf) {
        let base = PathBuf::from(temp(tag).to_string_lossy().trim_start_matches("\\\\?\\"));
        let real = base.join("real");
        std::fs::create_dir_all(&real).unwrap();
        for (agent, var) in [("claude", "CLAUDE_CONFIG_DIR"), ("codex", "CODEX_HOME")] {
            std::fs::write(real.join(format!("{agent}.cmd")), format!("@echo off\r\necho HOME=%{var}%\r\n")).unwrap();
        }
        let shim = base.join("shell-shim");
        assert!(write_shims(&shim, true));
        let accounts = base.join("accounts");
        std::fs::create_dir_all(&accounts).unwrap();
        (base, shim, accounts)
    }

    fn run(shim: &Path, real: &Path, agent: &str, envs: &[(&str, &str)]) -> String {
        let path = format!("{};{};C:\\Windows\\System32", shim.display(), real.display());
        let file = shim.join(format!("{agent}.cmd"));
        let out = Command::new("cmd").arg("/c").arg(&file).arg("--version").env_clear().env("SystemRoot", "C:\\Windows").env("PATH", path).envs(envs.iter().copied()).output().unwrap();
        String::from_utf8_lossy(&out.stdout).lines().find(|l| l.starts_with("HOME=")).unwrap_or("").to_owned()
    }

    #[test]
    fn the_active_pointer_sets_the_home_and_a_user_value_wins() {
        let (base, shim, accounts) = rig("acc-win");
        let real = base.join("real");
        let home = base.join("acc home").join("home");
        std::fs::create_dir_all(&home).unwrap();
        let dir = accounts.to_string_lossy().into_owned();
        let envs = [("ORRERY_ACCOUNTS_DIR", dir.as_str())];
        assert_eq!(run(&shim, &real, "claude", &envs), "HOME=");
        std::fs::write(accounts.join("claude.active"), "\r\n").unwrap();
        assert_eq!(run(&shim, &real, "claude", &envs), "HOME=");
        std::fs::write(accounts.join("claude.active"), format!("{}\n", home.display())).unwrap();
        assert_eq!(run(&shim, &real, "claude", &envs), format!("HOME={}", home.display()));
        assert_eq!(run(&shim, &real, "codex", &envs), "HOME=");
        std::fs::write(accounts.join("codex.active"), format!("{}\n", home.display())).unwrap();
        assert_eq!(run(&shim, &real, "codex", &envs), format!("HOME={}", home.display()));
        let mine = [("ORRERY_ACCOUNTS_DIR", dir.as_str()), ("CLAUDE_CONFIG_DIR", "C:\\mine")];
        assert_eq!(run(&shim, &real, "claude", &mine), "HOME=C:\\mine");
        let injected = home.to_string_lossy().into_owned();
        let stale = [("ORRERY_ACCOUNTS_DIR", dir.as_str()), ("CLAUDE_CONFIG_DIR", injected.as_str()), ("ORRERY_INJECTED_CLAUDE_DIR", injected.as_str())];
        assert_eq!(run(&shim, &real, "claude", &stale), format!("HOME={injected}"));
        std::fs::write(accounts.join("claude.active"), "C:\\does\\not\\exist\n").unwrap();
        assert_eq!(run(&shim, &real, "claude", &envs), "HOME=");
        let _ = std::fs::remove_dir_all(&base);
    }
}

#[cfg(unix)]
mod run {
    use std::process::Command;

    use super::*;

    fn rig(tag: &str) -> (PathBuf, PathBuf) {
        let base = temp(tag);
        let real = base.join("real");
        std::fs::create_dir_all(&real).unwrap();
        for agent in ["claude", "codex"] {
            let f = real.join(agent);
            std::fs::write(&f, "#!/bin/sh\nprintf '%s\\n' \"$@\"\n").unwrap();
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let shim = base.join("shell-shim");
        assert!(write_shims(&shim, false));
        (base, shim)
    }

    fn run(shim: &Path, real: Option<&Path>, agent: &str, args: &[&str], envs: &[(&str, &str)]) -> (i32, Vec<String>) {
        let mut path = shim.to_string_lossy().into_owned();
        if let Some(r) = real {
            path = format!("{path}:{}", r.display());
        }
        let out = Command::new(shim.join(agent)).args(args).env_clear().env("PATH", format!("{path}:/usr/bin:/bin")).envs(envs.iter().copied()).output().unwrap();
        (out.status.code().unwrap_or(-1), String::from_utf8_lossy(&out.stdout).lines().map(str::to_owned).collect())
    }

    #[test]
    fn claude_gets_a_session_id_and_the_mcp_config_unless_the_user_chose() {
        let (base, shim) = rig("claude");
        let real = base.join("real");
        let cfg = base.join("orrery-mcp.json");
        std::fs::write(&cfg, "{}").unwrap();
        let envs = [("ORRERY_MCP_CONFIG", cfg.to_str().unwrap())];
        let (code, out) = run(&shim, Some(&real), "claude", &["-p", "hi"], &envs);
        assert_eq!(code, 0);
        assert_eq!(&out[..2], ["-p", "hi"]);
        assert_eq!(out[2], "--session-id");
        let id = &out[3];
        assert!(id.len() == 36 && id.as_bytes()[14] == b'4', "{id}");
        assert_eq!(&out[4..], ["--mcp-config", cfg.to_str().unwrap()]);
        let (_, out) = run(&shim, Some(&real), "claude", &["--resume", "abc"], &envs);
        assert_eq!(out, ["--resume", "abc", "--mcp-config", cfg.to_str().unwrap()]);
        let (_, out) = run(&shim, Some(&real), "claude", &["--session-id=x"], &envs);
        assert!(!out.contains(&"--session-id".to_owned()));
        for plain in [vec!["mcp", "list"], vec!["--version"], vec!["-p", "--", "x"]] {
            let (_, out) = run(&shim, Some(&real), "claude", &plain, &envs);
            assert_eq!(out, plain);
        }
        let (_, out) = run(&shim, Some(&real), "claude", &["x"], &[]);
        assert_eq!(out.len(), 3);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn codex_gets_the_mcp_url_only_with_api_and_token() {
        let (base, shim) = rig("codex");
        let real = base.join("real");
        let (_, out) = run(&shim, Some(&real), "codex", &["exec"], &[("ORRERY_API", "http://127.0.0.1:9"), ("ORRERY_TOKEN", "t")]);
        assert_eq!(out, ["-c", "mcp_servers.orrery.url=http://127.0.0.1:9/mcp", "-c", "mcp_servers.orrery.bearer_token_env_var=ORRERY_TOKEN", "exec"]);
        let (_, out) = run(&shim, Some(&real), "codex", &["exec"], &[]);
        assert_eq!(out, ["exec"]);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn a_missing_agent_exits_127_and_the_shim_never_runs_itself() {
        let (base, shim) = rig("none");
        let (code, out) = run(&shim, None, "claude", &["x"], &[]);
        assert_eq!(code, 127);
        assert!(out.is_empty());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn the_active_pointer_sets_the_home_and_a_user_value_wins() {
        let (base, shim) = rig("acc");
        let real = base.join("real");
        for agent in ["claude", "codex"] {
            std::fs::write(real.join(agent), "#!/bin/sh\nprintf 'HOME=%s\\n' \"${CLAUDE_CONFIG_DIR-}${CODEX_HOME-}\"\n").unwrap();
        }
        let accounts = base.join("accounts");
        let home = base.join("acc home").join("home");
        std::fs::create_dir_all(&home).unwrap();
        std::fs::create_dir_all(&accounts).unwrap();
        let dir = accounts.to_string_lossy().into_owned();
        let h = home.to_string_lossy().into_owned();
        let envs = [("ORRERY_ACCOUNTS_DIR", dir.as_str())];
        let home_line = |out: Vec<String>| out.into_iter().find(|l| l.starts_with("HOME=")).unwrap_or_default();
        assert_eq!(home_line(run(&shim, Some(&real), "claude", &["--version"], &envs).1), "HOME=");
        std::fs::write(accounts.join("claude.active"), format!("{h}\n")).unwrap();
        assert_eq!(home_line(run(&shim, Some(&real), "claude", &["--version"], &envs).1), format!("HOME={h}"));
        let mine = [("ORRERY_ACCOUNTS_DIR", dir.as_str()), ("CLAUDE_CONFIG_DIR", "/mine")];
        assert_eq!(home_line(run(&shim, Some(&real), "claude", &["--version"], &mine).1), "HOME=/mine");
        let _ = std::fs::remove_dir_all(&base);
    }
}

#[cfg(windows)]
mod run_win_auth {
    use std::process::Command;

    use super::*;

    fn out(shim: &Path, real: &Path, agent: &str, envs: &[(&str, &str)]) -> String {
        let path = format!("{};{};C:\\Windows\\System32", shim.display(), real.display());
        let o = Command::new("cmd").arg("/c").arg(shim.join(format!("{agent}.cmd"))).arg("--version").env_clear().env("SystemRoot", "C:\\Windows").env("PATH", path).envs(envs.iter().copied()).output().unwrap();
        String::from_utf8_lossy(&o.stdout).lines().find(|l| l.starts_with("AUTH=")).unwrap_or("").to_owned()
    }

    #[test]
    fn an_applied_account_drops_inherited_auth_and_keeps_plain_headers() {
        let base = PathBuf::from(temp("auth-win").to_string_lossy().trim_start_matches("\\\\?\\"));
        let real = base.join("real");
        std::fs::create_dir_all(&real).unwrap();
        std::fs::write(real.join("claude.cmd"), "@echo off\r\necho AUTH=[%ANTHROPIC_API_KEY%][%CLAUDE_CODE_OAUTH_REFRESH_TOKEN%][%ANTHROPIC_CUSTOM_HEADERS%][%OPENAI_API_KEY%]\r\n").unwrap();
        std::fs::write(real.join("codex.cmd"), "@echo off\r\necho AUTH=[%OPENAI_API_KEY%][%CODEX_API_KEY%][%ANTHROPIC_API_KEY%]\r\n").unwrap();
        let shim = base.join("shell-shim");
        assert!(write_shims(&shim, true));
        let accounts = base.join("accounts");
        let home = base.join("acc").join("home");
        std::fs::create_dir_all(&home).unwrap();
        std::fs::create_dir_all(&accounts).unwrap();
        let dir = accounts.to_string_lossy().into_owned();
        let auth = [("ORRERY_ACCOUNTS_DIR", dir.as_str()), ("ANTHROPIC_API_KEY", "sk"), ("CLAUDE_CODE_OAUTH_REFRESH_TOKEN", "rt"), ("ANTHROPIC_CUSTOM_HEADERS", "X-Api-Key: k!x"), ("OPENAI_API_KEY", "oa"), ("CODEX_API_KEY", "ck")];
        assert_eq!(out(&shim, &real, "claude", &auth), "AUTH=[sk][rt][X-Api-Key: k!x][oa]");
        std::fs::write(accounts.join("claude.active"), format!("{}\n", home.display())).unwrap();
        std::fs::write(accounts.join("codex.active"), format!("{}\n", home.display())).unwrap();
        assert_eq!(out(&shim, &real, "claude", &auth), "AUTH=[][][][oa]");
        assert_eq!(out(&shim, &real, "codex", &auth), "AUTH=[][][sk]");
        let plain = [("ORRERY_ACCOUNTS_DIR", dir.as_str()), ("ANTHROPIC_CUSTOM_HEADERS", "X-Trace: 1")];
        assert_eq!(out(&shim, &real, "claude", &plain), "AUTH=[][][X-Trace: 1][]");
        let _ = std::fs::remove_dir_all(&base);
    }
}

#[cfg(unix)]
mod run_auth {
    use std::process::Command;

    use super::*;

    #[test]
    fn an_applied_account_drops_inherited_auth_and_keeps_plain_headers() {
        let base = temp("auth");
        let real = base.join("real");
        std::fs::create_dir_all(&real).unwrap();
        for agent in ["claude", "codex"] {
            let f = real.join(agent);
            std::fs::write(&f, "#!/bin/sh\nprintf 'AUTH=[%s][%s][%s][%s]\\n' \"${ANTHROPIC_API_KEY-}\" \"${CLAUDE_CODE_OAUTH_REFRESH_TOKEN-}\" \"${ANTHROPIC_CUSTOM_HEADERS-}\" \"${OPENAI_API_KEY-}\"\n").unwrap();
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let shim = base.join("shell-shim");
        assert!(write_shims(&shim, false));
        let accounts = base.join("accounts");
        let home = base.join("acc").join("home");
        std::fs::create_dir_all(&home).unwrap();
        std::fs::create_dir_all(&accounts).unwrap();
        let dir = accounts.to_string_lossy().into_owned();
        let path = format!("{}:{}:/usr/bin:/bin", shim.display(), real.display());
        let out = |agent: &str, envs: &[(&str, &str)]| {
            let o = Command::new(shim.join(agent)).arg("--version").env_clear().env("PATH", &path).envs(envs.iter().copied()).output().unwrap();
            String::from_utf8_lossy(&o.stdout).lines().find(|l| l.starts_with("AUTH=")).unwrap_or("").to_owned()
        };
        let auth = [("ORRERY_ACCOUNTS_DIR", dir.as_str()), ("ANTHROPIC_API_KEY", "sk"), ("CLAUDE_CODE_OAUTH_REFRESH_TOKEN", "rt"), ("ANTHROPIC_CUSTOM_HEADERS", "X-Api-Key: k"), ("OPENAI_API_KEY", "oa")];
        assert_eq!(out("claude", &auth), "AUTH=[sk][rt][X-Api-Key: k][oa]");
        std::fs::write(accounts.join("claude.active"), format!("{}\n", home.display())).unwrap();
        std::fs::write(accounts.join("codex.active"), format!("{}\n", home.display())).unwrap();
        assert_eq!(out("claude", &auth), "AUTH=[][][][oa]");
        assert_eq!(out("codex", &auth), "AUTH=[sk][rt][X-Api-Key: k][]");
        let plain = [("ORRERY_ACCOUNTS_DIR", dir.as_str()), ("ANTHROPIC_CUSTOM_HEADERS", "X-Trace: 1")];
        assert_eq!(out("claude", &plain), "AUTH=[][][X-Trace: 1][]");
        let _ = std::fs::remove_dir_all(&base);
    }
}
