use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{ButtonKind, SheetAct, SheetModel, SheetRow, Step, confirm};
use crate::vm::channels::{Reply, bool_of, list_of, num_of, str_of};
use crate::vm::status::Status;
use gpui::{App, SharedString};
use serde_json::Value;

use super::options::{PreviewOptions, shot_path};
use std::path::PathBuf;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LayoutEnv {
    pub jar: bool,
    pub bundle: String,
    pub jdk_ok: bool,
    pub daemon: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rendered {
    pub kind: String,
    pub width: u32,
    pub height: u32,
    pub ms: u32,
    pub cached: bool,
    pub png_url: Option<String>,
    pub diags: Vec<(String, String)>,
    pub flags: Vec<&'static str>,
    pub swatches: Vec<(String, String)>,
}

pub fn parse_status(v: &Value) -> LayoutEnv {
    LayoutEnv {
        jar: bool_of(v, "jar"),
        bundle: str_of(&v["bundle"], "state").unwrap_or("missing").to_owned(),
        jdk_ok: bool_of(&v["jdk"], "ok"),
        daemon: str_of(v, "daemon").unwrap_or("").to_owned(),
    }
}

pub fn parse_render(v: &Value) -> Result<Rendered, (String, Option<String>)> {
    if !bool_of(v, "ok") {
        return Err((str_of(v, "code").unwrap_or("failed").to_owned(), str_of(v, "detail").map(str::to_owned)));
    }
    let flags = [("frameworkOnly", "run.pv.flag.frameworkOnly"), ("builtinLibs", "run.pv.flag.builtinLibs"), ("sourceOnly", "run.pv.flag.sourceOnly")].iter().filter(|(k, _)| bool_of(v, k)).map(|(_, l)| *l).collect();
    Ok(Rendered {
        kind: str_of(v, "kind").unwrap_or("layout").to_owned(),
        width: num_of(v, "width").unwrap_or(0.0) as u32,
        height: num_of(v, "height").unwrap_or(0.0) as u32,
        ms: num_of(v, "renderMs").unwrap_or(0.0) as u32,
        cached: bool_of(v, "cached"),
        png_url: str_of(v, "pngUrl").map(str::to_owned),
        diags: list_of(v, "diagnostics").iter().map(|d| (str_of(d, "severity").unwrap_or("info").to_owned(), str_of(d, "message").unwrap_or("").to_owned())).collect(),
        flags,
        swatches: list_of(v, "swatches").iter().map(|s| (str_of(s, "state").unwrap_or("").to_owned(), str_of(s, "color").unwrap_or("").to_owned())).collect(),
    })
}

pub fn error_key(code: &str) -> &'static str {
    match code {
        "denied" => "run.pv.err.denied",
        "bad-params" => "run.pv.err.badParams",
        "too-large" => "run.pv.err.tooLarge",
        "jar-missing" => "run.pv.err.jarMissing",
        "bundle-missing" => "run.pv.err.bundleMissing",
        "missing" => "run.pv.err.missing",
        "not-drawable" => "run.pv.err.notDrawable",
        _ => "run.pv.err.other",
    }
}

pub fn diag_status(sev: &str) -> Status {
    match sev {
        "error" => Status::Error,
        "warning" => Status::Waiting,
        _ => Status::Idle,
    }
}

pub fn render_args(drawable: bool, file: &str, opts: &PreviewOptions) -> Vec<Value> {
    opts.args(drawable, file)
}

pub fn shot_dir() -> PathBuf {
    std::env::temp_dir().join("orrery-win-preview")
}

pub struct LayoutSheet {
    pub root: String,
    pub file: String,
    pub env: Option<LayoutEnv>,
    pub result: Option<Rendered>,
    pub error: Option<(String, Option<String>)>,
    pub opts: PreviewOptions,
    pub shot: Option<(PathBuf, u32, u32)>,
    pub shot_error: Option<String>,
    pub dir: PathBuf,
    drawable: bool,
}

