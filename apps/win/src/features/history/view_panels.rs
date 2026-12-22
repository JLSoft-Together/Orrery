use super::feed::resume_reason;
use super::model::SessionRow;
use super::unused::{UNUSED_MAX, Unused, unused};
use super::view::{HistoryEvent, HistoryView};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, ButtonSize, RowFn, Tone, VirtualList};
use crate::ui::tokens::{Size, Space};
use crate::vm::fold::matches;
use crate::vm::heatmap::heat_level;
use crate::vm::launch::{LaunchAgent, LaunchRequest};
use core_vm::history::tool_stats::{UnusedKind, UnusedScope};
use gpui::{AnyElement, App, Context, Div, ElementId, SharedString, Stateful, WeakEntity, div, prelude::*};
use std::collections::HashSet;
use std::rc::Rc;

pub(super) const LIST_ROWS: usize = 14;

pub(super) fn box_height(count: usize, row: gpui::Pixels, max_rows: usize) -> gpui::Pixels {
    row * count.clamp(1, max_rows) as f32
}

pub(super) fn link(id: impl Into<ElementId>, label: SharedString, enabled: bool, cx: &App) -> Stateful<Div> {
    kit::button_sized(id, None, label, ButtonKind::Ghost, ButtonSize::Xs, enabled, cx)
}

pub(super) fn resume_request(id: &str, cwd: &str, provider: &str) -> Option<LaunchRequest> {
    let mut req = LaunchRequest::local(Some(cwd.to_owned()), LaunchAgent::parse(provider)?);
    req.resume = Some(id.to_owned());
    req.command()?;
    Some(req)
}

pub(super) fn resume_slot(ix: usize, id: &str, cwd: Option<&str>, provider: Option<&str>, running: bool, view: WeakEntity<HistoryView>, cx: &App) -> Div {
    let request = cwd.zip(provider).and_then(|(c, p)| resume_request(id, c, p));
    let reason = resume_reason(id, cwd, running).or_else(|| provider.is_none().then_some("x2.resume.noProvider"));
    let enabled = reason.is_none() && request.is_some();
    let button = link(("hist-resume", ix), t(cx, "x2.resume"), enabled, cx);
    let button = match request.filter(|_| enabled) {
        Some(req) => button.on_click(move |_, _, cx| {
            let _ = view.update(cx, |_, cx| cx.emit(HistoryEvent::Resume(Box::new(req.clone()))));
        }),
        None => button,
    };
    div().flex().flex_none().items_center().gap(Space::XS).children(reason.map(|r| kit::caption(t(cx, r), cx))).child(button)
}

impl HistoryView {
    pub(super) fn feed_note(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.feed_failed {
            let retry = link("hist-feed-retry", t(cx, "x2.retry"), true, cx).on_click(cx.listener(|this, _, _, cx| this.ask_feed(cx)));
            Some(kit::banner(Icon::Error, crate::vm::status::Status::Error, cx).child(div().flex_1().min_w_0().child(t(cx, "x2.feed.failed"))).child(retry).into_any_element())
        } else if !self.loaded(cx) {
            Some(kit::notice(t(cx, "x2.feed.loading"), cx).into_any_element())
        } else {
            None
        }
    }

    pub(super) fn stats(&self, cx: &App) -> Div {
        let d = &self.data;
        div()
            .flex()
            .flex_wrap()
            .gap(Space::MD)
            .child(kit::stat(t(cx, "history.stat.sessions"), d.total_sessions.to_string(), cx))
            .child(kit::stat(t(cx, "history.stat.hours"), format!("{:.1}", d.total_minutes as f64 / 60.0), cx))
            .child(kit::stat(t(cx, "history.stat.calls"), d.total_calls.to_string(), cx))
    }

