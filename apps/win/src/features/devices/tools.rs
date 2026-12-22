use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{ButtonKind, SheetAct, SheetModel, SheetRow, SheetView, Step};
use crate::vm::channels::{self, Reply, bool_of, list_of, num_of, str_of};
use crate::vm::png_file::write_png;
use crate::vm::status::Status;
use gpui::{App, SharedString};
use serde_json::{Value, json};
use std::path::PathBuf;

pub const NODES_MAX: usize = 300;

pub(super) fn fail_note(reply: &Reply, cx: &App) -> Option<Step> {
    match reply {
        Ok(v) if bool_of(v, "ok") => None,
        Ok(v) => Some(Step::Note(t_args(cx, "devices.toolFailed", &[("error", str_of(v, "error").or(str_of(v, "detail")).unwrap_or("failed").to_owned())]))),
        Err(e) => Some(Step::Note(t_args(cx, e.key(), &[("detail", e.detail())]))),
    }
}

pub struct CaptureSheet {
    pub serial: String,
    pub name: String,
    pub dir: PathBuf,
    pub shots: Vec<PathBuf>,
    pub nodes: Vec<(usize, String)>,
    pub tab: &'static str,
    pub recording: bool,
    pub token: Option<String>,
    pub starting: bool,
}

impl CaptureSheet {
    pub fn new(serial: String, name: String, dir: PathBuf) -> CaptureSheet {
        CaptureSheet { serial, name, dir, shots: Vec::new(), nodes: Vec::new(), tab: "shots", recording: false, token: None, starting: false }
    }

    pub fn save_png(&mut self, b64: &str) -> Option<PathBuf> {
        let path = write_png(&self.dir, &self.serial, b64)?;
        self.shots.insert(0, path.clone());
        Some(path)
    }
}

pub fn parse_nodes(v: &Value) -> Vec<(usize, String)> {
    list_of(v, "nodes")
        .iter()
        .filter_map(|n| {
            let cls = str_of(n, "cls").unwrap_or("").rsplit('.').next().unwrap_or("").to_owned();
            let label = [str_of(n, "text"), str_of(n, "desc"), str_of(n, "resId")].into_iter().flatten().next().unwrap_or("").to_owned();
            (!label.is_empty() || bool_of(n, "clickable")).then(|| (num_of(n, "depth").unwrap_or(0.0) as usize, format!("{cls} {label}").trim().to_owned()))
        })
        .take(NODES_MAX)
        .collect()
}