impl LayoutSheet {
    pub fn new(root: String, file: String, drawable: bool) -> LayoutSheet {
        let pruned = shot_dir();
        std::thread::spawn(move || crate::vm::local_fetch::prune_dir(&pruned, std::path::Path::new(""), std::time::Duration::from_secs(86_400)));
        LayoutSheet { root, file, env: None, result: None, error: None, opts: PreviewOptions::default(), shot: None, shot_error: None, dir: shot_dir(), drawable }
    }

    pub fn is_drawable(&self) -> bool {
        self.drawable
    }

    fn ready(&self) -> bool {
        self.env.as_ref().is_some_and(|e| e.bundle == "ready")
    }

    fn option_rows(&self, cx: &App) -> Vec<SheetRow> {
        let group = Some(t(cx, "run.pv.opts").to_string());
        let (w, h, d) = self.opts.dims();
        let change = || vec![SheetAct::new("opt", t(cx, "run.pv.change"), ButtonKind::Secondary).icon(Icon::Refresh)];
        let mut rows = vec![
            SheetRow {
                id: "opt:device".into(),
                title: t(cx, "run.pv.opt.device").to_string(),
                detail: Some(format!("{} {w}x{h} {d}dpi", t(cx, &format!("run.pv.device.{}", self.opts.device_id())))),
                group: group.clone(),
                actions: change(),
                ..Default::default()
            },
            SheetRow {
                id: "opt:theme".into(),
                title: t(cx, "run.pv.opt.theme").to_string(),
                detail: Some(t(cx, if self.opts.night { "run.pv.theme.dark" } else { "run.pv.theme.light" }).to_string()),
                group: group.clone(),
                actions: change(),
                ..Default::default()
            },
        ];
        if !self.drawable {
            let loc = self.opts.locale_id();
            rows.push(SheetRow {
                id: "opt:locale".into(),
                title: t(cx, "run.pv.opt.locale").to_string(),
                detail: Some(if loc.is_empty() { t(cx, "run.pv.locale.default").to_string() } else { loc.to_owned() }),
                group,
                actions: change(),
                ..Default::default()
            });
        }
        rows
    }
}

