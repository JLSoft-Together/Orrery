use crate::ui::i18n::{base_args, t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{ButtonKind, SheetAct, SheetModel, SheetRow, Step, confirm};
use crate::vm::channels::{Channels, Reply, bool_of, str_of};
use crate::vm::png_file::write_png;
use crate::vm::run_dto::{self as rd, RunDevice};
use crate::vm::status::Status;
use gpui::{App, SharedString};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

pub const SHOTS_MAX: usize = 3;
pub const SETTLE: Duration = Duration::from_secs(2);
const FONT_LARGE: f64 = 1.3;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ShotVariant {
    #[default]
    Current,
    Light,
    Dark,
    Font,
}

impl ShotVariant {
    const ALL: [ShotVariant; 4] = [ShotVariant::Current, ShotVariant::Light, ShotVariant::Dark, ShotVariant::Font];

    pub fn id(self) -> &'static str {
        match self {
            ShotVariant::Current => "current",
            ShotVariant::Light => "light",
            ShotVariant::Dark => "dark",
            ShotVariant::Font => "font",
        }
    }

    fn key(self) -> &'static str {
        match self {
            ShotVariant::Current => "run.shots.current",
            ShotVariant::Light => "run.shots.light",
            ShotVariant::Dark => "run.shots.dark",
            ShotVariant::Font => "run.shots.font",
        }
    }

    fn apply_args(self, serial: &str) -> Option<Value> {
        match self {
            ShotVariant::Current => None,
            ShotVariant::Light => Some(json!({ "op": "apply", "id": serial, "night": false })),
            ShotVariant::Dark => Some(json!({ "op": "apply", "id": serial, "night": true })),
            ShotVariant::Font => Some(json!({ "op": "apply", "id": serial, "fontScale": FONT_LARGE })),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Apply,
    Settle,
    Shoot,
    Restore,
}

#[derive(Clone, Debug)]
struct Batch {
    ids: Vec<String>,
    at: usize,
    phase: Phase,
    variant: ShotVariant,
}

impl Batch {
    fn first(variant: ShotVariant) -> Phase {
        if variant == ShotVariant::Current { Phase::Shoot } else { Phase::Apply }
    }

    fn serial(&self) -> &str {
        &self.ids[self.at]
    }

    fn step(&self) -> Step {
        let serial = self.serial();
        match self.phase {
            Phase::Apply => self.variant.apply_args(serial).map_or(Step::Nothing, |a| Step::Call { channel: "ccm:dev-variant", args: vec![a] }),
            Phase::Settle => Step::Delay { tag: "settle", wait: SETTLE },
            Phase::Shoot => Step::Call { channel: "ccm:dev-screencap", args: vec![json!(serial)] },
            Phase::Restore => Step::Call { channel: "ccm:dev-variant", args: vec![restore_args(serial)] },
        }
    }
}

struct Guarded {
    inner: Arc<dyn Channels>,
    closed: Arc<AtomicBool>,
}

fn restore_args(serial: &str) -> Value {
    json!({ "op": "restore", "id": serial })
}

impl Channels for Guarded {
    fn call(&self, channel: &str, args: &[Value]) -> Reply {
        let serial = args.first().filter(|a| channel == "ccm:dev-variant" && a["op"] == "apply").and_then(|a| a["id"].as_str());
        let Some(serial) = serial else { return self.inner.call(channel, args) };
        if self.closed.load(Ordering::SeqCst) {
            return Ok(json!({ "ok": false, "error": "cancelled" }));
        }
        let reply = self.inner.call(channel, args);
        if self.closed.load(Ordering::SeqCst) {
            let _ = self.inner.call(channel, &[restore_args(serial)]);
        }
        reply
    }
}

fn changed_nothing(v: &Value) -> bool {
    match str_of(v, "error") {
        Some("adb-missing" | "not-connected" | "read-failed" | "save-failed" | "denied" | "invalid") => true,
        Some("apply-failed") => str_of(v, "detail") == Some("restored"),
        _ => false,
    }
}

fn error_text(code: &str, cx: &App) -> String {
    match code {
        "read-failed" | "save-failed" | "apply-failed" | "restore-failed" | "corrupt" => t(cx, &format!("run.shots.err.{code}")).to_string(),
        "adb-missing" | "capture-failed" | "denied" | "invalid" | "not-connected" | "secure" | "timeout" | "unsupported" => base_args(cx, &format!("devices.error.{code}"), &[]).to_string(),
        _ => t(cx, "run.shots.err.unknown").to_string(),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Shot {
    Done(PathBuf),
    Failed(String),
}

pub struct ShotsSheet {
    pub devices: Vec<RunDevice>,
    pub shots: BTreeMap<String, Shot>,
    pub stuck: Vec<String>,
    pub variant: ShotVariant,
    dir: PathBuf,
    hub: Arc<dyn Channels>,
    plan: Vec<String>,
    batch: Option<Batch>,
    shown: Option<String>,
    closed: Arc<AtomicBool>,
    agent: bool,
}

impl ShotsSheet {
    pub fn new(hub: Arc<dyn Channels>, dir: PathBuf, agent: bool) -> ShotsSheet {
        ShotsSheet { devices: Vec::new(), shots: BTreeMap::new(), stuck: Vec::new(), variant: ShotVariant::Current, dir, hub, plan: Vec::new(), batch: None, shown: None, closed: Arc::default(), agent }
    }

    pub fn running(&self) -> bool {
        self.batch.is_some()
    }

    fn name_of(&self, serial: &str) -> String {
        self.devices.iter().find(|d| d.id == serial).map_or_else(|| serial.to_owned(), |d| d.name.clone())
    }

    fn start(&mut self) -> Step {
        if self.plan.is_empty() {
            return Step::Nothing;
        }
        self.shots.clear();
        self.stuck.clear();
        self.shown = None;
        let batch = Batch { ids: std::mem::take(&mut self.plan), at: 0, phase: Batch::first(self.variant), variant: self.variant };
        let step = batch.step();
        self.batch = Some(batch);
        step
    }

    fn advance(&mut self, reply: &Reply, cx: &App) -> Step {
        let Some(mut batch) = self.batch.take() else { return Step::Nothing };
        let serial = batch.serial().to_owned();
        let error = match reply {
            Ok(v) if batch.phase == Phase::Settle || bool_of(v, "ok") => None,
            Ok(v) => Some(error_text(str_of(v, "error").unwrap_or(""), cx)),
            Err(e) => Some(t_args(cx, e.key(), &[("detail", e.detail())]).to_string()),
        };
        let next = match batch.phase {
            Phase::Apply => match error {
                None => Some(Phase::Settle),
                Some(e) => {
                    self.shots.insert(serial.clone(), Shot::Failed(e));
                    (!reply.as_ref().is_ok_and(changed_nothing)).then_some(Phase::Restore)
                }
            },
            Phase::Settle => Some(Phase::Shoot),
            Phase::Shoot => {
                let shot = match (error, reply) {
                    (Some(e), _) => Shot::Failed(e),
                    (None, Ok(v)) => str_of(v, "png")
                        .and_then(|b| write_png(&self.dir, &serial, b))
                        .map_or_else(|| Shot::Failed(t(cx, "run.shots.badImage").to_string()), Shot::Done),
                    (None, Err(_)) => Shot::Failed(String::new()),
                };
                self.shots.insert(serial.clone(), shot);
                (batch.variant != ShotVariant::Current).then_some(Phase::Restore)
            }
            Phase::Restore => {
                if error.is_some() {
                    self.stuck.push(serial.clone());
                }
                None
            }
        };
        match next {
            Some(phase) => batch.phase = phase,
            None => {
                batch.at += 1;
                batch.phase = Batch::first(batch.variant);
            }
        }
        if batch.at >= batch.ids.len() {
            return self.finish(batch.ids.len(), cx);
        }
        let step = batch.step();
        self.batch = Some(batch);
        step
    }

    fn finish(&self, total: usize, cx: &App) -> Step {
        if !self.stuck.is_empty() {
            let names = self.stuck.iter().map(|s| self.name_of(s)).collect::<Vec<_>>().join(", ");
            return Step::Note(t_args(cx, "run.shots.restoreNote", &[("names", names)]));
        }
        let done = self.shots.values().filter(|s| matches!(s, Shot::Done(_))).count();
        Step::Note(t_args(cx, "run.shots.summary", &[("done", done.to_string()), ("total", total.to_string())]))
    }

    fn status_of(&self, serial: &str, cx: &App) -> Option<(Status, SharedString)> {
        if self.stuck.iter().any(|s| s == serial) {
            return Some((Status::Error, t(cx, "run.shots.restoreFailed")));
        }
        if let Some(b) = &self.batch
            && let Some(i) = b.ids.iter().position(|s| s == serial)
            && i >= b.at
        {
            return Some(if i == b.at { (Status::Working, t(cx, "run.shots.busy")) } else { (Status::Idle, t(cx, "run.shots.waiting")) });
        }
        self.shots.get(serial).map(|s| match s {
            Shot::Done(_) => (Status::Done, t(cx, "run.shots.done")),
            Shot::Failed(_) => (Status::Error, t(cx, "run.shots.failed")),
        })
    }

    fn path_of(&self, serial: &str) -> Option<String> {
        match self.shots.get(serial) {
            Some(Shot::Done(p)) => Some(p.to_string_lossy().into_owned()),
            _ => None,
        }
    }
}

impl Drop for ShotsSheet {
    fn drop(&mut self) {
        self.closed.store(true, Ordering::SeqCst);
        let Some(batch) = self.batch.take().filter(|b| b.variant != ShotVariant::Current) else { return };
        let (hub, serial) = (self.hub.clone(), batch.serial().to_owned());
        std::thread::spawn(move || {
            let _ = hub.call("ccm:dev-variant", &[restore_args(&serial)]);
        });
    }
}

impl SheetModel for ShotsSheet {
    fn id(&self) -> &'static str {
        "runshots"
    }
    fn icon(&self) -> Icon {
        Icon::Device
    }
    fn title(&self, cx: &App) -> SharedString {
        t(cx, "run.shots.title")
    }
    fn wide(&self) -> bool {
        true
    }
    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        Some(("ccm:run-devices", Vec::new()))
    }
    fn parse(&mut self, v: &Value) -> bool {
        self.devices = rd::parse_run_devices(v).into_iter().filter(|d| d.platform == "android" && d.state == "ready").collect();
        false
    }
    fn wrap_hub(&self, hub: Arc<dyn Channels>) -> Arc<dyn Channels> {
        Arc::new(Guarded { inner: hub, closed: self.closed.clone() })
    }
    fn tab_keeps_selection(&self) -> bool {
        true
    }
    fn preselect(&self) -> Vec<String> {
        self.devices.iter().take(SHOTS_MAX).map(|d| d.id.clone()).collect()
    }
    fn tabs(&self, cx: &App) -> Vec<(&'static str, SharedString)> {
        ShotVariant::ALL.iter().filter(|v| self.batch.is_none() || **v == self.variant).map(|v| (v.id(), t(cx, v.key()))).collect()
    }
    fn tab(&self) -> &'static str {
        self.variant.id()
    }
    fn set_tab(&mut self, tab: &'static str) {
        if self.batch.is_none() {
            self.variant = ShotVariant::ALL.into_iter().find(|v| v.id() == tab).unwrap_or_default();
        }
    }
    fn hint(&self, cx: &App) -> Option<SharedString> {
        let hint = t_args(cx, "run.shots.hint", &[("max", SHOTS_MAX.to_string())]);
        Some(if self.agent { hint } else { SharedString::from(format!("{hint} {}", t(cx, "run.shots.noAgent"))) })
    }
    fn image(&self) -> Option<PathBuf> {
        let done = |s: &Shot| match s {
            Shot::Done(p) => Some(p.clone()),
            Shot::Failed(_) => None,
        };
        self.shown.as_ref().and_then(|s| self.shots.get(s)).and_then(done).or_else(|| self.shots.values().find_map(done))
    }
    fn rows(&self, cx: &App) -> Vec<SheetRow> {
        self.devices
            .iter()
            .map(|d| {
                let failed = match self.shots.get(&d.id) {
                    Some(Shot::Failed(e)) => Some(e.clone()),
                    _ => None,
                };
                let actions = self.path_of(&d.id).map_or_else(Vec::new, |_| {
                    vec![
                        SheetAct::new("view", t(cx, "run.shots.view"), ButtonKind::Ghost),
                        SheetAct::new("copy", t(cx, "devices.capture.copy"), ButtonKind::Ghost).icon(Icon::Copy),
                        SheetAct::new("agent", t(cx, "devices.capture.agent"), ButtonKind::Secondary).icon(Icon::Send).enabled(self.agent),
                    ]
                });
                SheetRow {
                    id: d.id.clone(),
                    title: d.name.clone(),
                    wrap: failed.is_some(),
                    detail: failed.or_else(|| self.path_of(&d.id)).or_else(|| Some(d.id.clone())),
                    status: self.status_of(&d.id, cx),
                    selectable: true,
                    actions,
                    ..Default::default()
                }
            })
            .collect()
    }
    fn foot(&self, sel: &[String], _: &str, cx: &App) -> Vec<SheetAct> {
        let ready = self.batch.is_none() && (1..=SHOTS_MAX).contains(&sel.len());
        vec![
            SheetAct::new("reload", t(cx, "run.shots.reload"), ButtonKind::Ghost).icon(Icon::Refresh).enabled(self.batch.is_none()),
            SheetAct::new("capture", t(cx, "run.shots.capture"), ButtonKind::Primary).icon(Icon::Device).enabled(ready),
        ]
    }
    fn act(&mut self, act: &str, row: Option<&str>, sel: &[String], _: &str, cx: &App) -> Step {
        match act {
            "reload" if self.batch.is_none() => Step::Reload,
            "capture" if self.batch.is_none() => {
                if !(1..=SHOTS_MAX).contains(&sel.len()) {
                    return Step::Note(t_args(cx, "run.shots.pick", &[("max", SHOTS_MAX.to_string())]));
                }
                self.plan = sel.to_vec();
                if self.variant == ShotVariant::Current {
                    return self.start();
                }
                confirm(
                    t_args(cx, "run.shots.confirmTitle", &[("count", sel.len().to_string())]),
                    t_args(cx, "run.shots.confirmBody", &[("variant", t(cx, self.variant.key()).to_string())]),
                    t(cx, "run.shots.capture"),
                    t(cx, "set.cancel"),
                    Step::Delay { tag: "go", wait: Duration::ZERO },
                )
            }
            "view" => {
                self.shown = row.map(str::to_owned);
                Step::Nothing
            }
            "copy" => row.and_then(|r| self.path_of(r)).map_or(Step::Nothing, |p| Step::Call { channel: "ccm:clipboard-image-file", args: vec![json!(p)] }),
            "agent" if self.agent => row.and_then(|r| self.path_of(r)).map_or(Step::Nothing, Step::Fill),
            _ => Step::Nothing,
        }
    }
    fn replied(&mut self, act: &str, reply: &Reply, cx: &App) -> Step {
        match act {
            "go" if self.batch.is_none() => self.start(),
            "copy" => Step::Note(t(cx, if matches!(reply, Ok(Value::Bool(true))) { "devices.capture.copied" } else { "devices.capture.copyFailed" })),
            _ => self.advance(reply, cx),
        }
    }
    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        (t(cx, "run.shots.emptyTitle"), t(cx, "run.shots.emptyBody"))
    }
}
