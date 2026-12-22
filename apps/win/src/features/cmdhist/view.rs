use crate::term::{Block, TerminalView};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, DialogSize, Dismiss, InputEvent, TextInput};
use crate::ui::tokens::{Size, Space};
use crate::vm::channels::{self, Load};
use crate::vm::cmd_history::{self as history, HistItem};
use crate::vm::model::VmModel;
use crate::vm::status::Status;
use crate::vm::tree::age_label;
use gpui::{AnyElement, App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, KeyDownEvent, MouseButton, Render, ScrollStrategy, SharedString, Subscription, UniformListScrollHandle, Window, div, prelude::*, uniform_list};
use serde_json::json;
use std::ops::Range;

pub const ID: &str = "cmdhist";

#[derive(Clone, Debug, PartialEq)]
pub enum CmdHistEvent {
    FirstLineOnly,
}

pub struct CmdHistView {
    vm: Entity<VmModel>,
    term: Option<Entity<TerminalView>>,
    shell: bool,
    project: Option<String>,
    items: Load<Vec<HistItem>>,
    rows: Vec<usize>,
    input: Entity<TextInput>,
    query: String,
    selected: usize,
    armed: Option<(u64, String)>,
    note: Option<&'static str>,
    ticket: u64,
    scroll: UniformListScrollHandle,
    _sub: Subscription,
}

impl EventEmitter<Dismiss> for CmdHistView {}
impl EventEmitter<CmdHistEvent> for CmdHistView {}

impl Focusable for CmdHistView {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.input.focus_handle(cx)
    }
}

impl CmdHistView {
    pub fn new(vm: Entity<VmModel>, term: Option<Entity<TerminalView>>, shell: bool, cwd: Option<String>, cx: &mut Context<Self>) -> CmdHistView {
        let input = cx.new(|cx| TextInput::new(t(cx, "x4.hist.search"), Some(Icon::Search), cx));
        let sub = cx.subscribe(&input, |this, _, ev: &InputEvent, cx| match ev {
            InputEvent::Changed(q) => this.set_query(q, cx),
        });
        let mut v = CmdHistView {
            vm,
            term,
            shell,
            project: history::project_of(cwd.as_deref()),
            items: Load::Idle,
            rows: Vec::new(),
            input,
            query: String::new(),
            selected: 0,
            armed: None,
            note: None,
            ticket: 0,
            scroll: UniformListScrollHandle::new(),
            _sub: sub,
        };
        v.load(cx);
        v
    }

    pub fn project(&self) -> Option<&str> {
        self.project.as_deref()
    }

    pub fn items(&self) -> &Load<Vec<HistItem>> {
        &self.items
    }

    pub fn shown(&self) -> Vec<HistItem> {
        let Some(items) = self.items.ready() else { return Vec::new() };
        self.rows.iter().filter_map(|i| items.get(*i).cloned()).collect()
    }

    pub fn selected(&self) -> usize {
        self.selected
    }

    pub fn armed(&self) -> Option<&(u64, String)> {
        self.armed.as_ref()
    }

