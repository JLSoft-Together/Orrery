use std::path::{Path, PathBuf};

use base64::Engine;

use crate::agent_env::shell_init::{is_nonce, BASH_INIT_FILE, PS_SHELL_INTEGRATION};

pub const PRESETS: [&str; 3] = ["claude", "codex", "shell"];

pub const PS_CWD_HOOK: &str = "if (-not $global:__AgentMonitorPrompt) {\n$global:__AgentMonitorPrompt = $function:prompt\nfunction global:prompt {\n$out = (& $global:__AgentMonitorPrompt) -join ''\n$loc = $executionContext.SessionState.Path.CurrentLocation\nif ($loc.Provider.Name -eq 'FileSystem') { $out += \"$([char]27)]9;9;`\"$($loc.ProviderPath)`\"$([char]27)\\\" }\n$out\n}\n}";

pub const BASH_PROMPT_COMMAND: &str = "printf '\\e]7;file://%s%s\\e\\\\' \"$HOSTNAME\" \"$PWD\"";

const AGENT_SESSION_VARS: [&str; 14] = [
    "CLAUDECODE",
    "CLAUDE_PID",
    "CLAUDE_EFFORT",
    "CLAUDE_CODE_CHILD_SESSION",
    "CLAUDE_CODE_SESSION_ID",
    "CLAUDE_CODE_SESSION_ATTENDED",
    "CLAUDE_CODE_ENTRYPOINT",
    "CLAUDE_CODE_EXECPATH",
    "CLAUDE_CODE_MESSAGING_SOCKET",
    "CLAUDE_CODE_MESSAGING_TOKEN",
    "CLAUDE_CODE_SSE_PORT",
    "CODEX_THREAD_ID",
    "CODEX_SANDBOX",
    "CODEX_SANDBOX_NETWORK_DISABLED",
];

#[derive(Debug, Clone, PartialEq)]
pub struct LaunchSpec {
    pub file: String,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
    pub integrated: bool,
}

pub fn is_session_id(v: &str) -> bool {
    let groups: Vec<&str> = v.split('-').collect();
    groups.len() == 5 && groups.iter().zip([8, 4, 4, 4, 12]).all(|(g, n)| g.len() == n && g.bytes().all(|b| b.is_ascii_hexdigit()))
}

pub fn encode_powershell(script: &str) -> String {
    let bytes: Vec<u8> = script.encode_utf16().flat_map(u16::to_le_bytes).collect();
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

pub fn safe_shell(shell_env: Option<&str>, mac: bool) -> String {
    match shell_env {
        Some(s) if s.starts_with('/') && !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"_./+-".contains(&b)) => s.to_owned(),
        _ if mac => "/bin/zsh".to_owned(),
        _ => "/bin/bash".to_owned(),
    }
}

#[derive(Debug, Clone, Default)]
pub struct AgentOpts {
    pub mcp: bool,
    pub name: Option<String>,
    pub shim: bool,
    pub zsh_init: Option<String>,
    pub nonce: Option<String>,
    pub model: Option<String>,
    pub permission: Option<String>,
    pub effort: Option<String>,
    pub fork: bool,
}

pub fn is_model_id(v: &str) -> bool {
    let mut chars = v.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphanumeric()) && v.len() <= 64 && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | ':'))
}

pub const CLAUDE_PERMISSIONS: [&str; 5] = ["plan", "acceptEdits", "auto", "manual", "dontAsk"];
pub const CODEX_SANDBOXES: [&str; 3] = ["read-only", "workspace-write", "danger-full-access"];
pub const CLAUDE_EFFORTS: [&str; 5] = ["low", "medium", "high", "xhigh", "max"];

fn launch_flags(preset: &str, opts: &AgentOpts) -> String {
    let model = opts.model.as_deref().filter(|m| is_model_id(m));
    let mut out = String::new();
    if let Some(m) = model {
        out.push_str(&format!(" {} {m}", if preset == "codex" { "-m" } else { "--model" }));
    }
    if preset == "codex" {
        if let Some(p) = opts.permission.as_deref().filter(|p| CODEX_SANDBOXES.contains(p)) {
            out.push_str(&format!(" -s {p}"));
        }
    } else {
        if let Some(p) = opts.permission.as_deref().filter(|p| CLAUDE_PERMISSIONS.contains(p)) {
            out.push_str(&format!(" --permission-mode {p}"));
        }
        if let Some(e) = opts.effort.as_deref().filter(|e| CLAUDE_EFFORTS.contains(e)) {
            out.push_str(&format!(" --effort {e}"));
        }
    }
    out
}

