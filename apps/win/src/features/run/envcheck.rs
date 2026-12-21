use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{ButtonKind, SheetAct, SheetModel, SheetRow, Step};
use crate::vm::channels::{Reply, bool_of, list_of, num_of, str_of};
use crate::vm::status::Status;
use gpui::{App, SharedString};
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub const MASK: &str = "********";
const SEP: char = '\u{1f}';

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EnvRow {
    pub key: String,
    pub status: String,
    pub line: Option<u32>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EnvFile {
    pub name: String,
    pub error: Option<String>,
    pub rows: Vec<EnvRow>,
}

pub fn parse_files(v: &Value) -> Vec<EnvFile> {
    list_of(v, "files")
        .iter()
        .map(|f| EnvFile {
            name: str_of(f, "name").unwrap_or("").to_owned(),
            error: str_of(f, "error").map(str::to_owned),
            rows: list_of(f, "rows")
                .iter()
                .map(|r| EnvRow { key: str_of(r, "key").unwrap_or("").to_owned(), status: str_of(r, "status").unwrap_or("ok").to_owned(), line: num_of(r, "line").map(|n| n as u32) })
                .collect(),
        })
        .collect()
}

pub fn row_id(file: &str, key: &str) -> String {
    format!("{file}{SEP}{key}")
}

pub fn split_id(id: &str) -> Option<(&str, &str)> {
    id.split_once(SEP)
}

pub fn status_of(s: &str) -> Status {
    match s {
        "ok" => Status::Done,
        "empty" => Status::Waiting,
        "missing" => Status::Error,
        _ => Status::Idle,
    }
}

fn status_key(s: &str) -> &'static str {
    match s {
        "ok" => "run.envf.ok",
        "empty" => "run.envf.empty",
        "missing" => "run.envf.missing",
        _ => "run.envf.extra",
    }
}

pub fn missing_keys(files: &[EnvFile]) -> Vec<(String, String)> {
    files.iter().flat_map(|f| f.rows.iter().filter(|r| r.status == "missing").map(|r| (f.name.clone(), r.key.clone()))).collect()
}

impl Drop for EnvSheet {
    fn drop(&mut self) {
        self.revealed.clear();
    }
}

pub struct EnvSheet {
    pub root: String,
    pub files: Vec<EnvFile>,
    pub template: Option<String>,
    pub error: Option<String>,
    revealed: BTreeMap<String, String>,
    pending: Option<String>,
}

impl EnvSheet {
    pub fn new(root: String) -> EnvSheet {
        EnvSheet { root, files: Vec::new(), template: None, error: None, revealed: BTreeMap::new(), pending: None }
    }

    pub fn revealed(&self, id: &str) -> Option<&str> {
        self.revealed.get(id).map(String::as_str)
    }
}

