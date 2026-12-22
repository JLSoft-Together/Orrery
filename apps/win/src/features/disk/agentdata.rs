use super::common::Note;
use crate::ui::i18n::{t, t_args};
use crate::ui::kit::Dismiss;
use crate::vm::channels::{self, ChannelEvent, Load, Reply, bool_of, num_of, str_of};
use crate::vm::disk_agent::{self as ad, Op, Progress, Root, State};
use crate::vm::disk_fmt::format_size;
use gpui::{App, Context, EventEmitter, FocusHandle, Focusable, Point, ScrollHandle, Subscription};
use serde_json::{Value, json};
use std::collections::BTreeSet;

pub struct AgentDataView {
    pub(super) state: Load<State>,
    pub(super) roots: Load<Vec<Root>>,
    pub(super) picked: BTreeSet<(String, String)>,
    pub(super) age: u32,
    pub(super) strip_days: u32,
    pub(super) running: Option<Op>,
    pub(super) stopping: bool,
    pub(super) progress: Option<Progress>,
    pub(super) note: Option<Note>,
    pub(super) focus: FocusHandle,
    pub(super) scroll: ScrollHandle,
    state_gen: u64,
    _subs: Vec<Subscription>,
}

impl EventEmitter<Dismiss> for AgentDataView {}

impl Focusable for AgentDataView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl AgentDataView {
    pub fn new(cx: &mut Context<Self>) -> AgentDataView {
        let mut subs = Vec::new();
        if let Some(bus) = channels::bus(cx) {
            subs.push(cx.subscribe(&bus, |this: &mut AgentDataView, _, ev: &ChannelEvent, cx| this.on_event(ev, cx)));
        }
        let mut v = AgentDataView {
            state: Load::Idle,
            roots: Load::Idle,
            picked: BTreeSet::new(),
            age: 30,
            strip_days: 30,
            running: None,
            stopping: false,
            progress: None,
            note: None,
            focus: cx.focus_handle(),
            scroll: ScrollHandle::new(),
            state_gen: 0,
            _subs: subs,
        };
        v.load(cx);
        v.scan(cx);
        v
    }

    pub fn state(&self) -> Option<&State> {
        self.state.ready()
    }

    pub fn roots(&self) -> Option<&Vec<Root>> {
        self.roots.ready()
    }

    pub fn running(&self) -> Option<Op> {
        self.running
    }

    pub fn progress(&self) -> Option<&Progress> {
        self.progress.as_ref()
    }

    pub fn note(&self) -> Option<&Note> {
        self.note.as_ref()
    }

