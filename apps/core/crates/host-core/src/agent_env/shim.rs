use std::path::{Path, PathBuf};

use core_desk::accounts::env::{auth_vars, AUTH_HEADER_MARKS, HEADERS_VAR};
use core_desk::accounts::Provider;
use serde_json::{Map, Value};

const AGENTS: [&str; 2] = ["claude", "codex"];
const CLAUDE_SUBCOMMANDS: [&str; 23] = [
    "agents", "attach", "auth", "auto-mode", "config", "doctor", "gateway", "import", "install", "kill", "logs", "mcp", "migrate-installer", "plugin", "plugins", "purge", "respawn", "rm", "setup-token", "stop",
    "ultrareview", "update", "upgrade",
];
const KEEP_ID: [&str; 6] = ["-r", "--resume", "-c", "--continue", "--session-id", "--from-pr"];
const NO_INJECT: [&str; 4] = ["-v", "--version", "-h", "--help"];

pub const PS_SHIM_FIRST: &str = "if ($env:ORRERY_SHIM_DIR) { $env:Path = (@($env:ORRERY_SHIM_DIR) + @($env:Path -split ';' | Where-Object { $_ -and $_ -ne $env:ORRERY_SHIM_DIR })) -join ';'; function global:claude { & (Join-Path $env:ORRERY_SHIM_DIR 'claude.cmd') @args }; function global:codex { & (Join-Path $env:ORRERY_SHIM_DIR 'codex.cmd') @args } }";

const ZSH_SHIM_FIRST: &str = r#"[[ -n "$ORRERY_SHIM_DIR" ]] && path=("$ORRERY_SHIM_DIR" "${(@)path:#$ORRERY_SHIM_DIR}")"#;

fn not_found(agent: &str) -> String {
    format!("orrery: {agent} not found in PATH")
}

fn posix_find(agent: &str) -> Vec<String> {
    let mut v: Vec<String> = ["#!/bin/sh", "self=${0%/*}", "real=", "old_ifs=$IFS", "IFS=:", "set -f", "for d in $PATH; do", "  [ -n \"$d\" ] && [ \"$d\" != \"$self\" ] || continue"].map(String::from).to_vec();
    v.push(format!("  if [ -f \"$d/{agent}\" ] && [ -x \"$d/{agent}\" ]; then real=$d/{agent}; break; fi"));
    v.extend(["done", "set +f", "IFS=$old_ifs"].map(String::from));
    v.push(format!("if [ -z \"$real\" ]; then printf '%s\\n' '{}' >&2; exit 127; fi", not_found(agent)));
    v.extend(posix_account(agent));
    v
}

fn home_var(agent: &str) -> (&'static str, &'static str) {
    if agent == "codex" {
        ("CODEX_HOME", "ORRERY_INJECTED_CODEX_HOME")
    } else {
        ("CLAUDE_CONFIG_DIR", "ORRERY_INJECTED_CLAUDE_DIR")
    }
}

fn posix_account(agent: &str) -> Vec<String> {
    let (var, injected) = home_var(agent);
    let file = format!("\"$ORRERY_ACCOUNTS_DIR/{agent}.active\"");
    let mut v = vec![
        "acc=".to_owned(),
        format!("if [ -n \"${{ORRERY_ACCOUNTS_DIR-}}\" ] && [ -f {file} ]; then IFS= read -r acc < {file} || :; fi"),
        "acc=${acc%\"$(printf '\\r')\"}".to_owned(),
        format!("if [ -n \"$acc\" ] && [ -d \"$acc\" ] && {{ [ -z \"${{{var}-}}\" ] || [ \"${{{var}-}}\" = \"${{{injected}-}}\" ]; }}; then"),
        format!("  {var}=$acc; export {var}; {injected}=$acc; export {injected}"),
    ];
    v.extend(posix_drop_auth(agent));
    v.push("fi".to_owned());
    v
}

