use super::timeline::{Duration, Lane, LaneState, Span, Timeline, duration};
use super::view::{HistoryEvent, HistoryView};
use super::view_panels::{box_height, link};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, RowFn, Tone, VirtualList};
use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space, Type};
use gpui::{AnyElement, App, Context, Div, SharedString, Stateful, WeakEntity, div, prelude::*, relative};
use jiff::tz::TimeZone;
use std::rc::Rc;

const ROWS_SHOWN: usize = 8;

fn length(ms: i64, cx: &App) -> String {
    match duration(ms) {
        Duration::None => "-".to_owned(),
        Duration::UnderMinute => t(cx, "x2.dur.lt1").to_string(),
        Duration::Minutes(m) => t_args(cx, "x2.dur.m", &[("m", m.to_string())]).to_string(),
        Duration::Hours(h, m) => t_args(cx, "x2.dur.hm", &[("h", h.to_string()), ("m", m.to_string())]).to_string(),
    }
}

fn clock(ms: i64) -> String {
    jiff::Timestamp::from_millisecond(ms).map_or_else(|_| String::new(), |t| {
        let at = t.to_zoned(TimeZone::system());
        format!("{:02}:{:02}", at.hour(), at.minute())
    })
}

fn state_name(s: LaneState, cx: &App) -> SharedString {
    t(cx, &format!("x2.tl.state.{}", s.id()))
}

