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
mod tests;
