use super::head_fit::{FitSlot, chips_in_menu, crumb_free, icons_only, tight, tools_in_menu};
use super::layout::{Group, TabId, TabKind, ViewMode};
use super::pane::{TabInfo, header_left, mode_label};
use super::view::{WorkspaceEvent, WorkspaceView};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Tone};
use crate::ui::shape;
use crate::ui::theme::theme;
use crate::ui::tokens::Space;
use crate::ui::tokens::shell::PaneHead;
use crate::vm::status::Status;
use gpui::{App, Context, Div, ElementId, FontWeight, Hsla, SharedString, Stateful, canvas, div, prelude::*};

pub fn term_header(cx: &App) -> Div {
    div()
        .h(shape::pane_head_h(cx))
        .flex_none()
        .flex()
        .items_center()
        .gap(Space::SM)
        .pl(PaneHead::PAD_LEFT)
        .pr(PaneHead::PAD_RIGHT)
        .overflow_hidden()
        .whitespace_nowrap()
        .text_size(PaneHead::TEXT)
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme(cx).ink_muted)
}

pub fn head_pill(id: impl Into<ElementId>, ic: Option<Icon>, label: impl Into<SharedString>, color: Hsla, cx: &App) -> Stateful<Div> {
    pill(id, ic, label.into(), color, false, cx)
}

pub fn fold_pill(id: impl Into<ElementId>, ic: Icon, label: SharedString, color: Hsla, bare: bool, cx: &App) -> Stateful<Div> {
    pill(id, Some(ic), label, color, bare, cx)
}

fn pill(id: impl Into<ElementId>, ic: Option<Icon>, label: SharedString, color: Hsla, bare: bool, cx: &App) -> Stateful<Div> {
    let d = div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .gap(Space::XS)
        .h(PaneHead::BADGE_H)
        .px(PaneHead::BADGE_PAD_X)
        .rounded_full()
        .border_1()
        .border_color(color.opacity(0.3))
        .bg(color.opacity(0.14))
        .text_color(color)
        .text_size(PaneHead::BADGE_TEXT)
        .line_height(PaneHead::BADGE_H)
        .whitespace_nowrap()
        .children(ic.map(|i| kit::icon(i, Tone::Tertiary, cx).size(PaneHead::BADGE_TEXT).text_color(color)));
    if bare && ic.is_some() { d.tooltip(kit::tip(label)) } else { d.child(label) }
}

pub fn status_pill(id: impl Into<ElementId>, status: Status, cx: &App) -> Stateful<Div> {
    head_pill(id, Some(status.icon()), t(cx, status.key()), Tone::Status(status).color(theme(cx)), cx)
}

fn mode_cell(id: impl Into<ElementId>, label: SharedString, glyph: Option<Icon>, on: bool, cx: &App) -> Stateful<Div> {
    let th = theme(cx);
    let (hover, fill) = (th.extra.tab_hover, th.extra.tab_active_unfocused);
    let d = div().id(id).flex().flex_none().items_center().h(PaneHead::BADGE_H).px(PaneHead::BADGE_PAD_X).rounded_full().text_size(PaneHead::BADGE_TEXT).cursor_pointer();
    let d = match glyph {
        Some(i) => d.child(kit::icon(i, Tone::Tertiary, cx).size(PaneHead::BADGE_TEXT).text_color(if on { th.ink } else { th.ink_muted })),
        None => d.child(label),
    };
    if on { d.bg(fill).text_color(th.ink) } else { d.text_color(th.ink_muted).hover(move |s| s.bg(hover)) }
}

#[derive(Clone, Copy)]
enum Part {
    Crumb,
    Right,
    Inner,
    Tail,
}

fn probe(slot: FitSlot, part: Part) -> impl IntoElement {
    canvas(
        move |b, _, cx| {
            let w = f32::from(b.size.width);
            let mut f = slot.get();
            match part {
                Part::Crumb => f.crumb = w,
                Part::Right => f.right = w,
                Part::Inner => f.inner = w,
                Part::Tail => f.tail = w,
            }
            let changed = matches!(part, Part::Tail) && f.settle(f32::from(Space::XS), f32::from(PaneHead::CRUMB_MIN));
            slot.set(f);
            if changed {
                cx.refresh_windows();
            }
        },
        |_, _, _, _| (),
    )
    .absolute()
    .size_full()
}

impl WorkspaceView {
    fn fit_slot(&mut self, tab: TabId) -> FitSlot {
        self.head_fit.entry(tab).or_default().clone()
    }

    pub fn head_level(&self, tab: TabId) -> u8 {
        self.head_fit.get(&tab).map_or(0, |s| s.get().level)
    }