fn posix_shim(agent: &str) -> String {
    let mut v = posix_find(agent);
    if agent == "codex" {
        v.extend(
            [
                "if [ -n \"${ORRERY_API-}\" ] && [ -n \"${ORRERY_TOKEN-}\" ]; then",
                "  exec \"$real\" -c \"mcp_servers.orrery.url=$ORRERY_API/mcp\" -c mcp_servers.orrery.bearer_token_env_var=ORRERY_TOKEN \"$@\"",
                "fi",
                "exec \"$real\" \"$@\"",
                "",
            ]
            .map(String::from),
        );
        return v.join("\n");
    }
    let keep: Vec<String> = KEEP_ID.iter().map(|f| if f.starts_with("--") { format!("{f}|{f}=*") } else { (*f).to_owned() }).collect();
    v.extend(["inject=1".to_owned(), "keep=".to_owned(), format!("case \"${{1-}}\" in {}) inject= ;; esac", CLAUDE_SUBCOMMANDS.join("|"))]);
    v.extend(["for a in \"$@\"; do", "  case \"$a\" in", "    --) inject=; break ;;"].map(String::from));
    v.push(format!("    {}) inject= ;;", NO_INJECT.join("|")));
    v.push(format!("    {}) keep=1 ;;", keep.join("|")));
    v.extend(["  esac", "done", "[ -n \"$inject\" ] || exec \"$real\" \"$@\"", "if [ -z \"$keep\" ]; then"].map(String::from));
    v.push(r#"  sid=$(od -An -N16 -tx1 /dev/urandom 2>/dev/null | tr -d ' \n' | sed -n 's/^\(.\{8\}\)\(.\{4\}\).\(.\{3\}\).\(.\{3\}\)\(.\{12\}\)$/\1-\2-4\3-a\4-\5/p')"#.to_owned());
    v.extend(
        [
            "  if [ -n \"$sid\" ]; then set -- \"$@\" --session-id \"$sid\"; fi",
            "fi",
            "if [ -n \"${ORRERY_MCP_CONFIG-}\" ] && [ -f \"$ORRERY_MCP_CONFIG\" ]; then set -- \"$@\" --mcp-config \"$ORRERY_MCP_CONFIG\"; fi",
            "exec \"$real\" \"$@\"",
            "",
        ]
        .map(String::from),
    );
    v.join("\n")
}

fn windows_head(agent: &str) -> Vec<String> {
    let mut v = vec!["@echo off".to_owned(), "setlocal EnableExtensions DisableDelayedExpansion".to_owned(), "set \"__orr_real=\"".to_owned()];
    v.push(format!("for /f \"delims=\" %%P in ('where \"$PATH:{agent}\" 2^>nul') do if not defined __orr_real if /i not \"%%~dpP\"==\"%~dp0\" ("));
    v.extend(["  if /i \"%%~xP\"==\".exe\" set \"__orr_real=%%P\"", "  if /i \"%%~xP\"==\".cmd\" set \"__orr_real=%%P\"", "  if /i \"%%~xP\"==\".bat\" set \"__orr_real=%%P\"", ")"].map(String::from));
    v.push(format!("if not defined __orr_real (echo {}>&2& exit /b 9009)", not_found(agent)));
    v.extend(windows_account(agent));
    v
}

fn windows_account(agent: &str) -> Vec<String> {
    let (var, injected) = home_var(agent);
    let file = format!("\"%ORRERY_ACCOUNTS_DIR%\\{agent}.active\"");
    let mut v = vec![
        "set \"__orr_acc=\"".to_owned(),
        "if not defined ORRERY_ACCOUNTS_DIR goto acc_done".to_owned(),
        format!("if not exist {file} goto acc_done"),
        format!("set /p __orr_acc=<{file}"),
        "if not defined __orr_acc goto acc_done".to_owned(),
        "if not exist \"%__orr_acc%\\\" goto acc_done".to_owned(),
        format!("if not defined {var} goto acc_set"),
        format!("if /i not \"%{var}%\"==\"%{injected}%\" goto acc_done"),
        ":acc_set".to_owned(),
        format!("set \"{var}=%__orr_acc%\""),
        format!("set \"{injected}=%__orr_acc%\""),
    ];
    v.extend(windows_drop_auth(agent));
    v.push(":acc_done".to_owned());
    v
}

fn agent_auth_vars(agent: &str) -> &'static [&'static str] {
    Provider::parse(agent).map_or(&[], auth_vars)
}

