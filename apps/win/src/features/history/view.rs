use super::model::{HistoryData, derive};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, InputEvent, TextInput, Tone};
use crate::ui::tokens::{Size, Space};
use crate::vm::fold::{fold, matches};
use crate::vm::heatmap::heat_level;
use crate::vm::model::VmModel;
use gpui::{AnyElement, App, AppContext, Context, Div, Entity, EventEmitter, IntoElement, Render, SharedString, Subscription, Window, div, prelude::*};
use jiff::tz::TimeZone;
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq)]
pub enum HistoryEvent {
    OpenSession(String),
    OpenRecap,
}

pub struct HistoryView {
    vm: Entity<VmModel>,
    data: Rc<HistoryData>,
    rev: Option<u64>,
    tz: TimeZone,
    search: Entity<TextInput>,
    query: String,
    _subs: Vec<Subscription>,
}

impl EventEmitter<HistoryEvent> for HistoryView {}

impl HistoryView {
    pub fn new(vm: Entity<VmModel>, cx: &mut Context<Self>) -> HistoryView {
        let obs = cx.observe(&vm, |this, _, cx| this.refresh(cx));
        let search = cx.new(|cx| TextInput::new(t(cx, "history.search"), Some(Icon::Search), cx));
        let typed = cx.subscribe(&search, |this, _, ev: &InputEvent, cx| match ev {
            InputEvent::Changed(q) => {
                this.query = fold(q.trim());
                cx.notify();
            }
        });
        let mut v = HistoryView { vm, data: Rc::new(HistoryData::default()), rev: None, tz: TimeZone::system(), search, query: String::new(), _subs: vec![obs, typed] };
        v.refresh(cx);
        v
    }

    pub fn data(&self) -> &HistoryData {
        &self.data
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        let rev = self.vm.read(cx).state.rev;
        if self.rev == Some(rev) {
            return;
        }
        self.rev = Some(rev);
        self.data = Rc::new(derive(&self.vm.read(cx).state, jiff::Timestamp::now().as_second(), &self.tz));
        cx.notify();
    }

    fn stats(&self, cx: &App) -> Div {
        let d = &self.data;
        div()
            .flex()
            .flex_wrap()
            .gap(Space::MD)
            .child(kit::stat(t(cx, "history.stat.sessions"), d.total_sessions.to_string(), cx))
            .child(kit::stat(t(cx, "history.stat.hours"), format!("{:.1}", d.total_minutes as f64 / 60.0), cx))
            .child(kit::stat(t(cx, "history.stat.calls"), d.total_calls.to_string(), cx))
    }

    fn heat(&self, cx: &App) -> Div {
        let g = &self.data.heat;
        let mut col = kit::section(t(cx, "history.heat"), cx);
        for (wd, row) in g.rows.iter().enumerate() {
            let mut r = div().flex().items_center().gap(Space::XXS).child(kit::caption(t(cx, &format!("history.day.{wd}")), cx).w(Size::COL_XS));
            for n in row {
                r = r.child(kit::heat_cell(heat_level(*n, g.max), cx));
            }
            col = col.child(r);
        }
        let peak = g
            .peak
            .map_or_else(|| t(cx, "history.noPeak"), |(d, h)| t_args(cx, "history.peak", &[("day", t(cx, &format!("history.day.{d}")).to_string()), ("hour", h.to_string())]));
        col.child(kit::caption(peak, cx))
    }