impl SheetModel for CaptureSheet {
    fn id(&self) -> &'static str {
        "capture"
    }
    fn icon(&self) -> Icon {
        Icon::Device
    }
    fn title(&self, cx: &App) -> SharedString {
        t_args(cx, "devices.capture.title", &[("name", self.name.clone())])
    }
    fn wide(&self) -> bool {
        true
    }
    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        None
    }
    fn parse(&mut self, _: &Value) -> bool {
        false
    }
    fn tabs(&self, cx: &App) -> Vec<(&'static str, SharedString)> {
        vec![("shots", t(cx, "devices.capture.shots")), ("tree", t(cx, "devices.capture.tree"))]
    }
    fn tab(&self) -> &'static str {
        self.tab
    }
    fn set_tab(&mut self, tab: &'static str) {
        self.tab = tab;
    }
    fn image(&self) -> Option<PathBuf> {
        (self.tab == "shots").then(|| self.shots.first().cloned()).flatten()
    }
    fn hint(&self, cx: &App) -> Option<SharedString> {
        Some(t(cx, if self.recording { "devices.capture.recording" } else { "devices.capture.hint" }))
    }
    fn rows(&self, cx: &App) -> Vec<SheetRow> {
        if self.tab == "tree" {
            return self
                .nodes
                .iter()
                .enumerate()
                .map(|(i, (d, l))| SheetRow { id: i.to_string(), title: format!("{}{l}", "  ".repeat((*d).min(12))), ..Default::default() })
                .collect();
        }
        self.shots
            .iter()
            .enumerate()
            .map(|(i, p)| SheetRow {
                id: i.to_string(),
                title: p.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default(),
                detail: Some(p.to_string_lossy().into_owned()),
                actions: vec![
                    SheetAct::new("copy", t(cx, "devices.capture.copy"), ButtonKind::Ghost).icon(Icon::Copy),
                    SheetAct::new("agent", t(cx, "devices.capture.agent"), ButtonKind::Secondary).icon(Icon::Send),
                ],
                ..Default::default()
            })
            .collect()
    }
    fn foot(&self, _: &[String], _: &str, cx: &App) -> Vec<SheetAct> {
        let mut v = vec![SheetAct::new("dump", t(cx, "devices.capture.dump"), ButtonKind::Ghost)];
        if self.recording {
            v.push(SheetAct::new("recCancel", t(cx, "devices.rec.cancel"), ButtonKind::Ghost));
            v.push(SheetAct::new("recStop", t(cx, "devices.capture.recStop"), ButtonKind::Danger).icon(Icon::Stop));
        } else {
            v.push(SheetAct::new("recStart", t(cx, "devices.capture.recStart"), ButtonKind::Secondary));
        }
        if self.token.is_some() {
            v.push(SheetAct::new("recDiscard", t(cx, "devices.rec.discard"), ButtonKind::Ghost).icon(Icon::Trash));
            v.push(SheetAct::new("recSave", t(cx, "devices.capture.recSave"), ButtonKind::Secondary).icon(Icon::Download));
        }
        v.push(SheetAct::new("shot", t(cx, "devices.capture.shot"), ButtonKind::Primary).icon(Icon::Device));
        v
    }
    fn act(&mut self, act: &str, row: Option<&str>, _: &[String], _: &str, _: &App) -> Step {
        let shot = row.and_then(|r| r.parse::<usize>().ok()).and_then(|i| self.shots.get(i)).map(|p| p.to_string_lossy().into_owned());
        match act {
            "shot" => Step::Call { channel: "ccm:dev-screencap", args: vec![json!(self.serial)] },
            "dump" => Step::Call { channel: "ccm:dev-uidump", args: vec![json!(self.serial)] },
            "recStart" => {
                self.starting = true;
                match &self.token {
                    Some(tk) => Step::Call { channel: "ccm:dev-rec-discard", args: vec![json!(tk)] },
                    None => Step::Call { channel: "ccm:dev-rec-start", args: vec![json!(self.serial)] },
                }
            }
            "recCancel" => Step::Call { channel: "ccm:dev-rec-cancel", args: vec![json!(self.serial)] },
            "recDiscard" => self.token.clone().map_or(Step::Nothing, |tk| Step::Call { channel: "ccm:dev-rec-discard", args: vec![json!(tk)] }),
            "recStop" => Step::Call { channel: "ccm:dev-rec-stop", args: vec![json!(self.serial)] },
            "recSave" => {
                self.token.clone().map_or(Step::Nothing, |tk| Step::Call { channel: "ccm:dev-rec-save", args: vec![json!(tk), json!(format!("{}-recording", self.name))] })
            }
            "copy" => shot.map_or(Step::Nothing, |p| Step::Call { channel: "ccm:clipboard-image-file", args: vec![json!(p)] }),
            "agent" => shot.map_or(Step::Nothing, Step::Fill),
            _ => Step::Nothing,
        }
    }
    fn replied(&mut self, act: &str, reply: &Reply, cx: &App) -> Step {
        if act == "copy" {
            return Step::Note(t(cx, if matches!(reply, Ok(Value::Bool(true))) { "devices.capture.copied" } else { "devices.capture.copyFailed" }));
        }
        if let Ok(Value::Bool(_)) = reply {
            if act == "recStart" {
                self.token = None;
                return Step::Call { channel: "ccm:dev-rec-start", args: vec![json!(self.serial)] };
            }
            if act == "recDiscard" {
                self.token = None;
                return Step::Note(t(cx, "devices.rec.discarded"));
            }
        }
        if act == "recStart" {
            self.starting = false;
        }
        if let Some(s) = fail_note(reply, cx) {
            if act == "recStop" || act == "recCancel" {
                self.recording = false;
            }
            return s;
        }
        let v = reply.as_ref().cloned().unwrap_or_default();
        match act {
            "shot" => match str_of(&v, "png").and_then(|b| self.save_png(b)) {
                Some(_) => {
                    self.tab = "shots";
                    Step::Note(t(cx, "devices.capture.saved"))
                }
                None => Step::Note(t(cx, "devices.capture.badImage")),
            },
            "dump" => {
                self.nodes = parse_nodes(&v);
                self.tab = "tree";
                Step::Note(t_args(cx, "devices.capture.nodes", &[("count", list_of(&v, "nodes").len().to_string())]))
            }
            "recStart" => {
                self.recording = true;
                Step::Note(t_args(cx, "devices.capture.recLimit", &[("secs", format!("{:.0}", num_of(&v, "limitMs").unwrap_or(0.0) / 1000.0))]))
            }
            "recStop" => {
                self.recording = false;
                self.token = str_of(&v, "token").map(str::to_owned);
                Step::Note(t_args(cx, "devices.capture.recDone", &[("secs", format!("{:.1}", num_of(&v, "durationMs").unwrap_or(0.0) / 1000.0))]))
            }
            "recCancel" => {
                self.recording = false;
                Step::Note(t(cx, "devices.rec.cancelled"))
            }
            "recSave" => {
                self.token = None;
                Step::Note(t_args(cx, "devices.capture.recSaved", &[("name", str_of(&v, "name").unwrap_or("").to_owned())]))
            }
            _ => Step::Nothing,
        }
    }
    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        (t(cx, "devices.capture.emptyTitle"), t(cx, "devices.capture.emptyBody"))
    }
}