fn posix_drop_auth(agent: &str) -> Vec<String> {
    let mut v = vec![format!("  unset {}", agent_auth_vars(agent).join(" "))];
    if agent == "claude" {
        let marks: Vec<String> = AUTH_HEADER_MARKS.iter().map(|m| format!("*{m}*")).collect();
        v.push(format!("  case $(printf '%s' \"${{{HEADERS_VAR}-}}\" | tr '[:upper:]' '[:lower:]') in {}) unset {HEADERS_VAR} ;; esac", marks.join("|")));
    }
    v
}

fn windows_drop_auth(agent: &str) -> Vec<String> {
    let mut v: Vec<String> = agent_auth_vars(agent).iter().map(|k| format!("set \"{k}=\"")).collect();
    if agent == "claude" {
        v.extend([format!("if not defined {HEADERS_VAR} goto acc_done"), "set \"__orr_drop=\"".to_owned(), "setlocal EnableDelayedExpansion".to_owned(), format!("set \"__orr_h=!{HEADERS_VAR}!\"")]);
        v.extend(AUTH_HEADER_MARKS.iter().map(|m| format!("set \"__orr_h=!__orr_h:{m}=!\"")));
        v.push(format!("if not \"!__orr_h!\"==\"!{HEADERS_VAR}!\" set \"__orr_drop=1\""));
        v.extend(["endlocal & set \"__orr_drop=%__orr_drop%\"".to_owned(), format!("if defined __orr_drop set \"{HEADERS_VAR}=\""), "set \"__orr_drop=\"".to_owned()]);
    }
    v
}

fn windows_shim(agent: &str) -> String {
    let mut v = windows_head(agent);
    if agent == "codex" {
        v.extend(
            [
                "if not defined ORRERY_API goto plain",
                "if not defined ORRERY_TOKEN goto plain",
                "\"%__orr_real%\" -c \"mcp_servers.orrery.url=%ORRERY_API%/mcp\" -c mcp_servers.orrery.bearer_token_env_var=ORRERY_TOKEN %*",
                "exit /b %ERRORLEVEL%",
                ":plain",
                "\"%__orr_real%\" %*",
                "exit /b %ERRORLEVEL%",
                "",
            ]
            .map(String::from),
        );
        return v.join("\r\n");
    }
    v.extend(["set \"__orr_inject=1\"", "set \"__orr_keep=\"", "set \"__orr_first=1\"", ":scan", "if \"%~1\"==\"\" goto run", "set \"__orr_a=%~1\""].map(String::from));
    v.push(format!("if defined __orr_first for %%S in ({}) do if \"%__orr_a%\"==\"%%S\" set \"__orr_inject=\"", CLAUDE_SUBCOMMANDS.join(" ")));
    v.extend(["set \"__orr_first=\"", "if \"%__orr_a%\"==\"--\" (set \"__orr_inject=\" & goto run)"].map(String::from));
    v.push(format!("for %%F in ({}) do if \"%__orr_a%\"==\"%%F\" set \"__orr_inject=\"", NO_INJECT.join(" ")));
    v.push(format!("for %%F in ({}) do if \"%__orr_a%\"==\"%%F\" set \"__orr_keep=1\"", KEEP_ID.join(" ")));
    for f in KEEP_ID.iter().filter(|f| f.starts_with("--")) {
        v.push(format!("if \"%__orr_a:~0,{}%\"==\"{f}=\" set \"__orr_keep=1\"", f.len() + 1));
    }
    v.extend(["shift", "goto scan", ":run", "if not defined __orr_inject (", "  \"%__orr_real%\" %*", "  exit /b %ERRORLEVEL%", ")", "set \"__orr_tail=\"", "if defined __orr_keep goto mcp"].map(String::from));
    v.push(r#"for /f "delims=" %%G in ('"%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe" -NoLogo -NoProfile -NonInteractive -Command [guid]::NewGuid^(^).Guid') do set "__orr_tail=--session-id %%G""#.to_owned());
    v.extend([":mcp", "if defined ORRERY_MCP_CONFIG if exist \"%ORRERY_MCP_CONFIG%\" set \"__orr_tail=%__orr_tail% --mcp-config \"%ORRERY_MCP_CONFIG%\"\"", "\"%__orr_real%\" %* %__orr_tail%", "exit /b %ERRORLEVEL%", ""].map(String::from));
    v.join("\r\n")
}

pub fn shim_files(windows: bool) -> Vec<(String, String)> {
    AGENTS.iter().map(|a| (if windows { format!("{a}.cmd") } else { (*a).to_owned() }, if windows { windows_shim(a) } else { posix_shim(a) })).collect()
}

fn write_if_changed(file: &Path, body: &str, mode: u32) -> std::io::Result<()> {
    if std::fs::read_to_string(file).is_ok_and(|c| c == body) {
        return Ok(());
    }
    std::fs::write(file, body)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(file, std::fs::Permissions::from_mode(mode))?;
    }
    let _ = mode;
    Ok(())
}

