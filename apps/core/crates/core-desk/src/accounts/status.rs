use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use base64::Engine;
use serde_json::Value;

use super::{default_root, Provider};
use crate::claude::proc::{run, RunOpts};
use crate::run::proc::process_env;

pub const STATUS_TIMEOUT: Duration = Duration::from_secs(5);
const OUTPUT_CAP: usize = 64 * 1024;
const NOT_LOGGED_IN: &str = "not logged in";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Status {
    pub logged_in: bool,
    pub email: Option<String>,
    pub plan: Option<String>,
    pub expires_at: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusError {
    NoBinary,
    Timeout,
    BadOutput,
}

#[derive(Clone, Debug)]
pub struct Bins {
    pub claude: String,
    pub codex: String,
}

impl Bins {
    pub fn system() -> Self {
        Bins { claude: resolve_program("claude"), codex: resolve_program("codex") }
    }

    pub fn program(&self, p: Provider) -> &str {
        match p {
            Provider::Claude => &self.claude,
            Provider::Codex => &self.codex,
        }
    }
}

pub fn resolve_program(name: &str) -> String {
    if !cfg!(windows) {
        return name.to_string();
    }
    let path = std::env::var_os("PATH").unwrap_or_default();
    for dir in std::env::split_paths(&path) {
        for ext in ["exe", "cmd", "bat"] {
            let f = dir.join(format!("{name}.{ext}"));
            if f.is_file() {
                return f.to_string_lossy().into_owned();
            }
        }
    }
    name.to_string()
}

pub fn env_for(provider: Provider, home: Option<&Path>) -> BTreeMap<String, String> {
    let mut env = process_env();
    if let Some(h) = home {
        env.insert(provider.env_var().to_string(), h.to_string_lossy().into_owned());
    }
    env
}

fn run_cli(bin: &str, args: &[&str], env: &BTreeMap<String, String>, timeout: Duration) -> Result<(Option<i32>, String), StatusError> {
    let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    let out = run(RunOpts { file: bin, args: &args, cwd: ".", env, stdin: None, timeout, tree: true, cap: OUTPUT_CAP }).ok_or(StatusError::NoBinary)?;
    if out.timed_out {
        return Err(StatusError::Timeout);
    }
    Ok((out.code, format!("{}\n{}", out.stdout, out.stderr)))
}

fn text_of(o: &serde_json::Map<String, Value>, k: &str) -> Option<String> {
    o.get(k).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(str::to_string)
}

pub fn parse_claude_status(stdout: &str) -> Option<Status> {
    let t = stdout.trim();
    let v: Value = serde_json::from_str(t).ok().or_else(|| {
        let (a, b) = (t.find('{')?, t.rfind('}')?);
        serde_json::from_str(t.get(a..=b)?).ok()
    })?;
    let o = v.as_object()?;
    let logged_in = o.get("loggedIn").and_then(Value::as_bool)?;
    let expires_at = match o.get("loginExpiresAt") {
        Some(Value::String(s)) if !s.is_empty() => Some(s.clone()),
        Some(Value::Number(n)) => Some(n.to_string()),
        _ => None,
    };
    Some(Status { logged_in, email: text_of(o, "email"), plan: text_of(o, "subscriptionType"), expires_at })
}

pub fn claude_status_with(bin: &str, home: Option<&Path>, timeout: Duration) -> Result<Status, StatusError> {
    let env = env_for(Provider::Claude, home);
    let (_code, text) = run_cli(bin, &["auth", "status", "--json"], &env, timeout)?;
    parse_claude_status(&text).ok_or(StatusError::BadOutput)
}

pub fn claude_status(home: Option<&Path>) -> Result<Status, StatusError> {
    claude_status_with(&resolve_program("claude"), home, STATUS_TIMEOUT)
}

pub fn id_token_claims(token: &str) -> Option<(Option<String>, Option<String>)> {
    let payload = token.split('.').nth(1)?.trim_end_matches('=');
    let bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(payload).ok()?;
    let v: Value = serde_json::from_slice(&bytes).ok()?;
    let o = v.as_object()?;
    let email = text_of(o, "email").or_else(|| o.get("https://api.openai.com/profile").and_then(Value::as_object).and_then(|p| text_of(p, "email")));
    let plan = o.get("https://api.openai.com/auth").and_then(Value::as_object).and_then(|a| text_of(a, "chatgpt_plan_type"));
    Some((email, plan))
}

pub fn codex_auth_status(home: &Path) -> Option<Status> {
    let text = std::fs::read_to_string(home.join("auth.json")).ok()?;
    let v: Value = serde_json::from_str(&text).ok()?;
    let token = v.get("tokens")?.get("id_token")?.as_str()?;
    let (email, plan) = id_token_claims(token)?;
    email.as_ref()?;
    Some(Status { logged_in: true, email, plan, expires_at: None })
}

pub fn codex_status_with(bin: &str, home: Option<&Path>, timeout: Duration) -> Result<Status, StatusError> {
    let root: PathBuf = home.map(Path::to_path_buf).unwrap_or_else(|| default_root(Provider::Codex));
    if let Some(s) = codex_auth_status(&root) {
        return Ok(s);
    }
    let env = env_for(Provider::Codex, home);
    let (code, text) = run_cli(bin, &["login", "status"], &env, timeout)?;
    let logged_in = code == Some(0) && !text.to_lowercase().contains(NOT_LOGGED_IN);
    Ok(Status { logged_in, ..Status::default() })
}

pub fn codex_status(home: Option<&Path>) -> Result<Status, StatusError> {
    codex_status_with(&resolve_program("codex"), home, STATUS_TIMEOUT)
}

pub fn status_of(bins: &Bins, provider: Provider, home: Option<&Path>, timeout: Duration) -> Result<Status, StatusError> {
    match provider {
        Provider::Claude => claude_status_with(&bins.claude, home, timeout),
        Provider::Codex => codex_status_with(&bins.codex, home, timeout),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::Engine;

    #[test]
    fn claude_status_logged_in_json() {
        let s = parse_claude_status(r#"{"loggedIn":true,"authMethod":"claude.ai","email":"a@b.c","subscriptionType":"max","loginExpiresAt":1790000000000}"#).unwrap();
        assert!(s.logged_in);
        assert_eq!(s.email.as_deref(), Some("a@b.c"));
        assert_eq!(s.plan.as_deref(), Some("max"));
        assert_eq!(s.expires_at.as_deref(), Some("1790000000000"));
    }

    #[test]
    fn claude_status_logged_out_json_and_noise() {
        let s = parse_claude_status("{\"loggedIn\":false,\"authMethod\":\"none\",\"loginExpiresAt\":null}
").unwrap();
        assert_eq!(s, Status::default());
        let s = parse_claude_status("warn: x
{\"loggedIn\":true,\"email\":\"\"}
trailer").unwrap();
        assert!(s.logged_in);
        assert_eq!(s.email, None);
    }

    #[test]
    fn claude_status_rejects_garbage() {
        assert_eq!(parse_claude_status(""), None);
        assert_eq!(parse_claude_status("not json"), None);
        assert_eq!(parse_claude_status("{\"email\":\"a@b.c\"}"), None);
        assert_eq!(parse_claude_status("[1]"), None);
    }

    #[test]
    fn jwt_payload_without_padding() {
        let payload = r#"{"email":"jwt@x.io","sub":"a"}"#;
        for pad in 0..3 {
            let body = format!("{payload}{}", " ".repeat(pad));
            let b64 = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(body);
            assert!(!b64.contains('='));
            let (email, plan) = id_token_claims(&format!("h.{b64}.s")).unwrap();
            assert_eq!(email.as_deref(), Some("jwt@x.io"));
            assert_eq!(plan, None);
        }
        let padded = format!("h.{}==.s", base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(payload));
        assert!(id_token_claims(&padded).is_some());
        assert!(id_token_claims("onlyone").is_none());
        assert!(id_token_claims("a.%%%.c").is_none());
    }

    #[test]
    fn jwt_profile_claim_is_fallback_email() {
        let b64 = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(r#"{"https://api.openai.com/profile":{"email":"p@x.io"}}"#);
        assert_eq!(id_token_claims(&format!("h.{b64}.s")).unwrap().0.as_deref(), Some("p@x.io"));
    }
}