pub fn release_capture(view: &gpui::Entity<SheetView<CaptureSheet>>, cx: &mut App) {
    view.update(cx, |_, cx| {
        cx.on_release(|this, cx| {
            let s = this.model();
            let mut calls = Vec::new();
            if s.recording || s.starting {
                calls.push(("ccm:dev-rec-cancel", json!(s.serial)));
            }
            if let Some(tk) = &s.token {
                calls.push(("ccm:dev-rec-discard", json!(tk)));
            }
            let hub = channels::hub(cx);
            cx.background_executor()
                .spawn(async move {
                    for (ch, arg) in calls {
                        let _ = hub.call(ch, &[arg]);
                    }
                })
                .detach();
        })
        .detach();
    });
}

pub const FONT_STEPS: [f64; 4] = [0.85, 1.0, 1.3, 1.5];

pub struct UiTestSheet {
    pub serial: String,
    pub name: String,
    pub pkg: String,
    pub state: Value,
}

impl UiTestSheet {
    pub fn new(serial: String, name: String, pkg: String) -> UiTestSheet {
        UiTestSheet { serial, name, pkg, state: Value::Null }
    }

    fn set(&self, change: Value) -> Step {
        Step::Call { channel: "ccm:dev-ui-set", args: vec![json!(self.serial), change, json!(self.pkg)] }
    }
}

