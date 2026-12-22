use std::time::Duration;

use crate::client::AgentClient;
use crate::reply::HelloInfo;
use crate::wire::{AdbServer, sync};
use crate::{AdbError, AgentError, DEX, DEX_SHA, MAIN_CLASS, REMOTE_DEX, REMOTE_TOKEN, SERVICE};

pub const PROBE_TIMEOUT: Duration = Duration::from_millis(300);
pub const PROBE_RETRY: Duration = Duration::from_millis(1_500);
pub const START_WAIT: Duration = Duration::from_secs(3);
pub const POLL_EVERY: Duration = Duration::from_millis(50);
const SHELL_TIMEOUT: Duration = Duration::from_secs(10);
const PUSH_TIMEOUT: Duration = Duration::from_secs(60);
const SHUTDOWN_WAIT: Duration = Duration::from_millis(500);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plan {
    Reuse,
    Replace,
    Kill,
    Start,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Probe<'a> {
    Absent,
    Rejected,
    Running(&'a HelloInfo),
}

pub fn plan(probe: Probe<'_>, local_sha: &str, accept_other: bool) -> Plan {
    match probe {
        Probe::Absent => Plan::Start,
        Probe::Rejected => Plan::Kill,
        Probe::Running(h) if accept_other || h.sha.eq_ignore_ascii_case(local_sha) => Plan::Reuse,
        Probe::Running(_) => Plan::Replace,
    }
}

pub fn is_hex(s: &str, len: usize) -> bool {
    s.len() == len && s.bytes().all(|b| b.is_ascii_hexdigit())
}

pub fn start_command(sha: &str) -> Result<String, AgentError> {
    if !is_hex(sha, 64) {
        return Err(AgentError::Deploy("sha must be 64 hex chars".into()));
    }
    Ok(format!("CLASSPATH={REMOTE_DEX} setsid nohup app_process / {MAIN_CLASS} --sha {sha} >/dev/null 2>&1 &"))
}

pub fn kill_pattern() -> String {
    format!("^[^ ]*app_process[^ ]* / {}( |$)", MAIN_CLASS.replace('.', "\\."))
}

pub fn kill_command() -> String {
    format!("pkill -f '{}' 2>/dev/null; true", kill_pattern())
}

pub fn launch_command(sha: &str) -> Result<String, AgentError> {
    Ok(format!("{}; {}", kill_command(), start_command(sha)?))
}

pub fn sha_matches(info: Option<&HelloInfo>, local: &str) -> bool {
    info.is_some_and(|h| h.sha.eq_ignore_ascii_case(local))
}

pub fn sha_command() -> String {
    format!("sha256sum {REMOTE_DEX} 2>/dev/null")
}

pub fn parse_sha256sum(out: &str) -> Option<String> {
    let first = out.split_whitespace().next()?;
    is_hex(first, 64).then(|| first.to_ascii_lowercase())
}

pub fn needs_push(remote: Option<&str>, local: &str) -> bool {
    !remote.is_some_and(|r| r.eq_ignore_ascii_case(local))
}

pub fn parse_token(out: &str) -> Option<String> {
    let t = out.trim();
    is_hex(t, 32).then(|| t.to_ascii_lowercase())
}

pub async fn connect(server: &AdbServer, serial: &str, token: &str, timeout: Duration) -> Result<AgentClient, AgentError> {
    let fut = async {
        let s = server.device_service(serial, SERVICE).await?;
        let c = AgentClient::new(s);
        c.hello_within(token, timeout).await?;
        Ok::<_, AgentError>(c)
    };
    match tokio::time::timeout(timeout, fut).await {
        Ok(r) => r,
        Err(_) => Err(AgentError::Timeout(format!("connect {SERVICE}"))),
    }
}

async fn probe(server: &AdbServer, serial: &str, token: &str) -> (Option<AgentClient>, bool) {
    for limit in [PROBE_TIMEOUT, PROBE_RETRY] {
        match connect(server, serial, token, limit).await {
            Ok(c) => return (Some(c), false),
            Err(AgentError::Timeout(_) | AgentError::Adb(AdbError::Timeout(_))) => {}
            Err(e) if e.is_unauthorized() || matches!(e, AgentError::Closed | AgentError::NotSent(_) | AgentError::Proto(_)) => return (None, true),
            Err(_) => return (None, false),
        }
    }
    (None, false)
}

async fn sh(server: &AdbServer, serial: &str, cmd: &str) -> Result<String, AgentError> {
    let out = server.shell(serial, cmd, SHELL_TIMEOUT).await?;
    Ok(out.stdout)
}

pub async fn read_remote_token(server: &AdbServer, serial: &str) -> Result<Option<String>, AgentError> {
    let out = sh(server, serial, &format!("cat {REMOTE_TOKEN} 2>/dev/null")).await?;
    Ok(parse_token(&out))
}

async fn push_dex(server: &AdbServer, serial: &str) -> Result<(), AgentError> {
    let mtime = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as u32)
        .unwrap_or(0);
    match tokio::time::timeout(PUSH_TIMEOUT, sync::push(server, serial, DEX, REMOTE_DEX, 0o644, mtime)).await {
        Ok(r) => Ok(r?),
        Err(_) => Err(AgentError::Timeout(format!("push {REMOTE_DEX}"))),
    }
}

