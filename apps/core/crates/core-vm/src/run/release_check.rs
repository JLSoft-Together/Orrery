use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

pub const RELEASE_SECTIONS: [&str; 7] = ["version", "build", "sdk", "manifest", "ads", "extras", "signing"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ReleaseStatus {
    Ok,
    Warn,
    Fail,
    Unknown,
}

pub fn status_rank(s: ReleaseStatus) -> u8 {
    match s {
        ReleaseStatus::Fail => 0,
        ReleaseStatus::Warn => 1,
        ReleaseStatus::Unknown => 2,
        ReleaseStatus::Ok => 3,
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReleaseFinding {
    pub rule: String,
    pub section: String,
    pub status: ReleaseStatus,
    pub detail: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub params: Option<Map<String, Value>>,
    #[serde(default)]
    pub file: Option<String>,
    #[serde(default)]
    pub line: Option<u64>,
    #[serde(flatten)]
    pub rest: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReleaseApp {
    pub kind: String,
    pub dir: String,
    pub name: String,
    pub findings: Vec<ReleaseFinding>,
    #[serde(flatten)]
    pub rest: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReleaseGroup {
    pub section: String,
    pub findings: Vec<ReleaseFinding>,
    pub worst: ReleaseStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct StatusCounts {
    pub fail: usize,
    pub warn: usize,
    pub unknown: usize,
    pub ok: usize,
}

pub fn group_findings(findings: &[ReleaseFinding]) -> Vec<ReleaseGroup> {
    RELEASE_SECTIONS
        .iter()
        .filter_map(|section| {
            let mut list: Vec<ReleaseFinding> = findings.iter().filter(|f| f.section == *section).cloned().collect();
            if list.is_empty() {
                return None;
            }
            list.sort_by_key(|f| status_rank(f.status));
            let worst = list.iter().fold(ReleaseStatus::Ok, |w, f| if status_rank(f.status) < status_rank(w) { f.status } else { w });
            Some(ReleaseGroup { section: (*section).to_string(), findings: list, worst })
        })
        .collect()
}

pub fn count_status(findings: &[ReleaseFinding]) -> StatusCounts {
    let mut out = StatusCounts::default();
    for f in findings {
        match f.status {
            ReleaseStatus::Fail => out.fail += 1,
            ReleaseStatus::Warn => out.warn += 1,
            ReleaseStatus::Unknown => out.unknown += 1,
            ReleaseStatus::Ok => out.ok += 1,
        }
    }
    out
}

pub fn with_cert(app: &ReleaseApp, cert: Option<&ReleaseFinding>) -> Vec<ReleaseFinding> {
    match cert {
        Some(c) => app.findings.iter().map(|f| if f.rule == "cert" { c.clone() } else { f.clone() }).collect(),
        None => app.findings.clone(),
    }
}

fn rel_path(file: &str, root: &str) -> String {
    let a = file.replace('\\', "/");
    let r = root.replace('\\', "/");
    let b = r.strip_suffix('/').unwrap_or(&r);
    if a.to_lowercase().starts_with(&format!("{}/", b.to_lowercase())) {
        let skip = b.encode_utf16().count() + 1;
        let mut units = 0;
        let mut out = String::new();
        for c in a.chars() {
            if units >= skip {
                out.push(c);
            }
            units += c.len_utf16();
        }
        out
    } else {
        a
    }
}

pub fn finding_key(f: &ReleaseFinding) -> String {
    let params = f.params.as_ref().map_or(String::new(), |p| serde_json::to_string(p).unwrap_or_default());
    format!("{}:{}:{}:{}:{}", f.rule, f.detail, f.file.as_deref().unwrap_or(""), f.line.unwrap_or(0), params)
}

pub fn fix_prompt(app: &ReleaseApp, findings: &[ReleaseFinding], root: &str, describe: &dyn Fn(&ReleaseFinding) -> String) -> Option<String> {
    let mut bad: Vec<&ReleaseFinding> = findings.iter().filter(|f| matches!(f.status, ReleaseStatus::Fail | ReleaseStatus::Warn)).collect();
    if bad.is_empty() {
        return None;
    }
    bad.sort_by_key(|f| status_rank(f.status));
    let lines: Vec<String> = bad
        .iter()
        .map(|f| {
            let at = match f.file.as_deref().filter(|s| !s.is_empty()) {
                Some(file) => format!(" ({}{})", rel_path(file, root), f.line.filter(|l| *l != 0).map_or(String::new(), |l| format!(":{l}"))),
                None => String::new(),
            };
            format!("- [{}] {}{}", if f.status == ReleaseStatus::Fail { "FAIL" } else { "WARN" }, describe(f), at)
        })
        .collect();
    let kind = if app.kind == "flutter" { "Flutter" } else { "Android" };
    Some(format!(
        "Pre-release check of {} ({kind}) found these problems. Fix the FAIL items before publishing to Google Play; for WARN items fix them or tell me why they are fine. Keep debug-only code debug-only, do not touch signing keys or keystore passwords, and do not build a release:\n{}",
        app.name,
        lines.join("\n")
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(rule: &str, section: &str, status: ReleaseStatus, line: Option<u64>) -> ReleaseFinding {
        ReleaseFinding {
            rule: rule.into(),
            section: section.into(),
            status,
            detail: "x".into(),
            params: None,
            file: line.map(|_| "C:/p/app/build.gradle".into()),
            line,
            rest: Map::new(),
        }
    }

    #[test]
    fn finding_key_includes_params() {
        let mut a = f("minify", "build", ReleaseStatus::Warn, Some(3));
        let mut p = Map::new();
        p.insert("n".into(), Value::from(2));
        a.params = Some(p);
        assert_eq!(finding_key(&a), r#"minify:x:C:/p/app/build.gradle:3:{"n":2}"#);
        assert_eq!(finding_key(&f("cert", "signing", ReleaseStatus::Unknown, None)), "cert:x::0:");
    }

    #[test]
    fn with_cert_swaps_cert_row() {
        let list = vec![f("minify", "build", ReleaseStatus::Warn, Some(2)), f("cert", "signing", ReleaseStatus::Unknown, None)];
        let app = ReleaseApp { kind: "android".into(), dir: "d".into(), name: ":app".into(), findings: list.clone(), rest: Map::new() };
        let mut cert = f("cert", "signing", ReleaseStatus::Ok, None);
        cert.detail = "match".into();
        let out = with_cert(&app, Some(&cert));
        assert_eq!(out[1], cert);
        assert_eq!(out[0], list[0]);
        assert_eq!(with_cert(&app, None), list);
    }

    #[test]
    fn rel_path_is_case_insensitive() {
        assert_eq!(rel_path("C:\\P\\app\\b.gradle", "c:/p/"), "app/b.gradle");
        assert_eq!(rel_path("/x/y", "/z"), "/x/y");
    }
}