impl SheetModel for EnvSheet {
    fn id(&self) -> &'static str {
        "envcheck"
    }
    fn icon(&self) -> Icon {
        Icon::Key
    }
    fn title(&self, cx: &App) -> SharedString {
        t(cx, "run.envf.title")
    }
    fn wide(&self) -> bool {
        true
    }
    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        Some(("ccm:env-check", vec![json!(self.root)]))
    }
    fn parse(&mut self, v: &Value) -> bool {
        self.revealed.clear();
        if !bool_of(v, "ok") {
            self.error = Some(str_of(v, "error").unwrap_or("failed").to_owned());
            self.files.clear();
            return false;
        }
        self.error = None;
        self.template = str_of(&v["template"], "name").map(str::to_owned);
        self.files = parse_files(v);
        false
    }
    fn hint(&self, cx: &App) -> Option<SharedString> {
        Some(match &self.error {
            Some(e) => t_args(cx, "run.envf.failed", &[("error", e.clone())]),
            None => t(cx, "run.envf.hint"),
        })
    }
    fn stats(&self, cx: &App) -> Vec<(SharedString, SharedString)> {
        let count = |s: &str| self.files.iter().flat_map(|f| &f.rows).filter(|r| r.status == s).count().to_string();
        vec![
            (t(cx, "run.envf.files"), SharedString::from(self.files.len().to_string())),
            (t(cx, "run.envf.template"), SharedString::from(self.template.clone().unwrap_or_else(|| "-".into()))),
            (t(cx, "run.envf.missing"), SharedString::from(count("missing"))),
            (t(cx, "run.envf.empty"), SharedString::from(count("empty"))),
        ]
    }
    fn rows(&self, cx: &App) -> Vec<SheetRow> {
        let mut rows = Vec::new();
        for f in &self.files {
            let group = Some(f.name.clone());
            if let Some(e) = &f.error {
                rows.push(SheetRow {
                    id: row_id(&f.name, ""),
                    title: f.name.clone(),
                    detail: Some(e.clone()),
                    status: Some((Status::Error, t(cx, "run.envf.unreadable"))),
                    group,
                    ..Default::default()
                });
                continue;
            }
            for r in &f.rows {
                let id = row_id(&f.name, &r.key);
                let shown = self.revealed.get(&id);
                let detail = match (r.status.as_str(), shown) {
                    ("missing", _) => t(cx, "run.envf.notSet").to_string(),
                    (_, Some(v)) => v.clone(),
                    ("empty", None) => String::new(),
                    _ => MASK.to_owned(),
                };
                let mut actions = Vec::new();
                if r.status == "ok" || r.status == "extra" {
                    actions.push(if shown.is_some() { SheetAct::new("hide", t(cx, "run.envf.hide"), ButtonKind::Ghost) } else { SheetAct::new("reveal", t(cx, "run.envf.reveal"), ButtonKind::Ghost) });
                }
                actions.push(SheetAct::new("open", t(cx, "run.envf.open"), ButtonKind::Ghost).icon(Icon::File));
                rows.push(SheetRow {
                    id,
                    title: r.key.clone(),
                    detail: Some(detail),
                    meta: r.line.map(|l| format!("L{l}")),
                    status: Some((status_of(&r.status), t(cx, status_key(&r.status)))),
                    group: group.clone(),
                    actions,
                    ..Default::default()
                });
            }
        }
        rows
    }
    fn foot(&self, _: &[String], _: &str, cx: &App) -> Vec<SheetAct> {
        vec![
            SheetAct::new("reload", t(cx, "run.envf.recheck"), ButtonKind::Ghost).icon(Icon::Refresh),
            SheetAct::new("agent", t(cx, "run.envf.agent"), ButtonKind::Secondary).icon(Icon::Send).enabled(!missing_keys(&self.files).is_empty()),
        ]
    }
    fn act(&mut self, act: &str, row: Option<&str>, _: &[String], _: &str, cx: &App) -> Step {
        let ids = row.and_then(split_id);
        match act {
            "reload" => Step::Reload,
            "reveal" => match ids {
                Some((file, key)) => {
                    self.pending = row.map(str::to_owned);
                    Step::Call { channel: "ccm:env-reveal", args: vec![json!({ "root": self.root, "file": file, "key": key })] }
                }
                None => Step::Nothing,
            },
            "hide" => {
                if let Some(r) = row {
                    self.revealed.remove(r);
                }
                Step::Nothing
            }
            "open" => ids.map_or(Step::Nothing, |(file, _)| Step::Open(format!("{}/{file}", self.root.trim_end_matches(['/', '\\'])))),
            "agent" => {
                let list = missing_keys(&self.files).iter().map(|(f, k)| format!("{k} ({f})")).collect::<Vec<_>>().join(", ");
                Step::Fill(t_args(cx, "run.envf.prompt", &[("keys", list), ("template", self.template.clone().unwrap_or_default())]).to_string())
            }
            _ => Step::Nothing,
        }
    }
    fn replied(&mut self, act: &str, reply: &Reply, cx: &App) -> Step {
        let v = match reply {
            Ok(v) => v,
            Err(e) => return Step::Note(t_args(cx, e.key(), &[("detail", e.detail())])),
        };
        if act != "reveal" {
            return Step::Nothing;
        }
        match (bool_of(v, "ok"), self.pending.take(), str_of(v, "value")) {
            (true, Some(id), Some(value)) => {
                self.revealed.clear();
                self.revealed.insert(id, value.to_owned());
                Step::Nothing
            }
            _ => Step::Note(t_args(cx, "run.envf.failed", &[("error", str_of(v, "error").unwrap_or("failed").to_owned())])),
        }
    }
    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        (t(cx, "run.envf.emptyTitle"), t(cx, "run.envf.emptyBody"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Value {
        json!({ "ok": true, "root": "/p", "template": { "name": ".env.example", "keys": [] }, "files": [
            { "name": ".env", "rows": [{ "key": "API_KEY", "status": "ok", "line": 1 }, { "key": "EMPTY", "status": "empty", "line": 2 }, { "key": "NEW", "status": "missing", "line": null }] },
            { "name": ".env.local", "rows": [], "error": "too-large" }
        ] })
    }

    #[test]
    fn parses_rows_and_collects_missing() {
        let mut s = EnvSheet::new("/p".into());
        assert!(!s.parse(&sample()));
        assert_eq!((s.files.len(), s.template.as_deref()), (2, Some(".env.example")));
        assert_eq!(missing_keys(&s.files), vec![(".env".to_owned(), "NEW".to_owned())]);
        assert_eq!(s.files[1].error.as_deref(), Some("too-large"));
        assert!(!s.parse(&json!({ "ok": false, "error": "denied" })));
        assert_eq!((s.error.as_deref(), s.files.len()), (Some("denied"), 0));
    }

    #[test]
    fn ids_roundtrip_and_status_maps_to_icon_status() {
        let id = row_id(".env", "A_B");
        assert_eq!(split_id(&id), Some((".env", "A_B")));
        assert_eq!((status_of("ok"), status_of("empty"), status_of("missing"), status_of("extra")), (Status::Done, Status::Waiting, Status::Error, Status::Idle));
    }
}