    pub(super) fn heat(&self, cx: &App) -> Div {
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

    pub(super) fn tools(&self, cx: &App) -> Div {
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
                    .child(kit::cell(Size::COL_SM).child(s.errors.map_or_else(|| "-".to_owned(), |e| e.to_string())))
                    .child(kit::bar(s.calls as f32 / max as f32, Tone::Secondary, cx)),
            );
        }
        if self.data.tools.is_empty() {
            col = col.child(kit::caption(t(cx, if self.data.core_tools { "x2.tools.none" } else { "history.noTools" }), cx));
        }
        col
    }

    pub fn unused(&self, cx: &App) -> Unused {
        let stats = self.vm.read(cx).host.history.tool_stats.as_ref();
        unused(&self.inventory, stats, self.feed_failed)
    }

    pub(super) fn unused_panel(&self, cx: &mut Context<Self>) -> Div {
        let col = kit::section(t(cx, "x2.unused.title"), cx).debug_selector(|| "page.history.unused".into());
        match self.unused(cx) {
            Unused::Loading => col.child(kit::shimmer(2, cx)),
            Unused::Failed => col.child(
                div()
                    .flex()
                    .items_center()
                    .gap(Space::MD)
                    .child(kit::caption(t(cx, "x2.unused.failed"), cx))
                    .child(link("hist-unused-retry", t(cx, "x2.retry"), true, cx).on_click(cx.listener(|this, _, _, cx| {
                        this.ask_inventory(cx);
                        cx.notify();
                    }))),
            ),
            Unused::NoInventory => col.child(kit::caption(t(cx, "x2.unused.noInventory"), cx)),
            Unused::NoStats => col.child(kit::caption(t(cx, "x2.unused.noStats"), cx)),
            Unused::Items(items) if items.is_empty() => col.child(kit::caption(t(cx, "x2.unused.all"), cx)),
            Unused::Items(items) => {
                let mut col = col.child(kit::caption(t_args(cx, "x2.unused.note", &[("n", items.len().to_string())]), cx));
                for (i, item) in items.iter().take(UNUSED_MAX).enumerate() {
                    let kind = if item.kind == UnusedKind::Mcp { "x2.unused.kind.mcp" } else { "x2.unused.kind.skill" };
                    let scope = if item.scope == UnusedScope::User { "x2.unused.scope.user" } else { "x2.unused.scope.project" };
                    col = col.child(
                        kit::table_row(("hist-unused", i), false, cx)
                            .child(div().flex_1().min_w_0().child(kit::truncate(SharedString::from(crate::vm::share::name(cx, &item.name)))))
                            .child(kit::cell(Size::COL_SM).child(t(cx, kind)))
                            .child(kit::cell(Size::COL_SM).child(t(cx, scope))),
                    );
                }
                col.children((items.len() > UNUSED_MAX).then(|| kit::caption(t_args(cx, "x2.unused.more", &[("n", (items.len() - UNUSED_MAX).to_string())]), cx)))
            }
        }
    }

    pub fn shown(&self) -> Vec<SessionRow> {
        if self.query.is_empty() {
            return self.data.sessions.clone();
        }
        self.data.all.iter().filter(|s| matches(&self.query, &s.folded)).take(super::model::RECENT_MAX).cloned().collect()
    }

    pub(super) fn sessions(&self, cx: &mut Context<Self>) -> Div {
        let col = kit::section(t(cx, "history.recent"), cx);
        let shown = Rc::new(self.shown());
        if shown.is_empty() {
            return col.child(kit::caption(t(cx, "history.noMatch"), cx));
        }
        let live: Rc<HashSet<String>> = Rc::new(self.data.all.iter().filter(|r| r.live).filter_map(|r| r.session_id.clone()).collect());
        let view = cx.entity().downgrade();
        let count = shown.len();
        let row: RowFn = Rc::new(move |ix, _, _, _, cx| {
            let Some(s) = shown.get(ix) else { return div().into_any_element() };
            let when = s.minutes.map_or_else(|| "-".to_owned(), |m| t_args(cx, "history.minutes", &[("n", m.to_string())]).to_string());
            let open = |label: &str, cx: &App| {
                let (view, id) = (view.clone(), s.id.clone());
                link(("hist-open", ix), t(cx, label), true, cx).on_click(move |_, _, cx| {
                    let _ = view.update(cx, |_, cx| cx.emit(HistoryEvent::OpenSession(id.clone())));
                })
            };
            let actions = div().flex().flex_none().items_center().gap(Space::XS);
            let actions = if s.live {
                actions.child(open("history.open", cx))
            } else {
                let sid = s.session_id.clone().unwrap_or_else(|| s.id.clone());
                let running = live.contains(&sid);
                actions
                    .children(s.in_state.then(|| open("history.view", cx)))
                    .child(resume_slot(ix, &sid, s.cwd.as_deref(), s.provider, running, view.clone(), cx))
            };
            div()
                .flex()
                .flex_1()
                .min_w_0()
                .items_center()
                .gap(Space::MD)
                .child(kit::status_icon(s.status, cx))
                .child(div().flex_1().min_w_0().child(kit::truncate(SharedString::from(crate::vm::share::name(cx, &s.title)))))
                .child(kit::cell(Size::COL_MD).child(kit::caption(SharedString::from(crate::vm::share::name(cx, &s.project)), cx)))
                .child(kit::cell(Size::COL_SM).child(kit::caption(SharedString::from(when), cx)))
                .child(actions)
                .into_any_element()
        });
        let list = VirtualList::new("history-recent", count, Size::ROW, self.scrolls.recent.clone(), row);
        col.child(div().h(box_height(count, Size::ROW, LIST_ROWS)).child(list))
    }
}
