use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{ButtonKind, SheetAct, SheetModel, SheetRow, Step, confirm};
use crate::vm::channels::{ChannelEvent, Reply, bool_of, list_of, num_of, str_of};
use crate::vm::disk_fmt::format_size;
use crate::vm::status::Status;
use gpui::{App, SharedString};
use serde_json::{Value, json};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Check {
    pub id: String,
    pub status: String,
    pub detail: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Built {
    pub name: String,
    pub path: String,
    pub kind: String,
    pub size: Option<f64>,
    pub version: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReleaseApp {
    pub dir: String,
    pub name: String,
    pub version: String,
    pub variants: Vec<String>,
    pub checks: Vec<Check>,
    pub green: bool,
    pub built: Option<Built>,
}

pub fn parse_plan(v: &Value) -> Vec<ReleaseApp> {
    list_of(v, "apps")
        .iter()
        .map(|a| ReleaseApp {
            dir: str_of(a, "dir").unwrap_or("").to_owned(),
            name: str_of(a, "name").unwrap_or("app").to_owned(),
            version: str_of(a, "version").map(str::to_owned).unwrap_or_else(|| str_of(&a["version"], "name").unwrap_or("").to_owned()),
            variants: list_of(a, "variants").iter().filter_map(Value::as_str).map(str::to_owned).collect(),
            checks: list_of(a, "rows")
                .iter()
                .map(|r| Check {
                    id: str_of(r, "id").unwrap_or("").to_owned(),
                    status: str_of(r, "status").unwrap_or("fail").to_owned(),
                    detail: str_of(r, "detail").unwrap_or("").to_owned(),
                })
                .collect(),
            green: bool_of(a, "green"),
            built: None,
        })
        .collect()
}

pub fn attach_board(apps: &mut [ReleaseApp], v: &Value) {
    for b in list_of(v, "apps") {
        let dir = str_of(b, "dir").unwrap_or("");
        let Some(app) = apps.iter_mut().find(|a| a.dir == dir) else { continue };
        let lb = &b["lastBuild"];
        if let Some(path) = str_of(lb, "path") {
            app.built = Some(Built {
                name: str_of(lb, "name").unwrap_or("").to_owned(),
                path: path.to_owned(),
                kind: str_of(lb, "kind").unwrap_or("apk").to_owned(),
                size: num_of(lb, "fileSize"),
                version: str_of(lb, "versionName").unwrap_or("").to_owned(),
            });
        }
    }
}

pub fn log_text(line: &Value) -> Option<&str> {
    line.as_str().or_else(|| line.get("text").and_then(Value::as_str))
}

pub fn last_log_line(lines: &[Value]) -> String {
    lines.iter().rev().filter_map(log_text).map(str::trim).find(|t| !t.is_empty()).unwrap_or("").chars().take(160).collect()
}

const BACKLOG_MAX: usize = 64;

pub fn can_build(app: Option<&ReleaseApp>, variant: &str) -> bool {
    app.is_some_and(|a| a.green && (variant == "release" || a.variants.iter().any(|v| v == variant)))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Plan,
    Board,
}

pub struct ReleaseSheet {
    pub root: String,
    pub apps: Vec<ReleaseApp>,
    pub app: usize,
    pub variant: &'static str,
    pub session: Option<String>,
    pub error: Option<String>,
    stage: Stage,
    backlog: Vec<Value>,
}

impl ReleaseSheet {
    pub fn new(root: String) -> ReleaseSheet {
        ReleaseSheet { root, apps: Vec::new(), app: 0, variant: "release", session: None, error: None, stage: Stage::Plan, backlog: Vec::new() }
    }

    pub fn current(&self) -> Option<&ReleaseApp> {
        self.apps.get(self.app)
    }

    fn build_step(&self, artifact: &'static str, cx: &App) -> Step {
        let Some(app) = self.current().filter(|_| can_build(self.current(), self.variant)) else { return Step::Note(t(cx, "release.notGreen")) };
        let call = Step::Call { channel: "ccm:release-build-start", args: vec![json!({ "root": self.root, "variant": self.variant, "artifact": artifact, "app": app.dir })] };
        confirm(
            t_args(cx, "release.confirmTitle", &[("app", app.name.clone()), ("artifact", artifact.to_uppercase())]),
            t_args(cx, "release.confirmBody", &[("variant", self.variant.to_owned()), ("version", app.version.clone())]),
            t(cx, "release.build"),
            t(cx, "set.cancel"),
            call,
        )
    }

    fn handle(&mut self, p: &Value, cx: &App) -> Step {
        let Some(sid) = self.session.clone() else { return Step::Nothing };
        let mine = |v: &Value| str_of(v, "sessionId") == Some(sid.as_str());
        match str_of(p, "type") {
            Some("log") if mine(p) => Step::Progress(None, SharedString::from(last_log_line(list_of(p, "lines")))),
            Some("session") if str_of(&p["session"], "id") == Some(sid.as_str()) => {
                let state = str_of(&p["session"], "state").unwrap_or("").to_owned();
                let frac = num_of(&p["session"], "progress").map(|f| f as f32);
                if matches!(state.as_str(), "done" | "stopped" | "failed" | "exited") {
                    self.session = None;
                    self.backlog.clear();
                    return Step::Seq(vec![Step::Progress(frac, t_args(cx, "release.state", &[("state", state)])), Step::Reload]);
                }
                Step::Progress(frac, t_args(cx, "release.state", &[("state", state)]))
            }
            Some("error") if mine(p) => {
                self.session = None;
                self.backlog.clear();
                Step::Seq(vec![Step::Progress(None, SharedString::default()), Step::Note(t_args(cx, "release.failed", &[("error", str_of(&p["error"], "code").unwrap_or("failed").to_owned())]))])
            }
            _ => Step::Nothing,
        }
    }

    fn adopt(&mut self, sid: String, cx: &App) -> Step {
        self.session = Some(sid);
        let mut steps = vec![Step::Progress(None, t(cx, "release.started"))];
        for p in std::mem::take(&mut self.backlog) {
            steps.push(self.handle(&p, cx));
        }
        Step::Seq(steps)
    }

    fn fail(&mut self, error: String, cx: &App) -> Step {
        self.session = None;
        self.backlog.clear();
        Step::Seq(vec![Step::Progress(None, SharedString::default()), Step::Note(t_args(cx, "release.failed", &[("error", error)]))])
    }
}

impl SheetModel for ReleaseSheet {
    fn id(&self) -> &'static str {
        "release"
    }
    fn icon(&self) -> Icon {
        Icon::Download
    }
    fn title(&self, cx: &App) -> SharedString {
        t(cx, "release.title")
    }
    fn wide(&self) -> bool {
        true
    }
    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        match self.stage {
            Stage::Plan => Some(("ccm:release-build-plan", vec![json!(self.root)])),
            Stage::Board => Some(("ccm:release-board", vec![json!({ "root": self.root })])),
        }
    }
    fn parse(&mut self, v: &Value) -> bool {
        match self.stage {
            Stage::Plan => {
                if !bool_of(v, "ok") {
                    self.error = Some(str_of(v, "error").unwrap_or("failed").to_owned());
                    return false;
                }
                self.error = None;
                self.apps = parse_plan(v);
                self.app = self.app.min(self.apps.len().saturating_sub(1));
                self.stage = Stage::Board;
                !self.apps.is_empty()
            }
            Stage::Board => {
                attach_board(&mut self.apps, v);
                self.stage = Stage::Plan;
                false
            }
        }
    }
    fn events(&self) -> &'static [&'static str] {
        &["ccm:run-event"]
    }
    fn event(&mut self, ev: &ChannelEvent, cx: &App) -> Step {
        if self.session.is_none() {
            if self.backlog.len() >= BACKLOG_MAX {
                self.backlog.remove(0);
            }
            self.backlog.push(ev.payload.clone());
            return Step::Nothing;
        }
        self.handle(&ev.payload, cx)
    }
    fn tabs(&self, cx: &App) -> Vec<(&'static str, SharedString)> {
        let mut v = vec![("release", t(cx, "release.variant.release"))];
        if self.current().is_some_and(|a| a.variants.iter().any(|x| x == "noAds")) {
            v.push(("noAds", t(cx, "release.variant.noAds")));
        }
        v
    }
    fn tab(&self) -> &'static str {
        self.variant
    }
    fn set_tab(&mut self, tab: &'static str) {
        self.variant = tab;
    }
    fn stats(&self, cx: &App) -> Vec<(SharedString, SharedString)> {
        let Some(a) = self.current() else { return Vec::new() };
        let fails = a.checks.iter().filter(|c| c.status == "fail").count();
        vec![
            (t(cx, "release.app"), SharedString::from(a.name.clone())),
            (t(cx, "release.version"), SharedString::from(a.version.clone())),
            (t(cx, "release.preflight"), t(cx, if a.green { "release.green" } else { "release.blocked" })),
            (t(cx, "release.fails"), SharedString::from(fails.to_string())),
        ]
    }
    fn hint(&self, cx: &App) -> Option<SharedString> {
        Some(match &self.error {
            Some(e) => t_args(cx, "release.failed", &[("error", e.clone())]),
            None => t(cx, "release.hint"),
        })
    }
    fn rows(&self, cx: &App) -> Vec<SheetRow> {
        let mut rows = Vec::new();
        for (i, a) in self.apps.iter().enumerate() {
            let group = Some(format!("{} ({})", a.name, a.dir));
            if self.apps.len() > 1 && i != self.app {
                rows.push(SheetRow {
                    id: format!("app:{i}"),
                    title: a.name.clone(),
                    group: group.clone(),
                    actions: vec![SheetAct::new("pickApp", t(cx, "release.useApp"), ButtonKind::Ghost)],
                    ..Default::default()
                });
                continue;
            }
            for c in &a.checks {
                let st = match c.status.as_str() {
                    "ok" => (Status::Done, t(cx, "release.ok")),
                    "warn" => (Status::Waiting, t(cx, "release.warn")),
                    _ => (Status::Error, t(cx, "release.fail")),
                };
                rows.push(SheetRow {
                    id: format!("check:{}", c.id),
                    title: c.id.clone(),
                    detail: Some(c.detail.clone()),
                    status: Some(st),
                    group: group.clone(),
                    ..Default::default()
                });
            }
            if let Some(b) = &a.built {
                rows.push(SheetRow {
                    id: format!("built:{i}"),
                    title: b.name.clone(),
                    detail: Some(b.path.clone()),
                    meta: Some(format_size(b.size)),
                    badge: Some(SharedString::from(format!("{} {}", b.kind.to_uppercase(), b.version))),
                    group: Some(t(cx, "release.lastBuild").to_string()),
                    actions: vec![
                        SheetAct::new("info", t(cx, "release.info"), ButtonKind::Ghost),
                        SheetAct::new("send", t(cx, "release.sendPhone"), ButtonKind::Secondary).icon(Icon::Phone).enabled(b.kind == "apk"),
                    ],
                    ..Default::default()
                });
            }
        }
        rows
    }
    fn foot(&self, _: &[String], _: &str, cx: &App) -> Vec<SheetAct> {
        let ok = can_build(self.current(), self.variant) && self.session.is_none();
        vec![
            SheetAct::new("reload", t(cx, "release.recheck"), ButtonKind::Ghost).icon(Icon::Refresh),
            SheetAct::new("aab", t(cx, "release.buildAab"), ButtonKind::Secondary).enabled(ok),
            SheetAct::new("apk", t(cx, "release.buildApk"), ButtonKind::Primary).icon(Icon::Play).enabled(ok),
        ]
    }
    fn act(&mut self, act: &str, row: Option<&str>, _: &[String], _: &str, cx: &App) -> Step {
        let built = row.and_then(|r| r.strip_prefix("built:")).and_then(|i| i.parse::<usize>().ok()).and_then(|i| self.apps.get(i)).and_then(|a| a.built.clone());
        match act {
            "reload" => Step::Reload,
            "pickApp" => {
                self.app = row.and_then(|r| r.strip_prefix("app:")).and_then(|i| i.parse().ok()).unwrap_or(0);
                Step::Nothing
            }
            "apk" | "aab" => self.build_step(if act == "apk" { "apk" } else { "aab" }, cx),
            "info" => built.map_or(Step::Nothing, |b| Step::Call { channel: "ccm:release-build-info", args: vec![json!({ "root": self.root, "path": b.path })] }),
            "send" => match built {
                Some(b) => {
                    let version = self.current().map(|a| a.version.clone()).unwrap_or_default();
                    let call = Step::Call { channel: "ccm:release-send", args: vec![json!({ "root": self.root, "path": b.path, "to": "phone", "version": b.version })] };
                    confirm(
                        t_args(cx, "release.sendTitle", &[("name", b.name.clone())]),
                        t_args(cx, "release.sendBody", &[("version", version)]),
                        t(cx, "release.send"),
                        t(cx, "set.cancel"),
                        call,
                    )
                }
                None => Step::Nothing,
            },
            _ => Step::Nothing,
        }
    }
    fn replied(&mut self, act: &str, reply: &Reply, cx: &App) -> Step {
        let v = match reply {
            Ok(v) => v,
            Err(e) => {
                let note = Step::Note(t_args(cx, e.key(), &[("detail", e.detail())]));
                if matches!(act, "apk" | "aab") {
                    self.session = None;
                    self.backlog.clear();
                    return Step::Seq(vec![Step::Progress(None, SharedString::default()), note]);
                }
                return note;
            }
        };
        if !bool_of(v, "ok") {
            let err = str_of(v, "error").map(str::to_owned).or_else(|| str_of(&v["error"], "code").map(str::to_owned)).unwrap_or_else(|| "failed".into());
            if matches!(act, "apk" | "aab") {
                return self.fail(err, cx);
            }
            return Step::Note(t_args(cx, "release.failed", &[("error", err)]));
        }
        match act {
            "apk" | "aab" => match str_of(v, "sessionId") {
                Some(sid) => self.adopt(sid.to_owned(), cx),
                None => self.fail("no-session".into(), cx),
            },
            "info" => Step::Note(t_args(
                cx,
                "release.infoText",
                &[
                    ("size", format_size(num_of(v, "size"))),
                    ("sha", str_of(v, "sha256").unwrap_or("").chars().take(16).collect()),
                    ("version", format!("{} ({})", str_of(v, "versionName").unwrap_or(""), num_of(v, "versionCode").unwrap_or(0.0))),
                    ("delta", num_of(v, "delta").map(|d| format!("{d:+.0}")).unwrap_or_default()),
                ],
            )),
            "send" => Step::Note(t(cx, "release.sent")),
            _ => Step::Nothing,
        }
    }
    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        (t(cx, "release.emptyTitle"), t(cx, "release.emptyBody"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan() -> Value {
        json!({ "ok": true, "root": "/p", "apps": [{ "kind": "flutter", "dir": "/p", "name": "Demo", "version": "1.2.0", "variants": ["release", "noAds"], "rows": [{ "id": "keystore", "status": "ok", "detail": "" }, { "id": "admobTest", "status": "warn", "detail": "test id" }], "green": true }] })
    }

    #[test]
    fn plan_then_board_then_gate() {
        let mut s = ReleaseSheet::new("/p".into());
        assert!(s.parse(&plan()));
        assert_eq!(s.load().map(|l| l.0), Some("ccm:release-board"));
        assert!(!s.parse(&json!({ "ok": true, "apps": [{ "dir": "/p", "lastBuild": { "name": "app.apk", "path": "/p/build/app.apk", "kind": "apk", "fileSize": 1024, "versionName": "1.2.0" } }] })));
        assert_eq!(s.apps[0].built.as_ref().map(|b| b.path.as_str()), Some("/p/build/app.apk"));
        assert!(can_build(s.current(), "release") && can_build(s.current(), "noAds"));
        s.apps[0].green = false;
        assert!(!can_build(s.current(), "release"));
        assert!(!can_build(None, "release"));
    }
}