impl SheetModel for UiTestSheet {
    fn id(&self) -> &'static str {
        "uitest"
    }
    fn icon(&self) -> Icon {
        Icon::Theme
    }
    fn title(&self, cx: &App) -> SharedString {
        t_args(cx, "devices.uitest.title", &[("name", self.name.clone())])
    }
    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        Some(("ccm:dev-ui-read", vec![json!(self.serial), json!(self.pkg)]))
    }
    fn parse(&mut self, v: &Value) -> bool {
        self.state = if bool_of(v, "ok") { v["state"].clone() } else { Value::Null };
        false
    }
    fn hint(&self, cx: &App) -> Option<SharedString> {
        let changed = list_of(&self.state, "changed").len();
        Some(t_args(cx, "devices.uitest.hint", &[("count", changed.to_string())]))
    }
    fn rows(&self, cx: &App) -> Vec<SheetRow> {
        if self.state.is_null() {
            return Vec::new();
        }
        let night = str_of(&self.state, "night").unwrap_or("");
        let font = num_of(&self.state, "fontScale").unwrap_or(1.0);
        let anim_off = bool_of(&self.state, "animationsOff");
        let on = |b: bool| if b { (Status::Working, t(cx, "devices.uitest.on")) } else { (Status::Idle, t(cx, "devices.uitest.off")) };
        let mut font_acts: Vec<SheetAct> = FONT_STEPS
            .iter()
            .enumerate()
            .map(|(i, f)| SheetAct::new(["font0", "font1", "font2", "font3"][i], SharedString::from(format!("{f}x")), ButtonKind::Ghost).enabled((font - f).abs() > 0.01))
            .collect();
        font_acts.truncate(4);
        vec![
            SheetRow {
                id: "night".into(),
                title: t(cx, "devices.uitest.dark").to_string(),
                status: Some(on(night == "yes")),
                actions: vec![SheetAct::new("night", t(cx, if night == "yes" { "devices.uitest.turnOff" } else { "devices.uitest.turnOn" }), ButtonKind::Secondary)],
                ..Default::default()
            },
            SheetRow { id: "font".into(), title: t(cx, "devices.uitest.font").to_string(), meta: Some(format!("{font}x")), actions: font_acts, ..Default::default() },
            SheetRow {
                id: "anim".into(),
                title: t(cx, "devices.uitest.anim").to_string(),
                status: Some(on(!anim_off)),
                actions: vec![SheetAct::new("anim", t(cx, if anim_off { "devices.uitest.turnOn" } else { "devices.uitest.turnOff" }), ButtonKind::Secondary)],
                ..Default::default()
            },
            SheetRow {
                id: "density".into(),
                title: t(cx, "devices.uitest.density").to_string(),
                meta: num_of(&self.state["density"], "override").map(|d| format!("{d:.0} dpi")),
                actions: vec![SheetAct::new("densityReset", t(cx, "devices.uitest.reset"), ButtonKind::Ghost)],
                ..Default::default()
            },
        ]
    }
    fn foot(&self, _: &[String], _: &str, cx: &App) -> Vec<SheetAct> {
        vec![SheetAct::new("restore", t(cx, "devices.uitest.restore"), ButtonKind::Primary).icon(Icon::Undo).enabled(!list_of(&self.state, "changed").is_empty())]
    }
    fn act(&mut self, act: &str, _: Option<&str>, _: &[String], _: &str, _: &App) -> Step {
        let night = str_of(&self.state, "night") == Some("yes");
        match act {
            "night" => self.set(json!({ "key": "night", "value": if night { "no" } else { "yes" } })),
            "anim" => self.set(json!({ "key": "animations", "off": !bool_of(&self.state, "animationsOff") })),
            "densityReset" => self.set(json!({ "key": "density", "value": null })),
            "restore" => Step::Call { channel: "ccm:dev-ui-restore", args: vec![json!(self.serial), json!(self.pkg)] },
            a if a.starts_with("font") => {
                a[4..].parse::<usize>().ok().and_then(|i| FONT_STEPS.get(i)).map_or(Step::Nothing, |f| self.set(json!({ "key": "fontScale", "value": f })))
            }
            _ => Step::Nothing,
        }
    }
    fn replied(&mut self, _: &str, reply: &Reply, cx: &App) -> Step {
        if let Some(s) = fail_note(reply, cx) {
            return s;
        }
        if let Ok(v) = reply {
            self.state = v["state"].clone();
        }
        Step::Note(t(cx, "devices.uitest.applied"))
    }
    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        (t(cx, "devices.uitest.emptyTitle"), t(cx, "devices.uitest.emptyBody"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screenshot_saves_png_and_nodes_parse() {
        let dir = std::env::temp_dir().join(format!("orrery-cap-{}", std::process::id()));
        let mut s = CaptureSheet::new("emu:5554".into(), "Pixel".into(), dir.clone());
        let p = s.save_png("iVBORw0KGgo=").unwrap();
        assert!(p.file_name().unwrap().to_string_lossy().starts_with("emu_5554-"));
        assert_eq!(std::fs::read(&p).unwrap()[..4], [0x89, b'P', b'N', b'G']);
        let n = parse_nodes(&json!({ "nodes": [{ "depth": 1, "cls": "android.widget.Button", "text": "OK", "clickable": true }, { "depth": 2, "cls": "android.view.View" }] }));
        assert_eq!(n, vec![(1, "Button OK".to_owned())]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
