use super::model::{HistoryData, derive_with};
use super::search::{self, Search};
use super::timeline::Timeline;
use super::unused::Inventory;
use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, InputEvent, TextInput, Timer};
use crate::ui::tokens::{Size, Space};
use crate::vm::channels::request;
use crate::vm::commands::CoreCommand;
use crate::vm::fold::fold;
use crate::vm::launch::LaunchRequest;
use crate::vm::model::VmModel;
use gpui::{AnyElement, AppContext, Context, Entity, EventEmitter, IntoElement, Render, Subscription, UniformListScrollHandle, Window, div, prelude::*};
use jiff::tz::TimeZone;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::Duration;

pub const FEED_DEADLINE: Duration = Duration::from_secs(10);

#[derive(Clone, Debug, PartialEq)]
pub enum HistoryEvent {
    OpenSession(String),
    OpenRecap,
    Resume(Box<LaunchRequest>),
}

#[derive(Default)]
pub(super) struct Scrolls {
    pub(super) recent: UniformListScrollHandle,
    pub(super) hits: UniformListScrollHandle,
    pub(super) summary: UniformListScrollHandle,
    pub(super) hours: UniformListScrollHandle,
}

pub struct HistoryView {
    pub(super) vm: Entity<VmModel>,
    pub(super) data: Rc<HistoryData>,
    pub(super) timeline: Rc<Timeline>,
    pub(super) search: Search,
    pub(super) inventory: Inventory,
    pub(super) feed_failed: bool,
    pub(super) show_hours: bool,
    pub(super) copied: Option<String>,
    pub(super) scrolls: Scrolls,
    pub(super) filter: Entity<TextInput>,
    pub(super) prompt: Entity<TextInput>,
    pub(super) query: String,
    key: Option<(u64, u64)>,
    tz: TimeZone,
    debounce: Timer,
    deadline: Timer,
    feed_wait: Timer,
    _subs: Vec<Subscription>,
}

impl EventEmitter<HistoryEvent> for HistoryView {}

impl HistoryView {
    pub fn new(vm: Entity<VmModel>, cx: &mut Context<Self>) -> HistoryView {
        let obs = cx.observe(&vm, |this, _, cx| this.refresh(cx));
        let filter = cx.new(|cx| TextInput::new(t(cx, "history.search"), Some(Icon::Search), cx).named("hist-filter"));
        let filtered = cx.subscribe(&filter, |this, _, ev: &InputEvent, cx| match ev {
            InputEvent::Changed(q) => {
                this.query = fold(q.trim());
                cx.notify();
            }
        });
        let prompt = cx.new(|cx| TextInput::new(t(cx, "x2.ps.placeholder"), Some(Icon::Search), cx).named("hist-prompt"));
        let typed = cx.subscribe(&prompt, |this, _, ev: &InputEvent, cx| match ev {
            InputEvent::Changed(q) => this.set_prompt(q, cx),
        });
        let seed = jiff::Timestamp::now().as_millisecond().unsigned_abs();
        let mut v = HistoryView {
            vm,
            data: Rc::default(),
            timeline: Rc::default(),
            search: Search::new(seed),
            inventory: Inventory::Loading,
            feed_failed: false,
            show_hours: false,
            copied: None,
            scrolls: Scrolls::default(),
            filter,
            prompt,
            query: String::new(),
            key: None,
            tz: TimeZone::system(),
            debounce: Timer::default(),
            deadline: Timer::default(),
            feed_wait: Timer::default(),
            _subs: vec![obs, filtered, typed],
        };
        v.appeared(cx);
        v
    }

    pub fn data(&self) -> &HistoryData {
        &self.data
    }

    pub fn timeline(&self) -> &Timeline {
        &self.timeline
    }

    pub fn search(&self) -> &Search {
        &self.search
    }

    pub fn inventory(&self) -> &Inventory {
        &self.inventory
    }

    pub fn feed_failed(&self) -> bool {
        self.feed_failed
    }

    pub fn appeared(&mut self, cx: &mut Context<Self>) {
        self.ask_feed(cx);
        self.ask_inventory(cx);
        self.key = None;
        self.refresh(cx);
    }

    pub(super) fn loaded(&self, cx: &gpui::App) -> bool {
        let feed = &self.vm.read(cx).host.history;
        feed.sessions.is_some() || feed.timeline.is_some()
    }

    pub fn ask_feed(&mut self, cx: &mut Context<Self>) {
        let vm = self.vm.read(cx);
        let sent = [CoreCommand::HistoryGet, CoreCommand::TimelineGet, CoreCommand::HeatmapGet, CoreCommand::ToolStatsGet].into_iter().filter(|c| !vm.send_history(c.clone())).count() == 0;
        self.feed_failed = !sent && !self.loaded(cx);
        self.feed_wait.cancel();
        if sent {
            self.feed_wait.set(cx, FEED_DEADLINE, |v: &mut HistoryView, cx| {
                v.feed_failed = !v.loaded(cx);
                cx.notify();
            });
        }
        cx.notify();
    }

