use super::layout::{Group, TabKind, ViewMode};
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
use gpui::{App, Context, Div, ElementId, FontWeight, Hsla, SharedString, Stateful, div, prelude::*};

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
    div()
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
        .children(ic.map(|i| kit::icon(i, Tone::Tertiary, cx).size(PaneHead::BADGE_TEXT).text_color(color)))
        .child(label.into())
}

pub fn status_pill(id: impl Into<ElementId>, status: Status, cx: &App) -> Stateful<Div> {
    head_pill(id, Some(status.icon()), t(cx, status.key()), Tone::Status(status).color(theme(cx)), cx)
}

fn mode_cell(id: impl Into<ElementId>, label: SharedString, on: bool, cx: &App) -> Stateful<Div> {
    let th = theme(cx);
    let (hover, fill) = (th.extra.tab_hover, th.extra.tab_active_unfocused);
    let d =
        div().id(id).flex().flex_none().items_center().h(PaneHead::BADGE_H).px(PaneHead::BADGE_PAD_X).rounded_full().text_size(PaneHead::BADGE_TEXT).cursor_pointer().child(label);
    if on { d.bg(fill).text_color(th.ink) } else { d.text_color(th.ink_muted).hover(move |s| s.bg(hover)) }
}

impl WorkspaceView {
    pub(super) fn render_head(&mut self, g: usize, group: &Group, infos: &[TabInfo], bg: Option<Hsla>, cx: &mut Context<Self>) -> Div {
        let mut header = term_header(cx).debug_selector(move || format!("ws.head.{g}"));
        if let Some(bg) = bg {
            header = header.bg(bg);
        }
        if let (Some(tab), Some(info)) = (group.active_tab(), infos.get(group.active)) {
            header = header.child(header_left(info, cx).flex_1());
            if let (TabKind::Session(sid), Some(status)) = (&tab.kind, info.status) {
                let (term_l, chat_l, chat_on) = mode_label(tab.mode, cx);
                let id = tab.id;
                let mut right = div().id(("agent-bar", id.0)).debug_selector(move || format!("ws.head.{g}.agent")).flex().flex_none().items_center().gap(Space::XS);
                if let Some(n) = info.changes {
                    let sid = sid.clone();
                    let ink = theme(cx).ink_muted;
                    right = right.child(
                        head_pill(("pane-changes", id.0), Some(Icon::Diff), t_args(cx, "pane.viewChanges", &[("count", n.to_string())]), ink, cx)
                            .cursor_pointer()
                            .on_click(cx.listener(move |_, _, _, cx| cx.emit(WorkspaceEvent::ViewDiff(sid.clone())))),
                    );
                }
                right = right.children(self.clash_chip(id, sid, cx)).child(status_pill(("pane-status", id.0), status, cx));
                right = right.children(self.agent_items(id, sid, cx));
                let tip = kit::tip(t_args(cx, "pane.modeTip", &[("key", "Ctrl+Alt+V".to_owned())]));
                right = right.child(
                    div()
                        .id(("pane-mode", id.0))
                        .flex()
                        .flex_none()
                        .items_center()
                        .tooltip(tip)
                        .child(mode_cell(("seg-term", id.0), term_l, !chat_on, cx).on_click(cx.listener(move |this, _, w, cx| this.set_mode(id, ViewMode::Terminal, w, cx))))
                        .child(mode_cell(("seg-chat", id.0), chat_l, chat_on, cx).on_click(cx.listener(move |this, _, w, cx| this.set_mode(id, ViewMode::Chat, w, cx)))),
                );
                header = header.child(right);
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
}
