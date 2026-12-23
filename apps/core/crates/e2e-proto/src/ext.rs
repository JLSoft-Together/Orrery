use crate::error::ErrorBody;
use serde::Deserialize;
use serde_json::Value;

pub const LINK_SCHEMES: [&str; 2] = ["agent-monitor://", "orrery://"];
pub const MCP_TOOL_MAX: usize = 64;
pub const SECOND_INSTANCE_ARGS_MAX: usize = 32;
pub const SECOND_INSTANCE_ARG_LEN: usize = 1024;
pub const WORKSPACE_PANES_MAX: u32 = 16;
pub const PHONE_ROLES: [&str; 3] = ["view", "chat", "full"];

#[derive(Debug, Clone, PartialEq)]
pub enum AppExt {
    OpenLink { url: String },
    SecondInstance { args: Vec<String> },
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TelegramSeed {
    pub api: String,
    pub token: String,
    pub paired_chat_id: Value,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct PhoneSeed {
    #[serde(default)]
    pub role: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceSeed {
    #[serde(default)]
    pub waiting: bool,
    #[serde(default)]
    pub panes: Option<u32>,
    #[serde(default)]
    pub menu: Option<String>,
    #[serde(default)]
    pub add_pane: bool,
}

fn bad<T>(message: impl Into<String>) -> Result<T, ErrorBody> {
    Err(ErrorBody::bad_args(message))
}

pub fn is_loopback_host(host: &str) -> bool {
    matches!(host, "127.0.0.1" | "localhost" | "[::1]")
}

pub fn loopback_url(url: &str, schemes: &[&str]) -> bool {
    let lower = url.to_ascii_lowercase();
    let Some(rest) = schemes.iter().find_map(|s| lower.strip_prefix(s)) else { return false };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.contains('@') {
        return false;
    }
    let host = match authority.strip_prefix('[') {
        Some(_) => authority.split_once("]").map(|(h, _)| format!("{h}]")).unwrap_or_default(),
        None => authority.split(':').next().unwrap_or("").to_owned(),
    };
    is_loopback_host(&host)
}

fn plain_word(name: &str, value: &str, max: usize) -> Result<(), ErrorBody> {
    if value.is_empty() || value.len() > max || !value.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.')) {
        return bad(format!("{name} must be [A-Za-z0-9._-]{{1,{max}}}"));
    }
    Ok(())
}

fn bot_token(value: &str) -> Result<(), ErrorBody> {
    if value.is_empty() || value.len() > 128 || !value.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b':')) {
        return bad("token must be [A-Za-z0-9._:-]{1,128}");
    }
    Ok(())
}

pub fn check_mcp(tool: &str, args: &Value) -> Result<(), ErrorBody> {
    plain_word("tool", tool, MCP_TOOL_MAX)?;
    if !args.is_object() && !args.is_null() {
        return bad("args must be an object");
    }
    Ok(())
}

pub fn app_ext(raw: &Value) -> Option<Result<AppExt, ErrorBody>> {
    let args = raw.get("args")?;
    let op = args.get("op")?.as_str()?;
    match op {
        "open-link" => Some(open_link(args)),
        "second-instance" => Some(second_instance(args)),
        _ => None,
    }
}

fn open_link(args: &Value) -> Result<AppExt, ErrorBody> {
    let Some(url) = args.get("url").and_then(Value::as_str) else { return bad("open-link needs url") };
    let lower = url.to_ascii_lowercase();
    if !LINK_SCHEMES.iter().any(|s| lower.starts_with(s)) {
        return bad(format!("url scheme must be one of {}", LINK_SCHEMES.join(" ")));
    }
    if url.len() > 2048 || url.chars().any(char::is_control) {
        return bad("url too long or has control characters");
    }
    Ok(AppExt::OpenLink { url: url.to_owned() })
}

fn second_instance(args: &Value) -> Result<AppExt, ErrorBody> {
    let list = match args.get("args") {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Array(a)) => a.clone(),
        Some(_) => return bad("args must be an array of strings"),
    };
    if list.len() > SECOND_INSTANCE_ARGS_MAX {
        return bad(format!("args max {SECOND_INSTANCE_ARGS_MAX} items"));
    }
    let mut out = Vec::with_capacity(list.len());
    for v in list {
        let Some(s) = v.as_str() else { return bad("args must be an array of strings") };
        if s.len() > SECOND_INSTANCE_ARG_LEN || s.contains('\0') {
            return bad("arg too long or has NUL");
        }
        out.push(s.to_owned());
    }
    Ok(AppExt::SecondInstance { args: out })
}

fn parse_seed<T: for<'de> Deserialize<'de>>(name: &str, args: &Value) -> Result<T, ErrorBody> {
    let v = if args.is_null() { Value::Object(Default::default()) } else { args.clone() };
    serde_json::from_value(v).map_err(|e| ErrorBody::bad_args(format!("seed {name}: {e}")))
}

pub fn seed_telegram(args: &Value) -> Result<TelegramSeed, ErrorBody> {
    let s: TelegramSeed = parse_seed("telegram", args)?;
    if !loopback_url(&s.api, &["http://"]) {
        return bad("seed telegram api must be http://127.0.0.1|localhost|[::1][:port]");
    }
    bot_token(&s.token)?;
    match &s.paired_chat_id {
        Value::Number(_) => {}
        Value::String(t) if !t.is_empty() && t.len() <= 64 => {}
        _ => return bad("pairedChatId must be a number or a non-empty string"),
    }
    Ok(s)
}

pub fn seed_phone(args: &Value) -> Result<PhoneSeed, ErrorBody> {
    let s: PhoneSeed = parse_seed("phone", args)?;
    if let Some(r) = &s.role {
        if !PHONE_ROLES.contains(&r.as_str()) {
            return bad(format!("role must be one of {}", PHONE_ROLES.join("|")));
        }
    }
    Ok(s)
}

pub fn seed_workspace(args: &Value) -> Result<WorkspaceSeed, ErrorBody> {
    let s: WorkspaceSeed = parse_seed("workspace", args)?;
    if matches!(s.panes, Some(0)) || s.panes.is_some_and(|n| n > WORKSPACE_PANES_MAX) {
        return bad(format!("panes must be 1..{WORKSPACE_PANES_MAX}"));
    }
    if let Some(m) = &s.menu {
        plain_word("menu", m, 32)?;
    }
    Ok(s)
}

pub fn check_phone_link(result: &Value) -> Result<(), ErrorBody> {
    let Some(url) = result.get("relayUrl").and_then(Value::as_str) else { return bad("phone seed result lacks relayUrl") };
    if !loopback_url(url, &["ws://", "http://"]) {
        return Err(ErrorBody::forbidden("phone relayUrl must be loopback"));
    }
    if result.get("token").and_then(Value::as_str).is_none_or(str::is_empty) {
        return bad("phone seed result lacks token");
    }
    Ok(())
}