    fn tools(&self, cx: &App) -> Div {
        let mut col = kit::section(t(cx, "history.tools"), cx).child(
            kit::table_head(cx)
                .child(kit::cell(Size::COL_LG).child(t(cx, "history.col.tool")))
                .child(kit::cell(Size::COL_SM).child(t(cx, "history.col.calls")))
                .child(kit::cell(Size::COL_SM).child(t(cx, "history.col.errors"))),
        );
        let max = self.data.tools.first().map_or(1, |x| x.calls.max(1));
        for (i, s) in self.data.tools.iter().take(12).enumerate() {
            col = col.child(
                kit::table_row(("hist-tool", i), false, cx)
                    .child(kit::cell(Size::COL_LG).child(SharedString::from(s.tool.clone())))
                    .child(kit::cell(Size::COL_SM).child(s.calls.to_string()))
                    .child(kit::cell(Size::COL_SM).child(s.errors.to_string()))
                    .child(kit::bar(s.calls as f32 / max as f32, Tone::Secondary, cx)),
            );
        }
        if self.data.tools.is_empty() {
            col = col.child(kit::caption(t(cx, "history.noTools"), cx));
        }
        col
    }

    fn sessions(&self, cx: &mut Context<Self>) -> Div {
        let mut col = kit::section(t(cx, "history.recent"), cx);
        let q = self.query.clone();
        let shown = self.data.sessions.iter().filter(|s| q.is_empty() || matches(&q, &fold(&format!("{} {}", s.title, s.project))));
        for (i, s) in shown.enumerate() {
            let id = s.id.clone();
            let when = s.minutes.map_or_else(|| "-".to_owned(), |m| t_args(cx, "history.minutes", &[("n", m.to_string())]).to_string());
            col = col.child(
                kit::table_row(("hist-session", i), false, cx)
                    .child(kit::status_icon(s.status, cx))
                    .child(div().flex_1().min_w_0().child(kit::truncate(SharedString::from(s.title.clone()))))
                    .child(kit::cell(Size::COL_MD).child(kit::caption(SharedString::from(s.project.clone()), cx)))
                    .child(kit::cell(Size::COL_SM).child(kit::caption(SharedString::from(when), cx)))
                    .child(
                        kit::button_sized(("hist-open", i), None, t(cx, if s.live { "history.open" } else { "history.view" }), ButtonKind::Ghost, kit::ButtonSize::Xs, true, cx)
                            .on_click(cx.listener(move |_, _, _, cx| cx.emit(HistoryEvent::OpenSession(id.clone())))),
                    ),
            );
        }
        if !q.is_empty() && col_is_empty(&self.data, &q) {
            col = col.child(kit::caption(t(cx, "history.noMatch"), cx));
        }
        col
    }
}

fn col_is_empty(d: &HistoryData, q: &str) -> bool {
    !d.sessions.iter().any(|s| matches(q, &fold(&format!("{} {}", s.title, s.project))))
}

impl Render for HistoryView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body: AnyElement = if self.data.total_sessions == 0 {
            kit::empty_state(Icon::History, t(cx, "history.emptyTitle"), t(cx, "history.emptyBody"), cx).into_any_element()
        } else {
            div()
                .flex()
                .flex_col()
                .gap(Space::X3L)
                .child(self.stats(cx))
                .child(div().flex().flex_wrap().gap(Space::X3L).child(self.heat(cx)).child(div().flex_1().min_w(Size::MODAL_SM).child(self.tools(cx))))
                .child(self.sessions(cx))
                .child(kit::notice(t(cx, "history.gaps"), cx))
                .into_any_element()
        };
        kit::canvas_fill(cx)
            .debug_selector(|| "page.history".into())
            .flex()
            .flex_col()
            .child(
                kit::page_header(Icon::History, t(cx, "history.title"), cx).debug_selector(|| "page.history.head".into()).child(div().flex_1()).child(div().w(Size::COL_LG).child(self.search.clone())).child(
                    kit::button("hist-recap", Some(Icon::Chart), t(cx, "history.recap.button"), ButtonKind::Secondary, true, cx).on_click(cx.listener(|_, _, _, cx| cx.emit(HistoryEvent::OpenRecap))),
                ),
            )
            .child(div().id("history-body").flex_1().min_h_0().overflow_y_scroll().p(Space::X3L).child(body))
    }
}