pub fn write_shims(dir: &Path, windows: bool) -> bool {
    let run = || -> std::io::Result<()> {
        std::fs::create_dir_all(dir)?;
        shim_files(windows).iter().try_for_each(|(name, body)| write_if_changed(&dir.join(name), body, 0o755))
    };
    run().is_ok()
}

pub fn shim_dir_for(mcp_config: &Path) -> Option<PathBuf> {
    mcp_config.parent().filter(|p| p.is_absolute()).map(|p| p.join("shell-shim"))
}

pub fn init_dir_for(mcp_config: &Path) -> Option<PathBuf> {
    mcp_config.parent().filter(|p| p.is_absolute()).map(|p| p.join("shell-init-tauri"))
}

pub fn zsh_files() -> Vec<(&'static str, String)> {
    let pass = |file: &str| {
        [
            "__agent_monitor_dir=\"$ZDOTDIR\"".to_owned(),
            "ZDOTDIR=\"${AGENT_MONITOR_ZDOTDIR:-$HOME}\"".to_owned(),
            format!("[[ -r \"$ZDOTDIR/{file}\" ]] && builtin source \"$ZDOTDIR/{file}\""),
            "AGENT_MONITOR_ZDOTDIR=\"$ZDOTDIR\"".to_owned(),
            "ZDOTDIR=\"$__agent_monitor_dir\"".to_owned(),
            "unset __agent_monitor_dir".to_owned(),
            String::new(),
        ]
        .join("\n")
    };
    let rc = [
        "ZDOTDIR=\"${AGENT_MONITOR_ZDOTDIR:-$HOME}\"",
        "unset AGENT_MONITOR_ZDOTDIR",
        "[[ -r \"$ZDOTDIR/.zshrc\" ]] && builtin source \"$ZDOTDIR/.zshrc\"",
        ZSH_SHIM_FIRST,
        r#"__agent_monitor_cwd() { builtin printf '\e]7;file://%s%s\e\\' "$HOST" "$PWD" }"#,
        "autoload -Uz add-zsh-hook && add-zsh-hook precmd __agent_monitor_cwd",
        &crate::agent_env::shell_init::zsh_integration(),
        "",
    ]
    .join("\n");
    let login = ["ZDOTDIR=\"${AGENT_MONITOR_ZDOTDIR:-$HOME}\"", "unset AGENT_MONITOR_ZDOTDIR", "[[ -r \"$ZDOTDIR/.zlogin\" ]] && builtin source \"$ZDOTDIR/.zlogin\"", ""].join("\n");
    vec![(".zshenv", pass(".zshenv")), (".zprofile", pass(".zprofile")), (".zshrc", rc), (".zlogin", login)]
}

