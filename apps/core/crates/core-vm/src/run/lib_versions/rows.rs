use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::parse::Dep;
use super::ver::{bump_kind, compare_lib_versions, is_lib_name, is_lib_version, is_prerelease_version, vuln_rank, worst_severity, BumpKind, VulnSeverity};
use crate::collate::locale_compare;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LibStatus {
    Outdated,
    Current,
    Unknown,
    Error,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LibQuery {
    pub eco: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LibVulnQuery {
    pub eco: String,
    pub name: String,
    pub version: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LibLookup {
    pub eco: String,
    pub name: String,
    pub ok: bool,
    #[serde(flatten)]
    pub rest: Map<String, Value>,
}

impl LibLookup {
    fn field(&self, k: &str) -> Option<&str> {
        self.rest.get(k).and_then(Value::as_str)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LibVuln {
    pub id: String,
    #[serde(default)]
    pub aliases: Vec<String>,
    #[serde(default)]
    pub summary: String,
    pub severity: VulnSeverity,
    #[serde(default)]
    pub fixed: Option<String>,
    #[serde(flatten)]
    pub rest: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LibVulnLookup {
    pub eco: String,
    pub name: String,
    pub version: String,
    pub ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vulns: Option<Vec<LibVuln>>,
    #[serde(flatten)]
    pub rest: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibRow {
    #[serde(flatten)]
    pub dep: Dep,
    pub latest: Option<String>,
    pub latest_pre: bool,
    pub bump: BumpKind,
    pub status: LibStatus,
    pub lookup: Option<LibLookup>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DepRef {
    pub eco: String,
    pub name: String,
    pub current: String,
}

pub type VulnMap = BTreeMap<String, LibVulnLookup>;

pub fn lib_key(eco: &str, name: &str) -> String {
    format!("{eco}:{name}")
}

fn truthy(s: Option<&str>) -> Option<&str> {
    s.filter(|v| !v.is_empty())
}

pub fn lib_rows(deps: &[Dep], results: Option<&[LibLookup]>) -> Vec<LibRow> {
    let mut by_key: BTreeMap<String, &LibLookup> = BTreeMap::new();
    for r in results.unwrap_or(&[]) {
        by_key.insert(lib_key(&r.eco, &r.name), r);
    }
    deps.iter()
        .map(|d| {
            let row = |latest: Option<String>, latest_pre: bool, bump: BumpKind, status: LibStatus, lookup: Option<&LibLookup>| LibRow {
                dep: d.clone(),
                latest,
                latest_pre,
                bump,
                status,
                lookup: lookup.cloned(),
            };
            let Some(r) = by_key.get(&lib_key(&d.eco, &d.name)).copied() else {
                return row(None, false, BumpKind::None, LibStatus::Unknown, None);
            };
            if !r.ok {
                return row(None, false, BumpKind::None, LibStatus::Error, Some(r));
            }
            let stable = r.field("stable");
            let pre = truthy(r.field("pre")).filter(|p| is_prerelease_version(&d.current) && truthy(stable).is_none_or(|s| compare_lib_versions(p, s) > 0));
            let latest = pre.or(stable);
            let Some(latest) = truthy(latest) else {
                return row(None, false, BumpKind::None, LibStatus::Unknown, Some(r));
            };
            let bump = bump_kind(&d.current, latest);
            let status = if bump == BumpKind::None { LibStatus::Current } else { LibStatus::Outdated };
            row(Some(latest.to_string()), pre.is_some(), bump, status, Some(r))
        })
        .collect()
}

pub fn queries_of(deps: &[Dep]) -> Vec<LibQuery> {
    let mut seen: Vec<String> = Vec::new();
    let mut out = Vec::new();
    for d in deps {
        let k = lib_key(&d.eco, &d.name);
        if !seen.contains(&k) {
            seen.push(k);
            out.push(LibQuery { eco: d.eco.clone(), name: d.name.clone() });
        }
    }
    out
}

pub fn lib_page(eco: &str, name: &str, registry: Option<&str>) -> Option<String> {
    if !is_lib_name(eco, name) {
        return None;
    }
    if eco == "pub" {
        return Some(format!("https://pub.dev/packages/{name}/changelog"));
    }
    if eco == "npm" {
        return Some(format!("https://www.npmjs.com/package/{name}?activeTab=versions"));
    }
    let mut it = name.split(':');
    let (group, artifact) = (it.next().unwrap_or(""), it.next().unwrap_or(""));
    if registry == Some("google") {
        return Some(format!("https://maven.google.com/web/index.html#{group}:{artifact}"));
    }
    Some(format!("https://central.sonatype.com/artifact/{group}/{artifact}/versions"))
}

pub fn vuln_queries_of(deps: &[Dep]) -> Vec<LibVulnQuery> {
    let mut seen: Vec<String> = Vec::new();
    let mut out = Vec::new();
    for d in deps.iter().filter(|d| is_lib_version(&d.current)) {
        let k = format!("{}@{}", lib_key(&d.eco, &d.name), d.current);
        if !seen.contains(&k) {
            seen.push(k);
            out.push(LibVulnQuery { eco: d.eco.clone(), name: d.name.clone(), version: d.current.clone() });
        }
    }
    out
}

pub fn vuln_map(results: Option<&[LibVulnLookup]>) -> VulnMap {
    results.unwrap_or(&[]).iter().map(|r| (format!("{}@{}", lib_key(&r.eco, &r.name), r.version), r.clone())).collect()
}

pub fn row_vulns<'a>(r: &DepRef, map: &'a VulnMap) -> Option<&'a LibVulnLookup> {
    map.get(&format!("{}@{}", lib_key(&r.eco, &r.name), r.current))
}

pub fn sort_vulns(list: &[LibVuln]) -> Vec<LibVuln> {
    let mut out = list.to_vec();
    out.sort_by(|a, b| vuln_rank(b.severity).cmp(&vuln_rank(a.severity)).then_with(|| locale_compare(&a.id, &b.id)));
    out
}

pub fn fixed_all(list: &[LibVuln]) -> Option<String> {
    let mut out: Option<String> = None;
    for v in list {
        let fixed = truthy(v.fixed.as_deref())?;
        if out.as_deref().is_none_or(|o| compare_lib_versions(fixed, o) > 0) {
            out = Some(fixed.to_string());
        }
    }
    out
}

pub fn osv_page(id: &str) -> Option<String> {
    re!(r"^[A-Za-z0-9][A-Za-z0-9._:-]{0,79}$", "").is_match(id).then(|| format!("https://osv.dev/vulnerability/{}", id.replace(':', "%3A")))
}

pub fn upgrade_prompt(file: &str, rows: &[LibRow], vulns: &VulnMap) -> Option<String> {
    let picked: Vec<&LibRow> = rows.iter().filter(|r| r.status == LibStatus::Outdated && truthy(r.latest.as_deref()).is_some()).collect();
    if picked.is_empty() {
        return None;
    }
    let found = |r: &LibRow| -> Vec<LibVuln> {
        let key = DepRef { eco: r.dep.eco.clone(), name: r.dep.name.clone(), current: r.dep.current.clone() };
        match row_vulns(&key, vulns) {
            Some(l) if l.ok => l.vulns.clone().unwrap_or_default(),
            _ => Vec::new(),
        }
    };
    let mut ordered: Vec<(usize, &LibRow, Vec<LibVuln>)> = picked.iter().enumerate().map(|(i, r)| (i, *r, found(r))).collect();
    let worst_rank = |v: &[LibVuln]| vuln_rank(worst_severity(v.iter().map(|x| x.severity)).unwrap_or(VulnSeverity::Unknown));
    ordered.sort_by(|a, b| worst_rank(&b.2).cmp(&worst_rank(&a.2)).then(b.2.len().cmp(&a.2.len())).then(a.0.cmp(&b.0)));
    let lines: Vec<String> = ordered
        .iter()
        .map(|(_, r, v)| {
            let who = match truthy(r.dep.plugin.as_deref()) {
                Some(p) => format!("plugin {p}"),
                None => r.dep.name.clone(),
            };
            let bump = serde_json::to_value(r.bump).ok().and_then(|b| b.as_str().map(String::from)).unwrap_or_default();
            let rref = truthy(r.dep.r#ref.as_deref()).map_or(String::new(), |x| format!(" [version.ref \"{x}\"]"));
            let base = format!("- {who}: {} → {} ({bump}){rref}", r.dep.spec, r.latest.as_deref().unwrap_or(""));
            if v.is_empty() {
                return base;
            }
            let fix = fixed_all(v).map_or(String::new(), |f| format!(", fixed in {f}"));
            let worst = worst_severity(v.iter().map(|x| x.severity)).map_or("", VulnSeverity::as_str);
            let ids: Vec<String> = sort_vulns(v).into_iter().take(5).map(|x| x.id).collect();
            let noun = if v.len() == 1 { "vulnerability" } else { "vulnerabilities" };
            format!("{base} - SECURITY: {} known {noun} (worst {worst}: {}){fix}", v.len(), ids.join(", "))
        })
        .collect();
    let lead = if ordered.iter().any(|o| !o.2.is_empty()) { " Libraries with known vulnerabilities come first: upgrade them at least to the fixed version." } else { "" };
    Some(format!(
        "Upgrade these libraries in {file}, keeping the file's style (version catalogs: change the [versions] entry).{lead} Check each changelog for breaking changes (major bumps first), then build the project and fix any errors:\n{}",
        lines.join("\n")
    ))
}
