use super::apk::{self, ApkInfo, ApkNote};
use crate::vm::channels::{self, ChannelEvent, Load};
use crate::vm::run_crash::{CrashGroup, crash_blocks, group_crashes};
use crate::vm::run_dto::{self as rd, RunConfig, RunDetectResult, RunDevice, RunEvent, RunHistoryEntry, RunLogLine};
use crate::vm::run_log::RunTracker;
use gpui::{Context, EventEmitter, Subscription};
use std::collections::VecDeque;

pub const LOG_CAP: usize = 5000;

#[derive(Clone, Debug, PartialEq)]
pub enum RunUiEvent {
    FillAgent(String),
    Release,
    Emulators,
    Clean,
    Tool(RunTool, String, Option<String>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunTool {
    Config,
    Env,
    I18n,
    Layout,
    Drawable,
    Flutter,
    History,
    Toolchain,
    Scripts,
    Libs,
    ReleaseCheck,
    Shots,
    Import,
    BuildCheck,
    ApkCompare,
}

pub struct RunView {
    pub(super) root: Option<String>,
    pub(super) detect: Load<Option<RunDetectResult>>,
    pub(super) configs: Load<Vec<RunConfig>>,
    pub(super) devices: Load<Vec<RunDevice>>,
    pub(super) history: Load<Vec<RunHistoryEntry>>,
    pub(super) config: Option<String>,
    pub(super) device: Option<String>,
    pub(super) tracker: RunTracker,
    pub(super) log: VecDeque<RunLogLine>,
    pub(super) crashes: Vec<CrashGroup>,
    pub(super) tab: RunTab,
    pub(super) error: Option<String>,
    pub(super) apk: Option<ApkInfo>,
    pub(super) apk_note: Option<ApkNote>,
    pub(super) apk_busy: bool,
    _subs: Vec<Subscription>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunTab {
    Log,
    Crash,
    History,
}

impl EventEmitter<RunUiEvent> for RunView {}

pub fn crash_prompt(g: &CrashGroup, lines: &[String]) -> String {
    let mut s = format!("App crashed ({:?}, {}x): {} {}\n", g.kind, g.count, g.exception, g.message);
    for l in lines.iter().take(30) {
        s.push_str(l);
        s.push('\n');
    }
    s.push_str("Find the cause and fix it.");
    s
}

fn arr(v: serde_json::Value) -> Vec<serde_json::Value> {
    v.as_array().cloned().unwrap_or_default()
}

impl RunView {
    pub fn new(root: Option<String>, cx: &mut Context<Self>) -> RunView {
        let mut subs = Vec::new();
        if let Some(bus) = channels::bus(cx) {
            subs.push(cx.subscribe(&bus, |this, _, ev: &ChannelEvent, cx| this.on_event(ev, cx)));
        }
        let mut v = RunView {
            root: None,
            detect: Load::Idle,
            configs: Load::Idle,
            devices: Load::Idle,
            history: Load::Idle,
            config: None,
            device: None,
            tracker: RunTracker::default(),
            log: VecDeque::new(),
            crashes: Vec::new(),
            tab: RunTab::Log,
            error: None,
            apk: None,
            apk_note: None,
            apk_busy: false,
            _subs: subs,
        };
        v.set_root(root, cx);
        v
    }

    pub fn root(&self) -> Option<&str> {
        self.root.as_deref()
    }

    pub fn set_root(&mut self, root: Option<String>, cx: &mut Context<Self>) {
        if root.is_none() || root == self.root {
            return;
        }
        self.root = root;
        self.redetect(cx);
    }

    pub fn redetect(&mut self, cx: &mut Context<Self>) {
        let Some(root) = self.root.clone() else { return };
        self.detect = Load::Loading;
        self.configs = Load::Loading;
        self.devices = Load::Loading;
        channels::request(cx, "ccm:run-detect", arr(rd::run_root_args(&root)), |this, r, cx| {
            this.detect = Load::from_reply(r, rd::parse_run_detect);
            cx.notify();
        });
        channels::request(cx, "ccm:run-configs", arr(rd::run_root_args(&root)), |this, r, cx| {
            this.configs = Load::from_reply(r, rd::parse_run_configs);
            if this.config.is_none() {
                this.config = this.configs.ready().and_then(|c| c.first()).map(|c| c.id.clone());
            }
            cx.notify();
        });
        self.refresh_devices(cx);
        cx.notify();
    }

    pub fn refresh_devices(&mut self, cx: &mut Context<Self>) {
        channels::request(cx, "ccm:run-devices", Vec::new(), |this, r, cx| {
            this.devices = Load::from_reply(r, rd::parse_run_devices);
            if this.device.is_none() {
                this.device = this.devices.ready().and_then(|d| d.first()).map(|d| d.id.clone());
            }
            cx.notify();
        });
    }

    pub fn load_history(&mut self, cx: &mut Context<Self>) {
        let Some(root) = self.root.clone() else { return };
        self.history = Load::Loading;
        channels::request(cx, "ccm:run-history-list", arr(rd::run_root_args(&root)), |this, r, cx| {
            this.history = Load::from_reply(r, rd::parse_run_history_list);
            cx.notify();
        });
    }

    pub fn open_tool(&mut self, tool: RunTool, cx: &mut Context<Self>) {
        if let Some(root) = self.root.clone() {
            let arg = match tool {
                RunTool::Toolchain | RunTool::Libs => Some(self.kind_hint().to_owned()),
                RunTool::BuildCheck | RunTool::ApkCompare => self.apk.as_ref().map(|a| a.path.clone()),
                _ => self.config.clone(),
            };
            cx.emit(RunUiEvent::Tool(tool, root, arg));
        }
    }

    pub fn apk(&self) -> Option<&ApkInfo> {
        self.apk.as_ref()
    }

    pub fn apk_note(&self) -> Option<&ApkNote> {
        self.apk_note.as_ref()
    }

    pub fn kind_hint(&self) -> &'static str {
        let by_config = self.config.as_deref().and_then(|id| self.configs.ready()?.iter().find(|c| c.id == id)).map(|c| c.config_type.as_str());
        let by_detect = self.detect.ready().and_then(|d| d.as_ref()).and_then(|d| d.projects.first()).map(|p| p.kind.as_str());
        if by_config.or(by_detect) == Some("android") { "android" } else { "flutter" }
    }

    pub fn offer_apk(&mut self, cx: &mut Context<Self>) {
        let Some(apk) = self.apk.clone() else { return };
        if self.apk_busy {
            return;
        }
        self.apk_busy = true;
        self.apk_note = None;
        channels::request(cx, "ccm:remote-offer-apk", apk::offer_args(&apk.session_id), |this, r, cx| {
            this.apk_busy = false;
            this.apk_note = Some(apk::parse_offer(&r));
            cx.notify();
        });
        cx.notify();
    }

    pub fn crash_count(&self) -> usize {
        self.crashes.len()
    }

    pub fn session_id(&self) -> Option<String> {
        self.tracker.current().filter(|s| rd::RunState::parse(&s.state).is_some_and(|st| st.is_live())).map(|s| s.id.clone())
    }

    pub fn start(&mut self, cx: &mut Context<Self>) {
        let (Some(root), Some(cfg)) = (self.root.clone(), self.config.clone()) else { return };
        self.error = None;
        self.log.clear();
        self.crashes.clear();
        let args = arr(rd::run_start_args(&root, &cfg, self.device.as_deref()));
        channels::request(cx, "ccm:run-start", args, |this, r, cx| {
            match r {
                Ok(v) => {
                    if let Err(issue) = rd::parse_run_result(&v) {
                        this.error = Some(match issue.detail {
                            Some(d) => format!("{}: {d}", issue.code),
                            None => issue.code,
                        });
                    }
                }
                Err(e) => this.error = Some(e.detail()),
            }
            cx.notify();
        });
        cx.notify();
    }

    pub fn stop(&mut self, cx: &mut Context<Self>) {
        if let Some(id) = self.session_id() {
            channels::request(cx, "ccm:run-stop", arr(rd::run_stop_args(&id)), |_, _, _| {});
        }
    }

    pub fn reload(&mut self, full: bool, cx: &mut Context<Self>) {
        if let Some(id) = self.session_id() {
            channels::request(cx, "ccm:run-reload", arr(rd::run_reload_args(&id, full)), |_, _, _| {});
        }
    }

    pub fn push_lines(&mut self, lines: Vec<RunLogLine>, cx: &mut Context<Self>) {
        self.log.extend(lines);
        let over = self.log.len().saturating_sub(LOG_CAP);
        self.log.drain(..over);
        let all: Vec<RunLogLine> = self.log.iter().cloned().collect();
        self.crashes = group_crashes(&crash_blocks(&all));
        cx.notify();
    }

    pub fn crash_lines(&self, g: &CrashGroup) -> Vec<String> {
        self.log.iter().skip(g.last_index).take(30).map(|l| l.text.clone()).collect()
    }

    pub fn fill_crash(&mut self, ix: usize, cx: &mut Context<Self>) {
        if let Some(g) = self.crashes.get(ix) {
            let text = crash_prompt(g, &self.crash_lines(g));
            cx.emit(RunUiEvent::FillAgent(text));
        }
    }

    pub fn on_event(&mut self, ev: &ChannelEvent, cx: &mut Context<Self>) {
        if ev.name != "ccm:run-event" {
            return;
        }
        if let Some(found) = apk::parse_session_apk(&ev.payload) {
            let same = self.apk.as_ref().map(|a| a.session_id.as_str()) == ev.payload["session"]["id"].as_str();
            if found.is_some() || same {
                if found.as_ref().map(|a| &a.session_id) != self.apk.as_ref().map(|a| &a.session_id) {
                    self.apk_note = None;
                }
                self.apk = found;
            }
        }
        let Some(e) = rd::parse_run_event(&ev.payload) else { return };
        match &e {
            RunEvent::Log { session_id, lines } if Some(session_id) == self.tracker.current().map(|s| &s.id) || self.tracker.current().is_none() => {
                self.push_lines(lines.clone(), cx);
            }
            RunEvent::Error { error, .. } => self.error = Some(error.message.clone()),
            RunEvent::Devices(d) => self.devices = Load::Ready(d.clone()),
            RunEvent::Configs { root, configs } if Some(root) == self.root.as_ref() => self.configs = Load::Ready(configs.clone()),
            _ => {}
        }
        self.tracker.apply(&e);
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::run_crash::CrashKind;

    #[test]
    fn crash_prompt_carries_the_trace_and_never_more_than_30_lines() {
        let g = CrashGroup {
            key: "k".into(),
            kind: CrashKind::Crash,
            exception: "java.lang.NPE".into(),
            message: "boom".into(),
            count: 2,
            first_index: 0,
            last_index: 0,
            first_at: 0.0,
            last_at: 0.0,
        };
        let lines: Vec<String> = (0..50).map(|i| format!("at f{i}")).collect();
        let p = crash_prompt(&g, &lines);
        assert!(p.starts_with("App crashed (Crash, 2x): java.lang.NPE boom"));
        assert_eq!(p.lines().filter(|l| l.starts_with("at f")).count(), 30);
        assert!(!p.ends_with('\n'));
    }
}