impl SheetModel for LayoutSheet {
    fn id(&self) -> &'static str {
        "layoutpreview"
    }
    fn icon(&self) -> Icon {
        Icon::Layout
    }
    fn title(&self, cx: &App) -> SharedString {
        t(cx, "run.pv.title")
    }
    fn wide(&self) -> bool {
        true
    }
    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        Some(("ccm:layout-status", Vec::new()))
    }
    fn parse(&mut self, v: &Value) -> bool {
        self.env = Some(parse_status(v));
        false
    }
    fn tabs(&self, cx: &App) -> Vec<(&'static str, SharedString)> {
        vec![("layout", t(cx, "run.pv.tab.layout")), ("drawable", t(cx, "run.pv.tab.drawable"))]
    }
    fn tab(&self) -> &'static str {
        if self.drawable { "drawable" } else { "layout" }
    }
    fn set_tab(&mut self, tab: &'static str) {
        self.drawable = tab == "drawable";
        self.result = None;
        self.error = None;
        self.shot = None;
        self.shot_error = None;
    }
    fn image(&self) -> Option<PathBuf> {
        self.shot.as_ref().map(|(p, _, _)| p.clone())
    }
    fn field(&self, cx: &App) -> Option<SharedString> {
        Some(t(cx, "run.pv.field"))
    }
    fn field_init(&self) -> String {
        self.file.clone()
    }
    fn hint(&self, cx: &App) -> Option<SharedString> {
        Some(match &self.error {
            Some((code, detail)) => t_args(cx, error_key(code), &[("code", code.clone()), ("detail", detail.clone().unwrap_or_default())]),
            None => t(cx, "run.pv.hint"),
        })
    }
    fn stats(&self, cx: &App) -> Vec<(SharedString, SharedString)> {
        let Some(r) = &self.result else { return Vec::new() };
        vec![
            (t(cx, "run.pv.size"), SharedString::from(format!("{}x{}", r.width, r.height))),
            (t(cx, "run.pv.time"), t_args(cx, "run.pv.ms", &[("ms", r.ms.to_string())])),
            (t(cx, "run.pv.cache"), t(cx, if r.cached { "run.pv.cached" } else { "run.pv.fresh" })),
        ]
    }
    fn rows(&self, cx: &App) -> Vec<SheetRow> {
        let mut rows = Vec::new();
        let env_group = Some(t(cx, "run.pv.env").to_string());
        if let Some(e) = &self.env {
            let ok = |b: bool| if b { (Status::Done, t(cx, "run.pv.ok")) } else { (Status::Error, t(cx, "run.pv.bad")) };
            for (id, label, st, detail) in [
                ("env:jar", "run.pv.env.jar", ok(e.jar), String::new()),
                ("env:bundle", "run.pv.env.bundle", ok(e.bundle == "ready"), e.bundle.clone()),
                ("env:jdk", "run.pv.env.jdk", ok(e.jdk_ok), String::new()),
                ("env:daemon", "run.pv.env.daemon", (Status::Idle, SharedString::from(e.daemon.clone())), String::new()),
            ] {
                rows.push(SheetRow { id: id.into(), title: t(cx, label).to_string(), detail: Some(detail), status: Some(st), group: env_group.clone(), ..Default::default() });
            }
        }
        rows.extend(self.option_rows(cx));
        let Some(r) = &self.result else { return rows };
        let group = Some(t(cx, "run.pv.result").to_string());
        if let Some(e) = &self.shot_error {
            rows.push(SheetRow {
                id: "shot:err".into(),
                title: t(cx, "run.pv.shotFailed").to_string(),
                detail: Some(e.clone()),
                status: Some((Status::Error, t(cx, "run.pv.bad"))),
                group: group.clone(),
                ..Default::default()
            });
        }
        if r.png_url.is_some() {
            rows.push(SheetRow {
                id: "image".into(),
                title: t_args(cx, "run.pv.image", &[("kind", r.kind.clone())]).to_string(),
                detail: Some(format!("{}x{}", r.width, r.height)),
                status: Some((Status::Done, t(cx, "run.pv.rendered"))),
                group: group.clone(),
                actions: vec![SheetAct::new("image", t(cx, "run.pv.openImage"), ButtonKind::Secondary).icon(Icon::FileImage)],
                ..Default::default()
            });
        }
        for (i, f) in r.flags.iter().enumerate() {
            rows.push(SheetRow { id: format!("flag:{i}"), title: t(cx, f).to_string(), status: Some((Status::Waiting, t(cx, "run.pv.note"))), group: group.clone(), ..Default::default() });
        }
        for (i, (state, color)) in r.swatches.iter().enumerate() {
            rows.push(SheetRow { id: format!("sw:{i}"), title: state.clone(), detail: Some(color.clone()), group: group.clone(), ..Default::default() });
        }
        for (i, (sev, msg)) in r.diags.iter().enumerate() {
            rows.push(SheetRow {
                id: format!("diag:{i}"),
                title: msg.clone(),
                status: Some((diag_status(sev), t(cx, match sev.as_str() { "error" => "run.pv.sev.error", "warning" => "run.pv.sev.warning", _ => "run.pv.sev.info" }))),
                group: Some(t(cx, "run.pv.diag").to_string()),
                ..Default::default()
            });
        }
        rows
    }
    fn foot(&self, _: &[String], field: &str, cx: &App) -> Vec<SheetAct> {
        let missing_bundle = self.env.as_ref().is_some_and(|e| e.bundle == "missing");
        vec![
            SheetAct::new("reload", t(cx, "run.pv.recheck"), ButtonKind::Ghost).icon(Icon::Refresh),
            SheetAct::new("download", t(cx, "run.pv.download"), ButtonKind::Secondary).icon(Icon::Download).enabled(missing_bundle),
            SheetAct::new("render", t(cx, "run.pv.render"), ButtonKind::Primary).icon(Icon::Play).enabled(self.ready() && !field.trim().is_empty()),
        ]
    }
    fn act(&mut self, act: &str, row: Option<&str>, _: &[String], field: &str, cx: &App) -> Step {
        match act {
            "reload" => Step::Reload,
            "opt" => {
                match row {
                    Some("opt:device") => self.opts.next_device(),
                    Some("opt:theme") => self.opts.toggle_night(),
                    Some("opt:locale") => self.opts.next_locale(),
                    _ => {}
                }
                Step::Nothing
            }
            "render" => {
                let file = field.trim();
                if file.is_empty() {
                    return Step::Note(t(cx, "run.pv.needFile"));
                }
                self.file = file.to_owned();
                self.shot = None;
                self.shot_error = None;
                let channel = if self.drawable { "ccm:drawable-render" } else { "ccm:layout-render" };
                Step::Call { channel, args: render_args(self.drawable, file, &self.opts) }
            }
            "download" => confirm(t(cx, "run.pv.downloadTitle"), t(cx, "run.pv.downloadBody"), t(cx, "run.pv.download"), t(cx, "set.cancel"), Step::Call { channel: "ccm:layout-download", args: Vec::new() }),
            "image" => self.result.as_ref().and_then(|r| r.png_url.clone()).map_or(Step::Nothing, Step::Open),
            _ => Step::Nothing,
        }
    }
    fn replied(&mut self, act: &str, reply: &Reply, cx: &App) -> Step {
        let v = match reply {
            Ok(v) => v,
            Err(e) if act == "fetch" => {
                self.shot_error = Some(e.detail());
                return Step::Nothing;
            }
            Err(e) => return Step::Note(t_args(cx, e.key(), &[("detail", e.detail())])),
        };
        match act {
            "render" => match parse_render(v) {
                Ok(r) => {
                    let fetch = r.png_url.clone().map(|url| Step::Fetch { dest: shot_path(&self.dir, &url), url });
                    self.result = Some(r);
                    self.error = None;
                    fetch.unwrap_or(Step::Nothing)
                }
                Err(e) => {
                    self.result = None;
                    self.error = Some(e);
                    Step::Nothing
                }
            },
            "fetch" => {
                self.shot = str_of(v, "path").map(|p| (PathBuf::from(p), num_of(v, "width").unwrap_or(0.0) as u32, num_of(v, "height").unwrap_or(0.0) as u32));
                Step::Nothing
            }
            "download" => Step::Reload,
            _ => Step::Nothing,
        }
    }
    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        (t(cx, "run.pv.emptyTitle"), t(cx, "run.pv.emptyBody"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_render_success_and_failure() {
        let ok = parse_render(&json!({ "ok": true, "width": 540, "height": 1200, "renderMs": 87.4, "cached": true, "pngUrl": "http://127.0.0.1:1/t/a.png", "frameworkOnly": true, "diagnostics": [{ "severity": "warning", "message": "m" }, { "severity": "x", "message": "n" }] })).unwrap();
        assert_eq!((ok.width, ok.height, ok.ms, ok.cached), (540, 1200, 87, true));
        assert_eq!((ok.flags.as_slice(), ok.diags[1].0.as_str()), (["run.pv.flag.frameworkOnly"].as_slice(), "x"));
        assert_eq!(parse_render(&json!({ "ok": false, "code": "bundle-missing", "detail": "d" })), Err(("bundle-missing".into(), Some("d".into()))));
        assert_eq!(parse_render(&json!(null)).unwrap_err().0, "failed");
        assert_eq!((error_key("jar-missing"), error_key("zzz")), ("run.pv.err.jarMissing", "run.pv.err.other"));
        assert_eq!((diag_status("error"), diag_status("warning"), diag_status("info")), (Status::Error, Status::Waiting, Status::Idle));
    }

    #[test]
    fn render_args_differ_per_kind_and_status_parses() {
        let l = render_args(false, "/p/a.xml", &PreviewOptions::default());
        assert_eq!((l[0]["device"]["density"].as_u64(), l[0]["scale"].as_f64()), (Some(420), Some(0.5)));
        let d = render_args(true, "/p/d.xml", &PreviewOptions::default());
        assert_eq!((d[0]["width"].as_u64(), d[0].get("device").is_none()), (Some(1080), true));
        let e = parse_status(&json!({ "jar": true, "bundle": { "state": "ready" }, "jdk": { "ok": false }, "daemon": "stopped" }));
        assert_eq!((e.jar, e.bundle.as_str(), e.jdk_ok, e.daemon.as_str()), (true, "ready", false, "stopped"));
    }
}