fn summary(total: impl Fn(LaneState) -> i64, cx: &App) -> String {
    LaneState::ALL
        .into_iter()
        .filter(|s| total(*s) > 0)
        .map(|s| t_args(cx, &format!("x2.tl.sum.{}", s.id()), &[("t", length(total(s), cx))]).to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

fn title(prefix: &'static str, ix: usize, lane: &Lane, view: &WeakEntity<HistoryView>, cx: &App) -> Div {
    let name = SharedString::from(crate::vm::share::name(cx, &lane.title));
    let head = div().flex().items_center().gap(Space::SM).min_w_0().children(lane.current.filter(|_| lane.live).map(|c| kit::status_icon(c.status(), cx)));
    let head = head.child(div().min_w_0().child(kit::truncate(name)));
    if !lane.live {
        return head;
    }
    let (view, id) = (view.clone(), lane.id.clone());
    head.child(link((prefix, ix), t(cx, "history.open"), true, cx).on_click(move |_, _, cx| {
        let _ = view.update(cx, |_, cx| cx.emit(HistoryEvent::OpenSession(id.clone())));
    }))
}

fn color(s: LaneState, cx: &App) -> gpui::Hsla {
    let c = s.status().color(theme(cx));
    if s == LaneState::Idle { c.opacity(0.55) } else { c }
}

fn summary_row(ix: usize, lane: &Lane, view: &WeakEntity<HistoryView>, cx: &App) -> Div {
    let mut bar = div().flex().w_full().h(Space::MD).overflow_hidden().rounded_full().bg(theme(cx).fill);
    let mut legend = div().flex().gap(Space::LG).min_w_0().overflow_hidden();
    for s in LaneState::ALL {
        if lane.total(s) <= 0 {
            continue;
        }
        bar = bar.child(div().h_full().w(relative(lane.share(s))).bg(color(s, cx)));
        let text = SharedString::from(format!("{} {}", state_name(s, cx), length(lane.total(s), cx)));
        legend = legend.child(div().flex().flex_none().items_center().gap(Space::XS).child(kit::status_icon(s.status(), cx)).child(kit::caption(text, cx)));
    }
    let doing = t_args(cx, "x2.tl.doing", &[("n", ((lane.share(LaneState::Working) * 100.0).round() as u32).to_string())]);
    div()
        .flex()
        .flex_1()
        .min_w_0()
        .items_center()
        .gap(Space::LG)
        .child(div().w(Size::COL_LG).flex_none().min_w_0().child(title("hist-lane", ix, lane, view, cx)))
        .child(div().flex().flex_col().flex_1().min_w_0().gap(Space::XS).child(bar).child(legend))
        .child(kit::cell(Size::COL_SM).child(kit::caption(doing, cx)))
}

fn segment(ix: usize, at: usize, lane: &Lane, span: Span, cx: &App) -> Stateful<Div> {
    let s = lane.segments[at];
    let left = span.fraction(s.from);
    let end = if s.open { t(cx, "x2.tl.now").to_string() } else { clock(s.to) };
    let tip = SharedString::from(format!("{} {}, {} - {}", state_name(s.state, cx), length(s.length(), cx), clock(s.from), end));
    div()
        .id(("hist-seg", ix * 10_000 + at))
        .absolute()
        .top_0()
        .bottom_0()
        .left(relative(left))
        .w(relative(span.fraction(s.to) - left))
        .min_w(Space::XXS)
        .bg(color(s.state, cx))
        .tooltip(kit::tooltip(tip, None))
}

fn hours_row(ix: usize, lane: &Lane, span: Span, now: i64, view: &WeakEntity<HistoryView>, cx: &App) -> Div {
    let th = theme(cx);
    let mut track = div().relative().w_full().h(Space::X3L).overflow_hidden().bg(th.fill);
    for at in 0..lane.segments.len() {
        track = track.child(segment(ix, at, lane, span, cx));
    }
    track = track.child(div().absolute().top_0().bottom_0().left(relative(span.fraction(now))).w(Size::HAIRLINE).bg(th.accent));
    let totals = summary(|s| if s == LaneState::Idle { 0 } else { lane.total(s) }, cx);
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .justify_center()
        .gap(Space::XS)
        .child(div().flex().items_center().gap(Space::LG).child(div().flex_1().min_w_0().child(title("hist-hour", ix, lane, view, cx))).child(kit::caption(SharedString::from(totals), cx)))
        .child(track)
}

fn ruler(span: Span, cx: &App) -> Div {
    div().flex().justify_between().text_size(Type::XS).children(span.ticks().into_iter().map(|t| kit::caption(SharedString::from(clock(t)), cx)))
}

impl HistoryView {
    fn lanes_list(&self, name: &'static str, rows: Vec<usize>, hours: bool, cx: &mut Context<Self>) -> Div {
        let data: Rc<Timeline> = self.timeline.clone();
        let view = cx.entity().downgrade();
        let count = rows.len();
        let row_h = Size::ROW * 2.0;
        let scroll = if hours { self.scrolls.hours.clone() } else { self.scrolls.summary.clone() };
        let row: RowFn = Rc::new(move |ix, _, _, _, cx| -> AnyElement {
            let Some(lane) = rows.get(ix).and_then(|i| data.lanes.get(*i)) else { return div().into_any_element() };
            match data.span.filter(|_| hours) {
                Some(span) => hours_row(ix, lane, span, data.now, &view, cx).into_any_element(),
                None => summary_row(ix, lane, &view, cx).into_any_element(),
            }
        });
        div().h(box_height(count, row_h, ROWS_SHOWN)).child(VirtualList::new(name, count, row_h, scroll, row))
    }

    pub(super) fn timeline_panel(&self, cx: &mut Context<Self>) -> Div {
        let data = self.timeline.clone();
        let col = kit::section(t(cx, "x2.timeline"), cx).debug_selector(|| "page.history.timeline".into());
        if self.vm.read(cx).host.history.timeline.is_none() {
            return if self.feed_failed { col.child(kit::caption(t(cx, "x2.tl.failed"), cx)) } else { col.child(div().h(Size::ROW * 4.0).child(kit::shimmer(4, cx))) };
        }
        if data.lanes.is_empty() {
            return col.child(kit::caption(t(cx, "x2.tl.empty"), cx));
        }
        let mut col = col.child(kit::caption(SharedString::from(summary(|s| data.overall(s), cx)), cx));
        let active = data.active_rows();
        if !active.is_empty() {
            col = col.child(self.lanes_list("history-lanes", active, false, cx));
        }
        let (idle, idle_ms) = data.idle_only();
        if idle > 0 {
            let count = t_args(cx, if idle == 1 { "x2.tl.idleOnlyOne" } else { "x2.tl.idleOnly" }, &[("n", idle.to_string())]);
            let time = SharedString::from(format!("{} {}", state_name(LaneState::Idle, cx), length(idle_ms, cx)));
            col = col.child(div().flex().items_center().gap(Space::MD).child(kit::icon(Icon::Idle, Tone::Tertiary, cx)).child(div().flex_1().child(kit::caption(count, cx))).child(kit::caption(time, cx)));
        }
        let shown = self.show_hours;
        let toggle = kit::button("hist-hours", Some(if shown { Icon::ChevronUp } else { Icon::ChevronDown }), t(cx, if shown { "x2.tl.hideHours" } else { "x2.tl.showHours" }), ButtonKind::Secondary, true, cx).on_click(cx.listener(|this, _, _, cx| {
            this.show_hours = !this.show_hours;
            cx.notify();
        }));
        col = col.child(div().flex().child(toggle));
        match data.span.filter(|_| shown) {
            Some(span) => col.child(ruler(span, cx)).child(self.lanes_list("history-hours", (0..data.lanes.len()).collect(), true, cx)),
            None => col,
        }
    }
}
