use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{ButtonKind, SheetAct, SheetModel, SheetRow, Step};
use crate::vm::channels::{bool_of, list_of, str_of};
use crate::vm::status::Status;
use core_vm::run::lib_versions::{
    BumpKind, Dep, LibLookup, LibRow, LibStatus, LibVulnLookup, VulnMap, depfile_kind, lib_page, lib_rows, parse_dep_file, queries_of, upgrade_prompt, vuln_map, vuln_queries_of, worst_severity,
};
use gpui::{App, SharedString};
use serde_json::{Value, json};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Read,
    Check,
    Vulns,
}

pub fn default_path(root: &str, kind: &str) -> String {
    let base = root.trim_end_matches(['/', '\\']);
    match kind {
        "android" => format!("{base}/gradle/libs.versions.toml"),
        "npm" => format!("{base}/package.json"),
        _ => format!("{base}/pubspec.yaml"),
    }
}

pub fn parse_deps(path: &str, v: &Value) -> Result<Vec<Dep>, String> {
    let kind = depfile_kind(path.rsplit(['/', '\\']).next().unwrap_or("")).ok_or("unsupported")?;
    match str_of(v, "kind") {
        Some("text") => Ok(parse_dep_file(kind, str_of(v, "text").unwrap_or(""))),
        Some(other) => Err(other.to_owned()),
        None => Err("unavailable".into()),
    }
}

fn typed<T: serde::de::DeserializeOwned>(v: &Value) -> Vec<T> {
    list_of(v, "results").iter().filter_map(|r| serde_json::from_value(r.clone()).ok()).collect()
}

pub fn row_status(r: &LibRow) -> Status {
    match r.status {
        LibStatus::Outdated => Status::Waiting,
        LibStatus::Current => Status::Done,
        LibStatus::Error => Status::Error,
        LibStatus::Unknown => Status::Idle,
    }
}

fn bump_key(b: BumpKind) -> &'static str {
    match b {
        BumpKind::Major => "run.libs.major",
        BumpKind::Minor => "run.libs.minor",
        BumpKind::Patch => "run.libs.patch",
        BumpKind::None => "run.libs.current",
    }
}

pub struct LibsSheet {
    pub root: String,
    pub path: String,
    pub init: String,
    pub deps: Vec<Dep>,
    pub lookups: Vec<LibLookup>,
    pub vulns: VulnMap,
    pub error: Option<String>,
    stage: Stage,
    started: bool,
}

impl LibsSheet {
    pub fn new(root: String, kind: &str) -> LibsSheet {
        let init = default_path(&root, kind);
        LibsSheet { root, path: String::new(), init, deps: Vec::new(), lookups: Vec::new(), vulns: VulnMap::new(), error: None, stage: Stage::Read, started: false }
    }

    pub fn lib_rows(&self) -> Vec<LibRow> {
        lib_rows(&self.deps, (!self.lookups.is_empty()).then_some(self.lookups.as_slice()))
    }

    fn row_vuln(&self, r: &LibRow) -> Option<&LibVulnLookup> {
        self.vulns.get(&format!("{}:{}@{}", r.dep.eco, r.dep.name, r.dep.current)).filter(|l| l.ok)
    }
}