pub fn write_zsh_init(dir: &Path) -> bool {
    let run = || -> std::io::Result<()> {
        std::fs::create_dir_all(dir)?;
        zsh_files().iter().try_for_each(|(name, body)| write_if_changed(&dir.join(name), body, 0o644))
    };
    run().is_ok()
}

pub fn apply_shim_env(env: &mut Map<String, Value>, windows: bool, dir: &str) {
    let key = env.keys().find(|k| k.eq_ignore_ascii_case("PATH")).cloned().unwrap_or_else(|| if windows { "Path".into() } else { "PATH".into() });
    let sep = if windows { ';' } else { ':' };
    let same = |d: &str| if windows { d.eq_ignore_ascii_case(dir) } else { d == dir };
    let current = env.get(&key).and_then(Value::as_str).unwrap_or("").to_owned();
    let rest: Vec<&str> = current.split(sep).filter(|d| !d.is_empty() && !same(d)).collect();
    let joined = std::iter::once(dir).chain(rest).collect::<Vec<_>>().join(&sep.to_string());
    env.insert(key, Value::String(joined));
    env.insert("ORRERY_SHIM_DIR".into(), Value::String(dir.to_owned()));
}

pub fn apply_pane_shim_env(env: &mut Map<String, Value>, preset: &str, windows: bool, dir: &str) {
    if preset == "shell" {
        apply_shim_env(env, windows, dir);
    } else {
        env.insert("ORRERY_SHIM_DIR".into(), Value::String(dir.to_owned()));
    }
}

pub fn apply_accounts_env(env: &mut Map<String, Value>, dir: &str) {
    env.insert("ORRERY_ACCOUNTS_DIR".into(), Value::String(dir.to_owned()));
}

const PROXY_VARS: [&str; 3] = ["HTTP_PROXY", "HTTPS_PROXY", "ALL_PROXY"];
const LOOPBACK: [&str; 2] = ["127.0.0.1", "localhost"];

fn with_loopback(current: &str) -> String {
    let mut parts: Vec<String> = current.split(',').map(str::trim).filter(|p| !p.is_empty()).map(str::to_owned).collect();
    if parts.iter().any(|p| p == "*") {
        return parts.join(",");
    }
    for host in LOOPBACK {
        if !parts.iter().any(|p| p.eq_ignore_ascii_case(host)) {
            parts.push(host.to_owned());
        }
    }
    parts.join(",")
}

pub fn apply_loopback_no_proxy(env: &mut Map<String, Value>, windows: bool) {
    let proxied = env.iter().any(|(k, v)| PROXY_VARS.contains(&k.to_ascii_uppercase().as_str()) && v.as_str().is_some_and(|s| !s.trim().is_empty()));
    if !proxied {
        return;
    }
    let keys: Vec<String> = env.keys().filter(|k| if windows { k.eq_ignore_ascii_case("NO_PROXY") } else { *k == "NO_PROXY" || *k == "no_proxy" }).cloned().collect();
    let targets = if keys.is_empty() { if windows { vec!["NO_PROXY".to_owned()] } else { vec!["NO_PROXY".to_owned(), "no_proxy".to_owned()] } } else { keys };
    for k in targets {
        let next = with_loopback(env.get(&k).and_then(Value::as_str).unwrap_or(""));
        env.insert(k, Value::String(next));
    }
}

#[cfg(test)]
mod tests;