pub fn is_pane_name(v: &str) -> bool {
    let mut chars = v.chars();
    let Some(first) = chars.next() else { return false };
    v.trim() == v && first.is_alphanumeric() && v.chars().count() <= 40 && chars.all(|c| c.is_alphanumeric() || matches!(c, ' ' | '.' | '_' | '-' | '(' | ')'))
}

fn agent_command(preset: &str, windows: bool, resume: Option<&str>, session: Option<&str>, opts: &AgentOpts) -> String {
    let resume = resume.filter(|r| is_session_id(r));
    if preset == "codex" {
        let mcp = if !opts.mcp {
            String::new()
        } else if windows {
            " -c \"mcp_servers.orrery.url=$env:ORRERY_API/mcp\" -c mcp_servers.orrery.bearer_token_env_var=ORRERY_TOKEN".to_owned()
        } else {
            " -c \"mcp_servers.orrery.url=$ORRERY_API/mcp\" -c mcp_servers.orrery.bearer_token_env_var=ORRERY_TOKEN".to_owned()
        };
        return match resume {
            Some(r) if opts.fork => format!("codex{mcp} fork {r}"),
            Some(r) => format!("codex{mcp} resume {r}"),
            None => format!("codex{mcp}{}", launch_flags(preset, opts)),
        };
    }
    let base = match resume {
        Some(r) if opts.fork => {
            let id = session.filter(|s| is_session_id(s)).map(|s| format!(" --session-id {s}")).unwrap_or_default();
            let name = opts.name.as_deref().filter(|n| is_pane_name(n)).map(|n| format!(" -n '{n}'")).unwrap_or_default();
            format!("claude --resume {r} --fork-session{id}{name}")
        }
        Some(r) => format!("claude --resume {r}"),
        None => {
            let id = session.filter(|s| is_session_id(s)).map(|s| format!(" --session-id {s}")).unwrap_or_default();
            let name = opts.name.as_deref().filter(|n| is_pane_name(n)).map(|n| format!(" -n '{n}'")).unwrap_or_default();
            format!("claude{id}{name}{}", launch_flags(preset, opts))
        }
    };
    if !opts.mcp {
        return base;
    }
    format!("{base} --mcp-config {}", if windows { "$env:ORRERY_MCP_CONFIG" } else { "\"$ORRERY_MCP_CONFIG\"" })
}

pub fn windows_powershell(system_root: Option<&str>) -> String {
    let root = system_root.filter(|r| !r.is_empty()).unwrap_or("C:\\Windows").trim_end_matches('\\');
    format!("{root}\\System32\\WindowsPowerShell\\v1.0\\powershell.exe")
}

#[cfg(test)]
pub fn preset_command(preset: &str, windows: bool, env: &dyn Fn(&str) -> Option<String>, resume: Option<&str>, session: Option<&str>) -> LaunchSpec {
    preset_command_with(preset, windows, env, resume, session, &AgentOpts::default())
}