    pub(super) fn render_head(&mut self, g: usize, group: &Group, infos: &[TabInfo], bg: Option<Hsla>, cx: &mut Context<Self>) -> Div {
        let mut header = term_header(cx).debug_selector(move || format!("ws.head.{g}"));
        if let Some(bg) = bg {
            header = header.bg(bg);
        }
        if let (Some(tab), Some(info)) = (group.active_tab(), infos.get(group.active)) {
            match (&tab.kind, info.status) {
                (TabKind::Session(sid), Some(status)) => {
                    let (sid, mode) = (sid.clone(), tab.mode);
                    header = self.session_head(header, g, tab.id, &sid, mode, status, info, cx);
                }
                _ => header = header.child(header_left(info, cx).flex_1()),
            }
        }
        if self.in_focus_mode() && g == self.layout.focused {
            let ink = theme(cx).ink_muted;
            header = header.child(
                head_pill(("focus-exit", g), Some(Icon::Focus), t(cx, "ws.focus.exit"), ink, cx)
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, window, cx| this.toggle_focus_mode(window, cx))),
            );
        }
        header
    }

    #[allow(clippy::too_many_arguments)]
    fn session_head(&mut self, header: Div, g: usize, id: TabId, sid: &str, mode: ViewMode, status: Status, info: &TabInfo, cx: &mut Context<Self>) -> Div {
        let slot = self.fit_slot(id);
        let level = slot.get().level;
        let bare = icons_only(level);
        let chips = self.agent_chips(sid, cx);
        let mut crumb = header_left(info, cx).debug_selector(move || format!("ws.head.{g}.crumb")).flex_1().relative().child(probe(slot.clone(), Part::Crumb));
        if !crumb_free(level) {
            crumb = crumb.min_w(PaneHead::CRUMB_MIN);
        }
        let mut inner =
            div().debug_selector(move || format!("ws.head.{g}.inner")).relative().flex().flex_none().items_center().gap(Space::XS).child(probe(slot.clone(), Part::Inner));
        if let (false, Some(n)) = (chips_in_menu(level), info.changes) {
            let (sid, review_sid) = (sid.to_owned(), sid.to_owned());
            let label = t_args(cx, "pane.viewChanges", &[("count", n.to_string())]);
            let ink = theme(cx).ink_muted;
            inner = inner
                .child(
                    fold_pill(("pane-changes", id.0), Icon::Diff, label, ink, bare, cx)
                        .cursor_pointer()
                        .on_click(cx.listener(move |_, _, _, cx| cx.emit(WorkspaceEvent::ViewDiff(sid.clone())))),
                )
                .child(
                    fold_pill(("pane-review", id.0), Icon::Codex, t(cx, "pane.review"), ink, bare, cx)
                        .debug_selector(move || format!("ws.head.{g}.review"))
                        .cursor_pointer()
                        .on_click(cx.listener(move |_, _, _, cx| cx.emit(WorkspaceEvent::Review(review_sid.clone())))),
                );
        }
        let status_el = status_pill(("pane-status", id.0), status, cx);
        inner = inner.children(self.clash_chip(id, sid, bare, cx));
        if let Some(chips) = &chips {
            inner = inner.children(self.agent_items(id, sid, chips, level, cx));
        }
        let lead = div().debug_selector(move || format!("ws.head.{g}.lead")).flex().min_w_0().overflow_hidden().child(inner);
        let mut tail = div().relative().flex().flex_none().items_center().gap(Space::XS).child(probe(slot.clone(), Part::Tail));
        if crate::vm::adopt::is_external(cx, sid) {
            let adopt = sid.to_owned();
            let ink = theme(cx).accent;
            tail = tail.child(
                fold_pill(("pane-adopt", id.0), Icon::Jump, t(cx, "adopt.open"), ink, bare, cx)
                    .debug_selector(move || format!("ws.head.{g}.adopt"))
                    .tooltip(kit::tip(t(cx, "adopt.tip")))
                    .cursor_pointer()
                    .on_click(cx.listener(move |_, _, _, cx| crate::vm::channels::publish(crate::vm::adopt::ASK_EVENT, serde_json::json!(adopt), cx))),
            );
        }
        tail = tail.child(status_el.debug_selector(move || format!("ws.head.{g}.status")));
        if tools_in_menu(level) && chips.is_some() {
            tail = tail.child(self.more_button(g, id, sid, info.changes, level, cx));
        }
        tail = tail.child(self.mode_switch(g, id, mode, tight(level), cx));
        let right = div()
            .id(("agent-bar", id.0))
            .debug_selector(move || format!("ws.head.{g}.agent"))
            .relative()
            .flex()
            .min_w_0()
            .overflow_hidden()
            .items_center()
            .gap(Space::XS)
            .child(probe(slot, Part::Right))
            .child(lead)
            .child(tail);
        header.child(crumb).child(right)
    }

    fn mode_switch(&self, g: usize, id: TabId, mode: ViewMode, glyphs: bool, cx: &mut Context<Self>) -> Stateful<Div> {
        let (term_l, chat_l, chat_on) = mode_label(mode, cx);
        let tip = kit::tip(t_args(cx, "pane.modeTip", &[("key", "Ctrl+Alt+V".to_owned())]));
        let (term_i, chat_i) = if glyphs { (Some(Icon::Terminal), Some(Icon::Chat)) } else { (None, None) };
        div()
            .id(("pane-mode", id.0))
            .debug_selector(move || format!("ws.head.{g}.mode"))
            .flex()
            .flex_none()
            .items_center()
            .tooltip(tip)
            .child(mode_cell(("seg-term", id.0), term_l, term_i, !chat_on, cx).on_click(cx.listener(move |this, _, w, cx| this.set_mode(id, ViewMode::Terminal, w, cx))))
            .child(mode_cell(("seg-chat", id.0), chat_l, chat_i, chat_on, cx).on_click(cx.listener(move |this, _, w, cx| this.set_mode(id, ViewMode::Chat, w, cx))))
    }
}
