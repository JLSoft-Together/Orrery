use serde::{Deserialize, Serialize};

pub const CLI_IDS: [&str; 2] = ["claude", "codex"];

pub fn verified_cli(id: &str) -> Option<&'static str> {
    match id {
        "claude" => Some("2.1.289"),
        "codex" => Some("0.162.0"),
        _ => None,
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct CliVersions {
    pub claude: Option<String>,
    pub codex: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CliRow {
    pub id: String,
    pub installed: String,
    pub verified: String,
    pub outdated: bool,
    pub newer: bool,
}

fn parse_int(s: &str) -> Option<i64> {
    let t = crate::js::js_trim(s);
    let (neg, rest) = match t.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, t.strip_prefix('+').unwrap_or(t)),
    };
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
    let n: i64 = digits.parse().ok()?;
    Some(if neg { -n } else { n })
}

fn parts(v: &str) -> Vec<i64> {
    let t = crate::js::js_trim(v);
    let t = t.strip_prefix(['v', 'V']).unwrap_or(t);
    let core = t.split(['-', '+']).next().unwrap_or("");
    core.split('.').map(|p| parse_int(p).unwrap_or(0)).collect()
}

pub fn compare_versions(a: &str, b: &str) -> i32 {
    let (x, y) = (parts(a), parts(b));
    for i in 0..x.len().max(y.len()) {
        let d = x.get(i).copied().unwrap_or(0) - y.get(i).copied().unwrap_or(0);
        if d != 0 {
            return if d < 0 { -1 } else { 1 };
        }
    }
    0
}

pub fn is_older_version(installed: &str, verified: &str) -> bool {
    installed.chars().any(|c| c.is_ascii_digit()) && verified.chars().any(|c| c.is_ascii_digit()) && compare_versions(installed, verified) < 0
}

pub fn cli_rows(versions: Option<&CliVersions>) -> Vec<CliRow> {
    let Some(v) = versions else { return Vec::new() };
    let mut rows = Vec::new();
    for id in CLI_IDS {
        let installed = if id == "claude" { v.claude.as_deref() } else { v.codex.as_deref() };
        let Some(installed) = installed.filter(|i| i.chars().any(|c| c.is_ascii_digit())) else { continue };
        let Some(verified) = verified_cli(id) else { continue };
        let cmp = compare_versions(installed, verified);
        rows.push(CliRow { id: id.to_string(), installed: installed.to_string(), verified: verified.to_string(), outdated: cmp < 0, newer: cmp > 0 });
    }
    rows
}

pub fn any_outdated(rows: &[CliRow]) -> bool {
    rows.iter().any(|r| r.outdated)
}

pub fn update_command(id: &str) -> String {
    format!("{id} update")
}

pub fn doctor_command(id: &str) -> String {
    format!("{id} doctor")
}