impl SheetModel for LibsSheet {
    fn id(&self) -> &'static str {
        "libscheck"
    }
    fn icon(&self) -> Icon {
        Icon::Download
    }
    fn title(&self, cx: &App) -> SharedString {
        t(cx, "run.libs.title")
    }
    fn wide(&self) -> bool {
        true
    }
    fn field(&self, cx: &App) -> Option<SharedString> {
        Some(t(cx, "run.libs.field"))
    }
    fn field_init(&self) -> String {
        self.init.clone()
    }
    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        if !self.started {
            return None;
        }
        Some(match self.stage {
            Stage::Read => ("ccm:read-file", vec![json!(self.path)]),
            Stage::Check => ("ccm:libs-check", vec![json!({ "queries": queries_of(&self.deps) })]),
            Stage::Vulns => ("ccm:libs-vulns", vec![json!({ "queries": vuln_queries_of(&self.deps) })]),
        })
    }
    fn parse(&mut self, v: &Value) -> bool {
        if !self.started {
            return false;
        }
        let failed = |s: &mut LibsSheet, e: String| {
            s.error = Some(e);
            s.stage = Stage::Read;
            false
        };
        match self.stage {
            Stage::Read => match parse_deps(&self.path, v) {
                Ok(d) => {
                    self.deps = d;
                    self.error = None;
                    self.lookups.clear();
                    self.vulns.clear();
                    let more = !self.deps.is_empty();
                    self.stage = if more { Stage::Check } else { Stage::Read };
                    more
                }
                Err(e) => {
                    self.deps.clear();
                    failed(self, e)
                }
            },
            Stage::Check => {
                if !bool_of(v, "ok") {
                    return failed(self, str_of(v, "error").unwrap_or("failed").to_owned());
                }
                self.lookups = typed(v);
                self.stage = Stage::Vulns;
                true
            }
            Stage::Vulns => {
                self.vulns = if bool_of(v, "ok") { vuln_map(Some(&typed::<LibVulnLookup>(v))) } else { VulnMap::new() };
                self.stage = Stage::Read;
                false
            }
        }
    }
    fn hint(&self, cx: &App) -> Option<SharedString> {
        Some(match &self.error {
            Some(e) => t_args(cx, "run.libs.failed", &[("error", e.clone())]),
            None => t(cx, "run.libs.hint"),
        })
    }
    fn stats(&self, cx: &App) -> Vec<(SharedString, SharedString)> {
        let rows = self.lib_rows();
        let n = |f: &dyn Fn(&LibRow) -> bool| SharedString::from(rows.iter().filter(|r| f(r)).count().to_string());
        vec![
            (t(cx, "run.libs.total"), SharedString::from(rows.len().to_string())),
            (t(cx, "run.libs.outdated"), n(&|r| r.status == LibStatus::Outdated)),
            (t(cx, "run.libs.vulnerable"), SharedString::from(rows.iter().filter(|r| self.row_vuln(r).is_some_and(|l| l.vulns.as_ref().is_some_and(|v| !v.is_empty()))).count().to_string())),
        ]
    }
    fn rows(&self, cx: &App) -> Vec<SheetRow> {
        self.lib_rows()
            .into_iter()
            .enumerate()
            .map(|(i, r)| {
                let found = self.row_vuln(&r).and_then(|l| l.vulns.as_ref()).filter(|v| !v.is_empty());
                let st = if found.is_some() { Status::Error } else { row_status(&r) };
                let label = match (&found, r.status) {
                    (Some(v), _) => t_args(cx, "run.libs.vulns", &[("n", v.len().to_string()), ("worst", worst_severity(v.iter().map(|x| x.severity)).map_or("", |s| s.as_str()).to_owned())]),
                    (None, LibStatus::Outdated) => t(cx, bump_key(r.bump)),
                    (None, LibStatus::Current) => t(cx, "run.libs.current"),
                    (None, LibStatus::Error) => t(cx, "run.libs.lookupFailed"),
                    (None, LibStatus::Unknown) => t(cx, "run.libs.unknown"),
                };
                let detail = match &r.latest {
                    Some(l) if r.status == LibStatus::Outdated => format!("{} - {l}", r.dep.current),
                    _ => r.dep.current.clone(),
                };
                let registry = r.lookup.as_ref().and_then(|l| l.rest.get("registry")).and_then(Value::as_str);
                SheetRow {
                    id: format!("lib:{i}"),
                    title: r.dep.name.clone(),
                    detail: Some(detail),
                    meta: Some(r.dep.section.clone()),
                    status: Some((st, label)),
                    actions: vec![SheetAct::new("page", t(cx, "run.libs.page"), ButtonKind::Ghost).icon(Icon::Link).enabled(lib_page(&r.dep.eco, &r.dep.name, registry).is_some())],
                    ..Default::default()
                }
            })
            .collect()
    }
    fn foot(&self, _: &[String], field: &str, cx: &App) -> Vec<SheetAct> {
        let can_agent = upgrade_prompt(&self.path, &self.lib_rows(), &self.vulns).is_some();
        vec![
            SheetAct::new("agent", t(cx, "run.libs.agent"), ButtonKind::Secondary).icon(Icon::Send).enabled(can_agent),
            SheetAct::new("check", t(cx, "run.libs.check"), ButtonKind::Primary).icon(Icon::Refresh).enabled(!field.trim().is_empty()),
        ]
    }
    fn act(&mut self, act: &str, row: Option<&str>, _: &[String], field: &str, cx: &App) -> Step {
        match act {
            "check" => {
                if depfile_kind(field.trim().rsplit(['/', '\\']).next().unwrap_or("")).is_none() {
                    return Step::Note(t(cx, "run.libs.unsupported"));
                }
                self.path = field.trim().to_owned();
                self.started = true;
                self.stage = Stage::Read;
                Step::Reload
            }
            "agent" => upgrade_prompt(&self.path, &self.lib_rows(), &self.vulns).map_or(Step::Nothing, Step::Fill),
            "page" => {
                let rows = self.lib_rows();
                let r = row.and_then(|r| r.strip_prefix("lib:")).and_then(|i| i.parse::<usize>().ok()).and_then(|i| rows.get(i));
                r.and_then(|r| lib_page(&r.dep.eco, &r.dep.name, r.lookup.as_ref().and_then(|l| l.rest.get("registry")).and_then(Value::as_str))).map_or(Step::Nothing, Step::Open)
            }
            _ => Step::Nothing,
        }
    }
    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        (t(cx, "run.libs.emptyTitle"), t(cx, "run.libs.emptyBody"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_paths_follow_the_project_kind() {
        assert_eq!(default_path("/p/", "flutter"), "/p/pubspec.yaml");
        assert_eq!(default_path("/p", "android"), "/p/gradle/libs.versions.toml");
        assert_eq!(default_path("/p", "npm"), "/p/package.json");
    }

    #[test]
    fn parses_text_replies_and_rejects_other_kinds() {
        let ok = parse_deps("/p/pubspec.yaml", &json!({ "kind": "text", "text": "dependencies:\n  http: ^1.0.0\n" })).unwrap();
        assert_eq!((ok.len(), ok[0].name.as_str()), (1, "http"));
        assert_eq!(parse_deps("/p/pubspec.yaml", &json!({ "kind": "denied" })).unwrap_err(), "denied");
        assert_eq!(parse_deps("/p/readme.md", &json!({ "kind": "text", "text": "" })).unwrap_err(), "unsupported");
    }

    #[test]
    fn stages_walk_read_then_check_then_vulns_then_back() {
        let mut s = LibsSheet::new("/p".into(), "flutter");
        assert!(s.load().is_none());
        s.path = "/p/pubspec.yaml".into();
        s.started = true;
        assert_eq!(s.load().unwrap().0, "ccm:read-file");
        assert!(s.parse(&json!({ "kind": "text", "text": "dependencies:\n  http: ^1.0.0\n" })));
        assert_eq!(s.load().unwrap().0, "ccm:libs-check");
        assert_eq!(s.load().unwrap().1[0]["queries"][0]["name"], "http");
        assert!(s.parse(&json!({ "ok": true, "results": [{ "eco": "pub", "name": "http", "ok": true, "stable": "2.0.0", "registry": "pub" }, null] })));
        assert_eq!(s.load().unwrap().0, "ccm:libs-vulns");
        assert!(!s.parse(&json!({ "ok": true, "results": [{ "eco": "pub", "name": "http", "version": "1.0.0", "ok": true, "vulns": [{ "id": "GHSA-1", "severity": "high", "summary": "s" }] }] })));
        assert_eq!(s.load().unwrap().0, "ccm:read-file");
        let r = s.lib_rows();
        assert_eq!((r[0].status, r[0].latest.as_deref()), (LibStatus::Outdated, Some("2.0.0")));
        assert!(s.row_vuln(&r[0]).is_some_and(|l| l.vulns.as_ref().is_some_and(|v| v.len() == 1)));
        assert!(upgrade_prompt(&s.path, &r, &s.vulns).is_some_and(|p| p.contains("SECURITY")));
    }

    #[test]
    fn failures_keep_the_message_and_reset_the_stage() {
        let mut s = LibsSheet::new("/p".into(), "flutter");
        s.path = "/p/pubspec.yaml".into();
        s.started = true;
        assert!(!s.parse(&json!({ "kind": "missing" })));
        assert_eq!(s.error.as_deref(), Some("missing"));
        s.stage = Stage::Check;
        s.deps = vec![];
        assert!(!s.parse(&json!({ "ok": false, "error": "offline" })));
        assert_eq!((s.error.as_deref(), s.load().unwrap().0), (Some("offline"), "ccm:read-file"));
    }
}
