use super::controls::ButtonKind;
use super::form::Dismiss;
use super::input::{InputEvent, TextInput};
use crate::ui::icons::Icon;
use crate::vm::channels::{self, ChannelEvent, Reply};
use crate::vm::status::Status;
use gpui::{App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, PromptLevel, SharedString, Subscription, Window};
use serde_json::Value;
use std::collections::BTreeSet;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SheetRow {
    pub id: String,
    pub title: String,
    pub detail: Option<String>,
    pub meta: Option<String>,
    pub status: Option<(Status, SharedString)>,
    pub badge: Option<SharedString>,
    pub selectable: bool,
    pub group: Option<String>,
    pub actions: Vec<SheetAct>,
    pub wrap: bool,
    pub switch: Option<(bool, bool)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SheetAct {
    pub id: &'static str,
    pub label: SharedString,
    pub icon: Option<Icon>,
    pub kind: ButtonKind,
    pub enabled: bool,
}

impl SheetAct {
    pub fn new(id: &'static str, label: SharedString, kind: ButtonKind) -> SheetAct {
        SheetAct { id, label, icon: None, kind, enabled: true }
    }

    pub fn icon(mut self, icon: Icon) -> SheetAct {
        self.icon = Some(icon);
        self
    }

    pub fn enabled(mut self, on: bool) -> SheetAct {
        self.enabled = on;
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    Nothing,
    Call { channel: &'static str, args: Vec<Value> },
    Confirm { title: SharedString, body: SharedString, ok: SharedString, cancel: SharedString, then: Box<Step> },
    Fill(String),
    FillSession(String, String),
    Open(String),
    Event(&'static str, String),
    Note(SharedString),
    Progress(Option<f32>, SharedString),
    Field(String),
    Reload,
    Close,
    Fetch { url: String, dest: std::path::PathBuf },
    Delay { tag: &'static str, wait: std::time::Duration },
    Seq(Vec<Step>),
}

#[derive(Clone, Debug, PartialEq)]
pub enum SheetEvent {
    Fill(String),
    FillSession(String, String),
    Open(String),
    Event(&'static str, String),
}

pub trait SheetModel: 'static {
    fn id(&self) -> &'static str;
    fn icon(&self) -> Icon;
    fn title(&self, cx: &App) -> SharedString;
    fn load(&self) -> Option<(&'static str, Vec<Value>)>;
    fn parse(&mut self, data: &Value) -> bool;
    fn rows(&self, cx: &App) -> Vec<SheetRow>;
    fn foot(&self, sel: &[String], field: &str, cx: &App) -> Vec<SheetAct>;
    fn act(&mut self, act: &str, row: Option<&str>, sel: &[String], field: &str, cx: &App) -> Step;
    fn empty(&self, cx: &App) -> (SharedString, SharedString);
    fn stats(&self, _: &App) -> Vec<(SharedString, SharedString)> {
        Vec::new()
    }
    fn hint(&self, _: &App) -> Option<SharedString> {
        None
    }
    fn field(&self, _: &App) -> Option<SharedString> {
        None
    }
    fn field_init(&self) -> String {
        String::new()
    }
    fn tabs(&self, _: &App) -> Vec<(&'static str, SharedString)> {
        Vec::new()
    }
    fn tab(&self) -> &'static str {
        ""
    }
    fn set_tab(&mut self, _: &'static str) {}
    fn replied(&mut self, _: &str, reply: &Reply, cx: &App) -> Step {
        match reply {
            Ok(v) => match channels::str_of(v, "error") {
                Some(e) => Step::Note(SharedString::from(e.to_owned())),
                None => Step::Reload,
            },
            Err(e) => Step::Note(crate::ui::i18n::t_args(cx, e.key(), &[("detail", e.detail())])),
        }
    }
    fn qr(&self) -> Option<String> {
        None
    }
    fn image(&self) -> Option<std::path::PathBuf> {
        None
    }
    fn files(&self) -> Option<&[String]> {
        None
    }
    fn dropped(&mut self, _: Vec<String>, _: &App) -> Step {
        Step::Nothing
    }
    fn events(&self) -> &'static [&'static str] {
        &[]
    }
    fn event(&mut self, _: &ChannelEvent, _: &App) -> Step {
        Step::Nothing
    }
    fn timeout(&self) -> Option<std::time::Duration> {
        None
    }
    fn tab_keeps_selection(&self) -> bool {
        false
    }
    fn wrap_hub(&self, hub: std::sync::Arc<dyn channels::Channels>) -> std::sync::Arc<dyn channels::Channels> {
        hub
    }
    fn preselect(&self) -> Vec<String> {
        Vec::new()
    }
    fn wide(&self) -> bool {
        false
    }
}

pub struct SheetView<M: SheetModel> {
    pub(super) model: M,
    pub(super) state: SheetState,
    pub(super) selected: BTreeSet<String>,
    pub(super) busy: bool,
    pub(super) note: Option<SharedString>,
    pub(super) progress: Option<(Option<f32>, SharedString)>,
    pub(super) input: Option<Entity<TextInput>>,
    pub(super) focus: FocusHandle,
    pub(super) pending: String,
    seeded: bool,
    pub(super) generation: u64,
    pub(super) thumbs: super::sheet_thumb::Thumbs,
    _subs: Vec<Subscription>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum SheetState {
    Loading,
    Ready,
    Failed(SharedString),
}

impl<M: SheetModel> EventEmitter<Dismiss> for SheetView<M> {}
impl<M: SheetModel> EventEmitter<SheetEvent> for SheetView<M> {}

impl<M: SheetModel> Focusable for SheetView<M> {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.input.as_ref().map_or_else(|| self.focus.clone(), |i| i.focus_handle(cx))
    }
}

impl<M: SheetModel> SheetView<M> {
    pub fn new(model: M, cx: &mut Context<Self>) -> SheetView<M> {
        let mut subs = vec![cx.on_release(|v: &mut SheetView<M>, cx| v.thumbs.release(cx))];
        let input = model.field(cx).map(|ph| cx.new(|cx| TextInput::new(ph, None, cx)));
        let init = model.field_init();
        if let Some(i) = &input
            && !init.is_empty()
        {
            i.update(cx, |i, cx| i.set_text(&init, cx));
        }
        if let Some(i) = &input {
            subs.push(cx.subscribe(i, |_, _, _: &InputEvent, cx| cx.notify()));
        }
        if !model.events().is_empty()
            && let Some(bus) = channels::bus(cx)
        {
            subs.push(cx.subscribe(&bus, |this: &mut SheetView<M>, _, ev: &ChannelEvent, cx| {
                if this.model.events().contains(&ev.name.as_str()) {
                    let step = this.model.event(ev, cx);
                    this.run(step, None, cx);
                }
            }));
        }
        let mut v = SheetView {
            model,
            state: SheetState::Loading,
            selected: BTreeSet::new(),
            busy: false,
            note: None,
            progress: None,
            input,
            focus: cx.focus_handle(),
            pending: String::new(),
            seeded: false,
            generation: 0,
            thumbs: Default::default(),
            _subs: subs,
        };
        v.reload(cx);
        v.sync_thumbs(cx);
        v
    }

    pub fn model(&self) -> &M {
        &self.model
    }

    pub fn state(&self) -> &SheetState {
        &self.state
    }

    pub fn note(&self) -> Option<&SharedString> {
        self.note.as_ref()
    }

    pub fn busy(&self) -> bool {
        self.busy
    }

    pub fn selected(&self) -> Vec<String> {
        self.selected.iter().cloned().collect()
    }

    pub fn field_text(&self, cx: &App) -> String {
        self.input.as_ref().map(|i| i.read(cx).text().to_owned()).unwrap_or_default()
    }

    pub fn set_field(&mut self, text: &str, cx: &mut Context<Self>) {
        if let Some(i) = &self.input {
            i.update(cx, |i, cx| i.set_text(text, cx));
        }
    }

    pub fn reload(&mut self, cx: &mut Context<Self>) {
        let Some((channel, args)) = self.model.load() else {
            let _ = self.model.parse(&Value::Null);
            self.state = SheetState::Ready;
            let live: BTreeSet<String> = self.model.rows(cx).into_iter().filter(|r| r.selectable).map(|r| r.id).collect();
            self.selected.retain(|k| live.contains(k));
            cx.notify();
            return;
        };
        let limit = self.model.timeout();
        if self.state != SheetState::Ready || limit.is_some() {
            self.state = SheetState::Loading;
        }
        self.generation += 1;
        let turn = self.generation;
        if let Some(wait) = limit {
            self.arm_timeout(turn, wait, cx);
        }
        channels::request(cx, channel, args, move |this, r, cx| {
            if limit.is_some() && this.generation != turn {
                return;
            }
            match r {
                Ok(v) => {
                    if this.model.parse(&v) {
                        this.reload(cx);
                        return;
                    }
                    this.state = SheetState::Ready;
                    let live: BTreeSet<String> = this.model.rows(cx).into_iter().filter(|r| r.selectable).map(|r| r.id).collect();
                    this.selected.retain(|k| live.contains(k));
                    if !this.seeded {
                        this.seeded = true;
                        this.selected.extend(this.model.preselect().into_iter().filter(|k| live.contains(k)));
                    }
                }
                Err(e) => this.state = SheetState::Failed(crate::ui::i18n::t_args(cx, e.key(), &[("detail", e.detail())])),
            }
            cx.notify();
        });
        cx.notify();
    }

    pub fn toggle(&mut self, id: &str, cx: &mut Context<Self>) {
        if !self.selected.remove(id) {
            self.selected.insert(id.to_owned());
        }
        cx.notify();
    }

    pub fn toggle_all(&mut self, cx: &mut Context<Self>) {
        let ids: Vec<String> = self.model.rows(cx).into_iter().filter(|r| r.selectable).map(|r| r.id).collect();
        if !ids.is_empty() && ids.iter().all(|i| self.selected.contains(i)) {
            self.selected.clear();
        } else {
            self.selected.extend(ids);
        }
        cx.notify();
    }

    pub fn set_tab(&mut self, tab: &'static str, cx: &mut Context<Self>) {
        self.model.set_tab(tab);
        if !self.model.tab_keeps_selection() {
            self.selected.clear();
        }
        self.note = None;
        self.reload(cx);
    }

    pub fn trigger(&mut self, act: &str, row: Option<&str>, window: Option<&mut Window>, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let sel = self.selected();
        let field = self.field_text(cx);
        let step = self.model.act(act, row, &sel, &field, cx);
        self.pending = act.to_owned();
        self.note = None;
        self.run(step, window, cx);
    }

    pub(super) fn run(&mut self, step: Step, window: Option<&mut Window>, cx: &mut Context<Self>) {
        match step {
            Step::Nothing => {}
            Step::Call { channel, args } => {
                self.busy = true;
                let act = std::mem::take(&mut self.pending);
                let hub = self.model.wrap_hub(channels::hub(cx));
                channels::request_on(cx, hub, channel, args, move |this, r, cx| {
                    this.busy = false;
                    this.pending.clone_from(&act);
                    let next = this.model.replied(&act, &r, cx);
                    this.run(next, None, cx);
                    cx.notify();
                });
            }
            Step::Confirm { title, body, ok, cancel, then } => {
                let Some(window) = window else { return };
                let answer = window.prompt(PromptLevel::Warning, &title, Some(&body), &[ok.as_ref(), cancel.as_ref()], cx);
                let act = self.pending.clone();
                cx.spawn(async move |this, cx| {
                    if answer.await == Ok(0) {
                        let _ = this.update(cx, |v, cx| {
                            v.pending = act;
                            v.run(*then, None, cx);
                        });
                    }
                })
                .detach();
            }
            Step::Fill(text) => cx.emit(SheetEvent::Fill(text)),
            Step::Open(path) => cx.emit(SheetEvent::Open(path)),
            Step::FillSession(sid, text) => cx.emit(SheetEvent::FillSession(sid, text)),
            Step::Event(tag, payload) => cx.emit(SheetEvent::Event(tag, payload)),
            Step::Note(n) => self.note = Some(n),
            Step::Progress(f, label) => self.progress = (!label.is_empty()).then_some((f, label)),
            Step::Field(text) => self.set_field(&text, cx),
            Step::Reload => self.reload(cx),
            Step::Close => cx.emit(Dismiss),
            Step::Fetch { url, dest } => self.fetch(url, dest, cx),
            Step::Delay { tag, wait } => self.delay(tag, wait, cx),
            Step::Seq(steps) => {
                let mut w = window;
                for s in steps {
                    self.run(s, w.as_deref_mut(), cx);
                }
            }
        }
        self.sync_thumbs(cx);
        cx.notify();
    }
}

pub fn confirm(title: SharedString, body: SharedString, ok: SharedString, cancel: SharedString, then: Step) -> Step {
    Step::Confirm { title, body, ok, cancel, then: Box::new(then) }
}

pub fn note_of(reply: &Reply, ok: SharedString, cx: &App) -> SharedString {
    match reply {
        Ok(v) => channels::str_of(v, "error").map_or(ok, |e| SharedString::from(e.to_owned())),
        Err(e) => crate::ui::i18n::t_args(cx, e.key(), &[("detail", e.detail())]),
    }
}