    pub fn busy(&self) -> bool {
        self.running.is_some() || self.state().is_some_and(|s| s.busy.is_some())
    }

    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        self.note = None;
        self.load(cx);
        self.scan(cx);
    }

    fn load(&mut self, cx: &mut Context<Self>) {
        self.state_gen += 1;
        let turn = self.state_gen;
        if self.state.ready().is_none() {
            self.state = Load::Loading;
        }
        channels::request(cx, "ccm:agentdata-state", Vec::new(), move |this, r, cx| {
            if this.state_gen != turn {
                return;
            }
            match r {
                Ok(v) => match ad::parse_state(&v) {
                    Some(s) => this.state = Load::Ready(s),
                    None => this.state = Load::Failed(channels::ChannelError::Failed(t(cx, "disk.agent.err.failed").to_string())),
                },
                Err(e) => this.state = Load::Failed(e),
            }
            cx.notify();
        });
        cx.notify();
    }

    fn scan(&mut self, cx: &mut Context<Self>) {
        if self.running.is_some() {
            return;
        }
        if self.roots.ready().is_none() {
            self.roots = Load::Loading;
        }
        self.start(Op::Scan, Vec::new(), cx);
    }

    fn start(&mut self, op: Op, args: Vec<Value>, cx: &mut Context<Self>) {
        self.running = Some(op);
        self.stopping = false;
        self.progress = None;
        channels::request(cx, op.channel(), args, move |this, r, cx| this.finished(op, r, cx));
        cx.notify();
    }

    fn finished(&mut self, op: Op, reply: Reply, cx: &mut Context<Self>) {
        let stopped = std::mem::take(&mut self.stopping);
        self.running = None;
        self.progress = None;
        if op == Op::Scan {
            self.scanned(reply, stopped, cx);
            self.load(cx);
        } else {
            self.outcome(op, reply, stopped, cx);
        }
        cx.notify();
    }

    fn scanned(&mut self, reply: Reply, stopped: bool, cx: &mut Context<Self>) {
        match reply {
            Ok(v) => match ad::parse_roots(&v) {
                Some(roots) => {
                    self.picked.retain(|(agent, group)| roots.iter().any(|r| &r.agent == agent && r.groups.iter().any(|g| &g.id == group && g.cleanable)));
                    self.roots = Load::Ready(roots);
                }
                None => {
                    if self.roots.ready().is_none() {
                        self.roots = Load::Idle;
                    }
                    self.show_note(Note::bad(t(cx, if stopped { "disk.agent.scanStopped" } else { "disk.agent.err.busy" })));
                }
            },
            Err(e) => self.roots = Load::Failed(e),
        }
    }

    fn show_note(&mut self, note: Note) {
        self.note = Some(note);
        self.scroll.set_offset(Point::default());
    }

    fn outcome(&mut self, op: Op, reply: Reply, stopped: bool, cx: &mut Context<Self>) {
        let mut rescan = stopped;
        let note = match reply {
            Err(e) => Note::bad(t_args(cx, e.key(), &[("detail", e.detail())])),
            Ok(v) => {
                rescan |= bool_of(&v, "ok") || str_of(&v, "error") == Some("failed");
                Self::outcome_note(op, &v, stopped, cx)
            }
        };
        self.show_note(note);
        if op == Op::Clean && rescan {
            self.picked.clear();
        }
        self.load(cx);
        if rescan {
            self.scan(cx);
        }
    }

    fn outcome_note(op: Op, v: &Value, stopped: bool, cx: &App) -> Note {
        let files = num_of(v, "files").unwrap_or(0.0);
        let skipped = num_of(v, "skipped").unwrap_or(0.0);
        let args = [("files", format!("{files:.0}")), ("size", format_size(num_of(v, "bytes").or(Some(0.0)))), ("path", str_of(v, "path").unwrap_or("").to_owned()), ("procs", ad::procs_label(v))];
        if !bool_of(v, "ok") {
            let code = str_of(v, "error").unwrap_or("failed");
            let key = match (code, op) {
                ("cancelled", _) => op.stopped_key(stopped),
                ("failed", Op::Strip) if stopped => op.stopped_key(stopped),
                ("failed", Op::Delete) => "disk.agent.err.deleteFailed",
                ("failed", Op::Strip) => "disk.agent.err.stripFailed",
                _ => ad::error_key(code),
            };
            return Note::bad(t_args(cx, key, &args));
        }
        let key = match op {
            Op::Clean => "disk.agent.done.clean",
            Op::Strip => "disk.agent.done.strip",
            Op::Move => "disk.agent.done.move",
            Op::Undo => "disk.agent.done.undo",
            Op::Delete => "disk.agent.done.delete",
            Op::Discard | Op::Scan => "disk.agent.done.discard",
        };
        let mut text = t_args(cx, key, &args).to_string();
        if skipped > 0.0 {
            text = format!("{text} {}", t_args(cx, "disk.agent.skipped", &[("count", format!("{skipped:.0}"))]));
        }
        let partial = stopped && matches!(op, Op::Clean | Op::Strip | Op::Delete);
        if partial {
            text = format!("{text} {}", t(cx, "disk.agent.stoppedEarly"));
        }
        Note { text: text.into(), error: partial }
    }

    pub fn cancel(&mut self, cx: &mut Context<Self>) {
        if !self.busy() || self.stopping {
            return;
        }
        self.stopping = self.running.is_some();
        channels::request(cx, "ccm:agentdata-cancel", Vec::new(), |this, r, cx| {
            if this.running.is_none() {
                this.load(cx);
            }
            match r {
                Ok(v) if v.as_bool() == Some(false) => this.stopping = false,
                Ok(_) => {}
                Err(e) => {
                    this.stopping = false;
                    this.show_note(Note::bad(t_args(cx, e.key(), &[("detail", e.detail())])));
                }
            }
            cx.notify();
        });
        cx.notify();
    }

    fn on_event(&mut self, ev: &ChannelEvent, cx: &mut Context<Self>) {
        if ev.name != "ccm:agentdata-event" {
            return;
        }
        let Some(p) = ad::parse_progress(&ev.payload) else { return };
        let ours = match self.running {
            Some(op) => op.progress_op() == p.op,
            None => self.state().is_some_and(|s| s.busy.is_some()),
        };
        if ours {
            self.progress = Some(p);
            cx.notify();
        }
    }

    pub fn can(&self, op: Op, agent: &str) -> bool {
        !self.busy() && self.state().and_then(|s| s.places.iter().find(|p| p.agent == agent)).is_some_and(|p| p.allows(op)) && (op != Op::Clean || !self.groups_of(agent).is_empty())
    }

    pub fn groups_of(&self, agent: &str) -> Vec<String> {
        self.picked.iter().filter(|(a, _)| a == agent).map(|(_, g)| g.clone()).collect()
    }

    pub fn act(&mut self, op: Op, agent: &str, cx: &mut Context<Self>) {
        if !self.can(op, agent) {
            return;
        }
        let arg = match op {
            Op::Scan => return,
            Op::Clean => json!({ "agent": agent, "groups": self.groups_of(agent), "olderDays": self.age }),
            Op::Strip => json!({ "minDays": self.strip_days }),
            Op::Move | Op::Undo | Op::Delete | Op::Discard => json!({ "agent": agent }),
        };
        self.note = None;
        self.start(op, vec![arg], cx);
    }

    pub fn toggle(&mut self, agent: &str, group: &str, cx: &mut Context<Self>) {
        if self.busy() {
            return;
        }
        let key = (agent.to_owned(), group.to_owned());
        if !self.picked.remove(&key) {
            self.picked.insert(key);
        }
        cx.notify();
    }

    pub fn set_age(&mut self, days: u32, cx: &mut Context<Self>) {
        if ad::AGES.contains(&days) {
            self.age = days;
            cx.notify();
        }
    }

    pub fn set_strip_days(&mut self, days: u32, cx: &mut Context<Self>) {
        if ad::STRIP_AGES.contains(&days) {
            self.strip_days = days;
            cx.notify();
        }
    }
}