    pub fn note(&self) -> Option<&'static str> {
        self.note
    }

    pub fn load(&mut self, cx: &mut Context<Self>) {
        let Some(project) = self.project.clone() else { return };
        self.ticket += 1;
        let mine = self.ticket;
        self.items = Load::Loading;
        self.refilter();
        channels::request(cx, history::LIST, vec![json!(project)], move |this: &mut CmdHistView, reply, cx| {
            if this.ticket != mine {
                return;
            }
            this.items = Load::from_reply(reply, history::parse);
            this.refilter();
            cx.notify();
        });
        cx.notify();
    }

    fn refilter(&mut self) {
        self.rows = self.items.ready().map(|i| history::filter(i, &self.query)).unwrap_or_default();
        self.selected = self.selected.min(self.rows.len().saturating_sub(1));
    }

    pub fn set_query(&mut self, q: &str, cx: &mut Context<Self>) {
        if self.query == q {
            return;
        }
        self.query = q.to_owned();
        self.selected = 0;
        self.armed = None;
        self.note = None;
        self.refilter();
        cx.notify();
    }

    pub fn step(&mut self, delta: isize, cx: &mut Context<Self>) {
        self.selected = history::step(self.selected, delta, self.rows.len());
        self.armed = None;
        self.note = None;
        self.scroll.scroll_to_item(self.selected, ScrollStrategy::Nearest);
        cx.notify();
    }

    fn item(&self, row: usize) -> Option<HistItem> {
        self.items.ready()?.get(*self.rows.get(row)?).cloned()
    }

    fn shell_now(&self, cx: &App) -> bool {
        let pid = self.term.as_ref().and_then(|t| t.read(cx).shell_pid());
        self.shell && !history::agent_inside(&self.vm.read(cx).state.terminals, pid)
    }

    fn block(&mut self, why: Block, cx: &mut Context<Self>) {
        self.note = Some(why.key());
        cx.notify();
    }

    pub fn insert(&mut self, row: usize, cx: &mut Context<Self>) {
        let Some(e) = self.item(row) else { return };
        let shell = self.shell_now(cx);
        let Some(term) = self.term.clone() else { return self.block(Block::NotShell, cx) };
        match term.update(cx, |t, cx| t.insert_command(&e.raw, shell, cx)) {
            Ok(first_line_only) => {
                if first_line_only {
                    cx.emit(CmdHistEvent::FirstLineOnly);
                }
                cx.emit(Dismiss);
            }
            Err(why) => self.block(why, cx),
        }
    }

    pub fn run(&mut self, row: usize, cx: &mut Context<Self>) {
        let Some(e) = self.item(row) else { return };
        let shell = self.shell_now(cx);
        let Some(term) = self.term.clone() else { return self.block(Block::NotShell, cx) };
        match term.update(cx, |t, cx| t.run_command(&e.raw, shell, cx)) {
            Ok(()) => cx.emit(Dismiss),
            Err(why) => self.block(why, cx),
        }
    }

    pub fn request_remove(&mut self, row: usize, cx: &mut Context<Self>) {
        let (Some(e), Some(project)) = (self.item(row), self.project.clone()) else { return };
        self.note = None;
        let id = (e.at, e.raw.clone());
        if self.armed.as_ref() != Some(&id) {
            self.armed = Some(id);
            cx.notify();
            return;
        }
        self.armed = None;
        let Load::Ready(items) = &mut self.items else { return };
        let Some(index) = items.iter().position(|i| i.at == e.at && i.raw == e.raw) else { return };
        items.remove(index);
        self.refilter();
        history::forget(&project, e.at, cx);
        let args = vec![json!(project), json!({"cmd": e.raw, "at": e.at})];
        channels::request(cx, history::REMOVE, args, move |this: &mut CmdHistView, reply, cx| match reply {
            Ok(v) if v.as_bool() == Some(true) => {}
            _ => {
                if let Load::Ready(items) = &mut this.items
                    && !items.iter().any(|i| i.at == e.at && i.raw == e.raw)
                {
                    items.insert(index.min(items.len()), e);
                }
                this.note = Some("x4.hist.removeFailed");
                this.refilter();
                cx.notify();
            }
        });
        cx.notify();
    }

    fn on_key(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) {
        match ev.keystroke.key.as_str() {
            "escape" => cx.emit(Dismiss),
            "up" => self.step(-1, cx),
            "down" => self.step(1, cx),
            "enter" if ev.keystroke.modifiers.shift => self.run(self.selected, cx),
            "enter" => self.insert(self.selected, cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    fn row_el(&self, row: usize, cx: &mut Context<Self>) -> Option<AnyElement> {
        let e = self.item(row)?;
        let status = if e.code == 0 { Status::Done } else { Status::Error };
        let armed = self.armed.as_ref().is_some_and(|(at, raw)| *at == e.at && *raw == e.raw);
        let age = age_label(jiff::Timestamp::now().as_second() - i64::try_from(e.at / 1000).unwrap_or(0));
        let shown = SharedString::from(crate::vm::share::name(cx, &history::one_line(&e.cmd)));
        let remove = if armed {
            kit::button(("cmdhist-remove", row), Some(Icon::Trash), t(cx, "x4.hist.removeConfirm"), ButtonKind::Danger, true, cx)
        } else {
            kit::icon_button(("cmdhist-remove", row), Icon::Trash, cx).tooltip(kit::tip(t(cx, "x4.hist.remove")))
        };
        Some(
            kit::list_row(("cmdhist-row", row), row == self.selected, cx)
                .debug_selector(move || format!("cmdhist.row.{row}"))
                .on_click(cx.listener(move |this, _, _, cx| this.insert(row, cx)))
                .child(kit::status_label(status, t_args(cx, "x4.hist.exit", &[("code", e.code.to_string())]), cx).flex_none())
                .child(div().flex_1().min_w_0().overflow_hidden().text_ellipsis().child(shown))
                .child(kit::caption(age, cx).flex_none())
                .child(div().flex_none().debug_selector(move || format!("cmdhist.remove.{row}")).child(remove.on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.request_remove(row, cx);
                }))))
                .into_any_element(),
        )
    }

    fn content(&self, cx: &mut Context<Self>) -> AnyElement {
        if self.project.is_none() {
            return kit::empty_state(Icon::History, t(cx, "x4.hist.noProject"), t(cx, "x4.hist.noProjectBody"), cx).into_any_element();
        }
        match &self.items {
            Load::Idle | Load::Loading => kit::shimmer(5, cx).debug_selector(|| "cmdhist.loading".into()).into_any_element(),
            Load::Failed(err) => {
                let why = t(cx, err.key());
                div()
                    .debug_selector(|| "cmdhist.error".into())
                    .flex()
                    .flex_col()
                    .items_start()
                    .gap(Space::MD)
                    .child(kit::status_label(Status::Error, t(cx, "x4.hist.error"), cx))
                    .child(kit::caption(why, cx))
                    .child(kit::button("cmdhist-retry", Some(Icon::Refresh), t(cx, "x4.hist.retry"), ButtonKind::Secondary, true, cx).on_click(cx.listener(|this, _, _, cx| this.load(cx))))
                    .into_any_element()
            }
            Load::Ready(items) if items.is_empty() => kit::empty_state(Icon::History, t(cx, "x4.hist.empty"), t(cx, "x4.hist.emptyBody"), cx).into_any_element(),
            Load::Ready(_) if self.rows.is_empty() => kit::empty_state(Icon::Search, t(cx, "x4.hist.noMatch"), SharedString::default(), cx).into_any_element(),
            Load::Ready(_) => uniform_list("cmdhist-list", self.rows.len(), cx.processor(|this, r: Range<usize>, _, cx| r.filter_map(|i| this.row_el(i, cx)).collect::<Vec<_>>()))
                .track_scroll(&self.scroll)
                .size_full()
                .into_any_element(),
        }
    }
}

impl Render for CmdHistView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let note = self.note.map(|key| div().debug_selector(|| "cmdhist.note".into()).child(kit::status_label(Status::Waiting, t(cx, key), cx)));
        let body = div().flex().flex_col().gap(Space::MD).child(self.input.clone()).children(note).child(div().h(Size::BOARD_MAX_H).child(self.content(cx)));
        let close = kit::button("cmdhist-close", None, t(cx, "x4.hist.close"), ButtonKind::Secondary, true, cx).on_click(cx.listener(|_, _, _, cx| cx.emit(Dismiss)));
        let footer = div().flex().items_center().justify_between().gap(Space::MD).child(kit::caption(t(cx, "x4.hist.hint"), cx)).child(close);
        kit::dialog_sized(DialogSize::Lg, Icon::History, t(cx, "x4.hist.title"), body, footer, cx)
            .debug_selector(|| "cmdhist".into())
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| this.on_key(ev, cx)))
    }
}
