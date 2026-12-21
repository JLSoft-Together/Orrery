use super::view::RailView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Tone};
use crate::ui::theme::theme;
use crate::ui::tokens::shell::AppRail;
use crate::ui::tokens::{Size, Space, Type};
use crate::vm::notify::clip;
use crate::vm::orbit::ts;
use crate::vm::tree::{age_label, session_status, session_title};
use gpui::{AnyElement, Context, FontWeight, Pixels, Point, SharedString, Window, div, point, prelude::*};
use std::time::Duration;

pub const PEEK_DELAY: Duration = Duration::from_millis(400);
pub const PEEK_GRACE: Duration = Duration::from_millis(120);
pub const PEEK_TEXT_MAX: usize = 120;

#[derive(Clone, Debug, PartialEq)]
pub struct Peek {
    pub id: String,
    pub at: Point<Pixels>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PeekFacts {
    pub title: String,
    pub status: crate::vm::status::Status,
    pub tool: Option<String>,
    pub tool_secs: Option<i64>,
    pub waiting: Option<String>,
    pub note: Option<String>,
    pub since: Option<i64>,
    pub snoozed: bool,
}

impl RailView {
    pub fn peek(&self) -> Option<&Peek> {
        self.peek.as_ref()
    }

    pub fn show_peek(&mut self, id: &str, cx: &mut Context<Self>) {
        if self.renaming.is_some() || self.menu.is_some() {
            return;
        }
        self.peek = Some(Peek { id: id.to_owned(), at: point(AppRail::W + self.width(), self.mouse.y - Space::X4L) });
        cx.notify();
    }

    pub fn peek_facts(&self, id: &str, cx: &gpui::App) -> Option<PeekFacts> {
        let vm = self.vm.read(cx);
        let (_, s) = vm.state_of(id)?;
        let term = s.terminal(id)?;
        let main = s.main_agent(id);
        let now = jiff::Timestamp::now();
        let since = term.status_since.as_deref().or(term.last_activity_at.as_deref()).and_then(ts).map(|at| (now.as_second() - at.as_second()).max(0));
        Some(PeekFacts {
            title: session_title(term),
            status: session_status(term),
            tool: main.and_then(|a| a.current_tool.clone()),
            tool_secs: main.and_then(|a| a.current_tool_started_at.as_deref()).and_then(ts).map(|at| (now.as_second() - at.as_second()).max(0)),
            waiting: term.waiting_for.as_deref().filter(|w| !w.is_empty()).map(|w| clip(w, PEEK_TEXT_MAX)),
            note: vm.note_of(id).map(|n| clip(n, PEEK_TEXT_MAX)),
            since,
            snoozed: vm.is_snoozed(id),
        })
    }

    pub(super) fn hover_row(&mut self, id: &str, on: bool, cx: &mut Context<Self>) {
        if on {
            self.hover = Some(id.to_owned());
            let want = id.to_owned();
            self.hover_task = Some(cx.spawn(async move |this, cx| {
                cx.background_executor().timer(PEEK_DELAY).await;
                let _ = this.update(cx, |r, cx| {
                    if r.hover.as_deref() == Some(want.as_str()) {
                        r.show_peek(&want, cx);
                    }
                });
            }));
            return;
        }
        if self.hover.as_deref() == Some(id) {
            self.hover = None;
        }
        self.hover_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(PEEK_GRACE).await;
            let _ = this.update(cx, |r, cx| {
                let keep = r.peek_hovered || r.peek.as_ref().is_some_and(|p| r.hover.as_deref() == Some(p.id.as_str()));
                if !keep && r.peek.take().is_some() {
                    cx.notify();
                }
            });
        }));
    }

    pub(super) fn peek_layer(&self, _: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let p = self.peek.clone()?;
        let f = self.peek_facts(&p.id, cx)?;
        let th = theme(cx);
        let mut status = div().flex().items_center().gap(Space::SM).child(kit::status_badge(f.status, cx));
        if let Some(tool) = f.tool.clone().filter(|_| f.status == crate::vm::status::Status::Working) {
            let label = match f.tool_secs {
                Some(s) => format!("{tool} {}", age_label(s)),
                None => tool,
            };
            status = status.child(kit::tag(label, cx));
        }
        if f.snoozed {
            status = status.child(kit::icon(Icon::Snooze, Tone::Tertiary, cx));
        }
        let mut body = div()
            .flex()
            .flex_col()
            .gap(Space::SM)
            .p(Space::MD)
            .text_size(Type::SM)
            .child(div().text_size(Type::BASE).font_weight(FontWeight::SEMIBOLD).text_color(th.ink).child(SharedString::from(crate::vm::share::name(cx, &f.title))))
            .child(status);
        if let Some(w) = &f.waiting {
            body = body.child(kit::caption(t_args(cx, "rail.peek.waiting", &[("what", crate::vm::share::name(cx, w))]), cx));
        }
        if let Some(n) = &f.note {
            body = body.child(
                div()
                    .flex()
                    .items_start()
                    .gap(Space::SM)
                    .child(kit::icon(Icon::Comment, Tone::Tertiary, cx))
                    .child(div().flex_1().min_w_0().text_color(th.ink_muted).child(SharedString::from(crate::vm::share::name(cx, n)))),
            );
        }
        if let Some(s) = f.since {
            body = body.child(kit::caption(t_args(cx, "rail.peek.since", &[("age", age_label(s))]), cx));
        }
        let id = p.id.clone();
        body = body.child(kit::button_row().child(kit::button("peek-open", Some(Icon::Terminal), t(cx, "rail.menu.open"), ButtonKind::Secondary, true, cx).on_click(cx.listener(
            move |this, _, _, cx| {
                this.peek = None;
                this.open(id.clone(), cx);
            },
        ))));
        let card = div()
            .id("rail-peek")
            .w(Size::PEEK_W)
            .on_hover(cx.listener(|this, on: &bool, _, cx| {
                this.peek_hovered = *on;
                if !*on && this.hover.is_none() && this.peek.take().is_some() {
                    cx.notify();
                }
            }))
            .child(body);
        Some(kit::floating(p.at, Size::PEEK_W, card, cx))
    }
}
