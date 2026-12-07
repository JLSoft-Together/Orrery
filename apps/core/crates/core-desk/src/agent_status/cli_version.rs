use std::collections::BTreeMap;
use std::time::Duration;

use serde_json::{json, Value};

use crate::accounts::status::resolve_program;
use crate::claude::proc::{run, RunOpts};
use crate::run::proc::process_env;

pub const VERSION_TIMEOUT: Duration = Duration::from_secs(5);
const OUTPUT_CAP: usize = 8 * 1024;

fn looks_like_version(token: &str) -> bool {
    let t = token.trim_start_matches('v');
    let core = t.split(['-', '+']).next().unwrap_or("");
    let parts: Vec<&str> = core.split('.').collect();
    parts.len() >= 3 && parts.iter().all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
}

pub fn parse_version(out: &str) -> Option<String> {
    let line = out.lines().map(str::trim).find(|l| !l.is_empty())?;
    let token = line.split_whitespace().find(|t| looks_like_version(t))?;
    Some(token.trim_start_matches('v').to_string())
}

pub fn probe_with(bin: &str, env: &BTreeMap<String, String>, timeout: Duration) -> Option<String> {
    let args = vec!["--version".to_string()];
    let out = run(RunOpts { file: bin, args: &args, cwd: ".", env, stdin: None, timeout, tree: true, cap: OUTPUT_CAP })?;
    if out.timed_out || out.code != Some(0) {
        return None;
    }
    parse_version(&out.stdout)
}

pub fn probe_all(claude_bin: &str, codex_bin: &str, timeout: Duration) -> Value {
    let env = process_env();
    let (claude, codex) = std::thread::scope(|s| {
        let c = s.spawn(|| probe_with(claude_bin, &env, timeout));
        let x = s.spawn(|| probe_with(codex_bin, &env, timeout));
        (c.join().ok().flatten(), x.join().ok().flatten())
    });
    json!({ "claude": claude, "codex": codex })
}

pub fn probe_system() -> Value {
    probe_all(&resolve_program("claude"), &resolve_program("codex"), VERSION_TIMEOUT)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU32, Ordering};

    static SEQ: AtomicU32 = AtomicU32::new(0);

    fn fake_dir() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ccm-cli-version-{}-{}", std::process::id(), SEQ.fetch_add(1, Ordering::SeqCst)));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn fake_bin(dir: &std::path::Path, name: &str, body_win: &str, body_unix: &str) -> String {
        if cfg!(windows) {
            let f = dir.join(format!("{name}.cmd"));
            std::fs::write(&f, format!("@echo off\r\n{body_win}\r\n")).unwrap();
            f.to_string_lossy().into_owned()
        } else {
            let f = dir.join(name);
            std::fs::write(&f, format!("#!/bin/sh\n{body_unix}\n")).unwrap();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o755)).unwrap();
            }
            f.to_string_lossy().into_owned()
        }
    }

    #[test]
    fn parses_claude_and_codex_banners() {
        assert_eq!(parse_version("2.1.332 (Claude Code)\n").as_deref(), Some("2.1.332"));
        assert_eq!(parse_version("codex-cli 0.169.0\n").as_deref(), Some("0.169.0"));
        assert_eq!(parse_version("\n\nv3.0.1-beta.2 extra").as_deref(), Some("3.0.1-beta.2"));
    }

    #[test]
    fn rejects_text_without_a_version() {
        assert_eq!(parse_version(""), None);
        assert_eq!(parse_version("command not found"), None);
        assert_eq!(parse_version("1.2 only two parts"), None);
        assert_eq!(parse_version("a.b.c"), None);
    }

    #[test]
    fn probes_a_fake_binary() {
        let dir = fake_dir();
        let bin = fake_bin(&dir, "fakeclaude", "echo 2.1.400 (Claude Code)", "echo '2.1.400 (Claude Code)'");
        assert_eq!(probe_with(&bin, &process_env(), Duration::from_secs(5)).as_deref(), Some("2.1.400"));
    }

    #[test]
    fn a_failing_or_missing_binary_gives_none() {
        let dir = fake_dir();
        let bad = fake_bin(&dir, "failing", "echo 9.9.9\r\nexit /b 3", "echo 9.9.9\nexit 3");
        assert_eq!(probe_with(&bad, &process_env(), Duration::from_secs(5)), None);
        let missing = dir.join("nothing-here").to_string_lossy().into_owned();
        assert_eq!(probe_with(&missing, &process_env(), Duration::from_secs(5)), None);
    }

    #[test]
    fn a_hung_binary_is_cut_at_the_timeout() {
        let dir = fake_dir();
        let slow = fake_bin(&dir, "slow", "ping -n 30 127.0.0.1 >nul", "sleep 30");
        let started = std::time::Instant::now();
        assert_eq!(probe_with(&slow, &process_env(), Duration::from_millis(400)), None);
        assert!(started.elapsed() < Duration::from_secs(10));
    }

    #[test]
    fn probe_all_reports_each_binary_on_its_own() {
        let dir = fake_dir();
        let claude = fake_bin(&dir, "c", "echo 2.1.1", "echo 2.1.1");
        let v = probe_all(&claude, &dir.join("nothing").to_string_lossy(), Duration::from_secs(5));
        assert_eq!(v, json!({ "claude": "2.1.1", "codex": null }));
    }
}