async fn wait_ready(server: &AdbServer, serial: &str, mut token: Option<String>, accept_other: bool) -> Result<(AgentClient, String), AgentError> {
    let deadline = tokio::time::Instant::now() + START_WAIT;
    loop {
        if token.is_none() {
            token = read_remote_token(server, serial).await?;
        }
        let last = match &token {
            None => AgentError::Deploy("agent wrote no token".into()),
            Some(t) => match connect(server, serial, t, PROBE_TIMEOUT).await {
                Ok(c) if accept_other || sha_matches(c.info(), DEX_SHA) => return Ok((c, t.clone())),
                Ok(c) => AgentError::Deploy(format!("agent sha {} != {DEX_SHA}", c.info().map(|h| h.sha.as_str()).unwrap_or("?"))),
                Err(e) => e,
            },
        };
        if last.is_unauthorized() {
            token = None;
        }
        if tokio::time::Instant::now() + POLL_EVERY > deadline {
            return Err(match last {
                AgentError::Timeout(_) => AgentError::Timeout(format!("agent not ready after {} ms", START_WAIT.as_millis())),
                e => AgentError::Deploy(format!("agent not ready after {} ms: {e}", START_WAIT.as_millis())),
            });
        }
        tokio::time::sleep(POLL_EVERY).await;
    }
}

pub async fn ensure(server: &AdbServer, serial: &str, known: Option<String>, accept_other: bool) -> Result<(AgentClient, String), AgentError> {
    let token = read_remote_token(server, serial).await?.or(known);
    let (client, rejected) = match &token {
        Some(t) => probe(server, serial, t).await,
        None => (None, false),
    };
    let p = match (&client, rejected) {
        (Some(c), _) => match c.info() {
            Some(h) => plan(Probe::Running(h), DEX_SHA, accept_other),
            None => Plan::Replace,
        },
        (None, true) => plan(Probe::Rejected, DEX_SHA, accept_other),
        (None, false) => plan(Probe::Absent, DEX_SHA, accept_other),
    };
    match p {
        Plan::Reuse => {
            if let (Some(c), Some(t)) = (client, &token) {
                return Ok((c, t.clone()));
            }
        }
        Plan::Replace => {
            if let Some(c) = client {
                let _ = c.shutdown().await;
                let _ = tokio::time::timeout(SHUTDOWN_WAIT, c.closed()).await;
            }
        }
        Plan::Kill | Plan::Start => {}
    }
    let remote = parse_sha256sum(&sh(server, serial, &sha_command()).await?);
    if needs_push(remote.as_deref(), DEX_SHA) {
        if p != Plan::Start {
            sh(server, serial, &kill_command()).await?;
        }
        push_dex(server, serial).await?;
    }
    sh(server, serial, &launch_command(DEX_SHA)?).await?;
    wait_ready(server, serial, token, accept_other).await
}

pub async fn attach(server: &AdbServer, serial: &str, known: Option<String>, timeout: Duration) -> Result<Option<(AgentClient, String)>, AgentError> {
    let found = async {
        let Some(token) = read_remote_token(server, serial).await?.or(known) else { return Ok(None) };
        let client = connect(server, serial, &token, timeout).await?;
        Ok(Some((client, token)))
    };
    match found.await {
        Err(AgentError::Adb(AdbError::Fail(_) | AdbError::NoDevice(_) | AdbError::ServerDown(_))) => Ok(None),
        r => r,
    }
}

#[cfg(test)]
#[path = "deploy_tests.rs"]
mod tests;