    pub fn ask_inventory(&mut self, cx: &mut Context<Self>) {
        if !matches!(self.inventory, Inventory::Ready(_)) {
            self.inventory = Inventory::Loading;
        }
        request(cx, "ccm:ext-status", vec![json!(Value::Null)], |v: &mut HistoryView, reply, cx| {
            v.inventory = reply.map_or(Inventory::Failed, Inventory::Ready);
            cx.notify();
        });
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        let vm = self.vm.read(cx);
        let key = (vm.state.rev, vm.host.history_rev);
        if self.key == Some(key) {
            return;
        }
        self.key = Some(key);
        let now = jiff::Timestamp::now();
        let feed = &vm.host.history;
        let data = derive_with(&vm.state, feed, now.as_second(), &self.tz);
        let titles: HashMap<String, String> = data.all.iter().filter(|r| r.in_state).map(|r| (r.id.clone(), r.title.clone())).collect();
        let live: HashSet<String> = data.all.iter().filter(|r| r.live).map(|r| r.id.clone()).collect();
        let minute = now.as_millisecond().div_euclid(60_000) * 60_000;
        let timeline = Timeline::parse(feed.timeline.as_ref(), minute, &titles, &live);
        let answer = feed.search.clone();
        if self.loaded(cx) {
            self.feed_failed = false;
            self.feed_wait.cancel();
        }
        self.data = Rc::new(data);
        self.timeline = Rc::new(timeline);
        if answer.is_some_and(|a| self.search.apply(&a)) {
            self.arm_deadline(cx);
        }
        cx.notify();
    }

    fn send_all(&mut self, cmds: Vec<CoreCommand>, cx: &mut Context<Self>) {
        for c in cmds {
            let start = matches!(c, CoreCommand::PromptSearchStart { .. });
            if !self.vm.read(cx).send_history(c) && start {
                self.search.fail();
            }
        }
        self.arm_deadline(cx);
        cx.notify();
    }

    fn arm_deadline(&mut self, cx: &mut Context<Self>) {
        let beats = self.search.beats;
        self.deadline.cancel();
        if self.search.running() {
            self.deadline.set(cx, search::DEADLINE, move |v: &mut HistoryView, cx| {
                for c in v.search.expire(beats) {
                    v.vm.read(cx).send_history(c);
                }
                cx.notify();
            });
        }
    }

    pub fn set_prompt(&mut self, text: &str, cx: &mut Context<Self>) {
        if self.search.query == text {
            return;
        }
        self.search.query = text.to_owned();
        if !self.search.can_run() {
            self.debounce.cancel();
            let cmds = self.search.clear();
            self.send_all(cmds, cx);
            return;
        }
        self.debounce.set(cx, search::DEBOUNCE, |v: &mut HistoryView, cx| v.run_search(cx));
        cx.notify();
    }

    pub fn run_search(&mut self, cx: &mut Context<Self>) {
        self.debounce.cancel();
        self.copied = None;
        let cmds = self.search.start();
        self.send_all(cmds, cx);
    }

    pub fn cancel_search(&mut self, cx: &mut Context<Self>) {
        self.debounce.cancel();
        let cmds = self.search.cancel();
        self.send_all(cmds, cx);
    }

    pub fn set_days(&mut self, days: u32, cx: &mut Context<Self>) {
        if self.search.days == days {
            return;
        }
        self.search.days = days;
        if self.search.id.is_some() && self.search.can_run() {
            self.run_search(cx);
        }
        cx.notify();
    }
}

impl Render for HistoryView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let loaded = self.loaded(cx);
        let body: AnyElement = if self.data.total_sessions == 0 {
            let top = if !loaded && !self.feed_failed {
                div().h(Size::MODAL_SM).child(kit::shimmer(8, cx)).into_any_element()
            } else {
                div().h(Size::MODAL_SM).child(kit::empty_state(Icon::History, t(cx, "history.emptyTitle"), t(cx, "history.emptyBody"), cx)).into_any_element()
            };
            div().flex().flex_col().gap(Space::X3L).children(self.feed_note(cx)).child(top).child(self.search_card(cx)).into_any_element()
        } else {
            div()
                .flex()
                .flex_col()
                .gap(Space::X3L)
                .children(self.feed_note(cx))
                .child(self.stats(cx))
                .child(div().flex().flex_wrap().gap(Space::X3L).child(self.heat(cx)).child(div().flex_1().min_w(Size::MODAL_SM).child(self.tools(cx))))
                .child(self.unused_panel(cx))
                .child(self.timeline_panel(cx))
                .child(self.search_card(cx))
                .child(self.sessions(cx))
                .children((!self.data.core_heat || !self.data.core_tools).then(|| kit::notice(t(cx, "history.gaps"), cx)))
                .into_any_element()
        };
        kit::canvas_fill(cx)
            .debug_selector(|| "page.history".into())
            .flex()
            .flex_col()
            .child(
                kit::page_header(Icon::History, t(cx, "history.title"), cx).debug_selector(|| "page.history.head".into()).child(div().flex_1()).child(div().w(Size::COL_LG).child(self.filter.clone())).child(
                    kit::button("hist-recap", Some(Icon::Chart), t(cx, "history.recap.button"), ButtonKind::Secondary, true, cx).on_click(cx.listener(|_, _, _, cx| cx.emit(HistoryEvent::OpenRecap))),
                ),
            )
            .child(div().id("history-body").flex_1().min_h_0().overflow_y_scroll().p(Space::X3L).child(body))
    }
}