pub fn preset_command_with(preset: &str, windows: bool, env: &dyn Fn(&str) -> Option<String>, resume: Option<&str>, session: Option<&str>, opts: &AgentOpts) -> LaunchSpec {
    let nonce = opts.nonce.as_deref().filter(|n| preset == "shell" && is_nonce(n));
    let si = |n: &str| ("ORRERY_SI_NONCE".to_owned(), n.to_owned());
    if windows {
        let file = windows_powershell(env("SystemRoot").or_else(|| env("SYSTEMROOT")).as_deref());
        let shell_hook = if opts.shim { format!("{PS_CWD_HOOK}\n{}", crate::agent_env::shim::PS_SHIM_FIRST) } else { PS_CWD_HOOK.to_owned() };
        let script = match (preset, nonce) {
            ("shell", Some(_)) => format!("{shell_hook}\n{PS_SHELL_INTEGRATION}"),
            ("shell", None) => shell_hook,
            _ if opts.shim => format!("{PS_CWD_HOOK}; {}\n{}", agent_command(preset, true, resume, session, opts), crate::agent_env::shim::PS_SHIM_FIRST),
            _ => format!("{PS_CWD_HOOK}; {}", agent_command(preset, true, resume, session, opts)),
        };
        let args = vec!["-NoLogo".into(), "-NoExit".into(), "-EncodedCommand".into(), encode_powershell(&script)];
        return LaunchSpec { file, args, env: nonce.map(si).into_iter().collect(), integrated: nonce.is_some() };
    }
    let shell = safe_shell(env("SHELL").as_deref(), cfg!(target_os = "macos"));
    let bash = Path::new(&shell).file_name().is_some_and(|n| n == "bash");
    let hook = if bash { vec![("PROMPT_COMMAND".to_owned(), BASH_PROMPT_COMMAND.to_owned())] } else { Vec::new() };
    if preset == "shell" {
        let zsh = Path::new(&shell).file_name().is_some_and(|n| n == "zsh");
        let init = opts.zsh_init.as_deref().filter(|i| Path::new(i).is_absolute() && !i.contains('\''));
        let mut vars = hook;
        if let (Some(n), Some(dir), true) = (nonce, init, bash) {
            vars.push(si(n));
            let file = Path::new(dir).join(BASH_INIT_FILE).to_string_lossy().into_owned();
            return LaunchSpec { file: shell, args: vec!["--init-file".into(), file, "-i".into()], env: vars, integrated: true };
        }
        let wrap = zsh && (opts.shim || nonce.is_some());
        if let Some(dir) = init.filter(|_| wrap) {
            let user = env("ZDOTDIR").filter(|z| Path::new(z).is_absolute()).unwrap_or_default();
            vars.push(("ZDOTDIR".to_owned(), dir.to_owned()));
            vars.push(("AGENT_MONITOR_ZDOTDIR".to_owned(), user));
            if let Some(n) = nonce {
                vars.push(si(n));
                return LaunchSpec { file: shell, args: vec!["-l".into()], env: vars, integrated: true };
            }
        }
        return LaunchSpec { file: shell, args: vec!["-l".into()], env: vars, integrated: false };
    }
    let command = format!("{}; {}exec {shell} -l", agent_command(preset, false, resume, session, opts), after_agent_env(opts, &shell));
    LaunchSpec { file: shell, args: vec!["-l".into(), "-i".into(), "-c".into(), command], env: hook, integrated: false }
}

fn after_agent_env(opts: &AgentOpts, shell: &str) -> String {
    if !opts.shim {
        return String::new();
    }
    let path = "PATH=\"$ORRERY_SHIM_DIR:$PATH\" ";
    let zsh = Path::new(shell).file_name().is_some_and(|n| n == "zsh");
    match opts.zsh_init.as_deref().filter(|i| zsh && Path::new(i).is_absolute() && !i.contains('\'')) {
        Some(dir) => format!("{path}AGENT_MONITOR_ZDOTDIR=\"${{ZDOTDIR-}}\" ZDOTDIR='{dir}' "),
        None => path.to_owned(),
    }
}

pub fn child_env(vars: impl Iterator<Item = (String, String)>) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = vars
        .filter(|(k, _)| {
            let u = k.to_ascii_uppercase();
            !(["CCM_", "ORRERY_", "GOLAIM_", "ELECTRON_", "WEBVIEW2_"].iter().any(|p| u.starts_with(p)) || u == "NODE_OPTIONS" || AGENT_SESSION_VARS.contains(&u.as_str()))
        })
        .filter(|(k, _)| !["TERM", "COLORTERM", "FORCE_HYPERLINK", "TERM_PROGRAM", "TERM_PROGRAM_VERSION", "TERM_SESSION_ID"].contains(&k.as_str()))
        .collect();
    out.push(("TERM".into(), "xterm-256color".into()));
    out.push(("COLORTERM".into(), "truecolor".into()));
    out.push(("FORCE_HYPERLINK".into(), "1".into()));
    out
}

fn strip_verbatim(p: PathBuf) -> PathBuf {
    let s = p.to_string_lossy();
    match s.strip_prefix("\\\\?\\") {
        Some(rest) if rest.as_bytes().get(1) == Some(&b':') => PathBuf::from(rest),
        _ => p,
    }
}

fn unc(s: &str) -> bool {
    s.starts_with("\\\\") || s.starts_with("//")
}

pub fn resolve_cwd(cwd: Option<&str>, home: &Path) -> Option<PathBuf> {
    let Some(raw) = cwd.filter(|c| !c.is_empty()) else { return Some(home.to_path_buf()) };
    if unc(raw) || !Path::new(raw).is_absolute() {
        return None;
    }
    let real = strip_verbatim(std::fs::canonicalize(raw).ok()?);
    (!unc(&real.to_string_lossy()) && real.is_dir()).then_some(real)
}

#[cfg(test)]
mod tests {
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
}
