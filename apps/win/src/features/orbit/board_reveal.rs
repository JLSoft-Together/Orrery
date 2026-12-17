use super::board_turn::{LastTurn, Reveal};
use super::view::OrbitView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Tone};
use crate::ui::shape::{self, Corner};
use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space, Type};
use crate::vm::machines::SessionRef;
use gpui::{AnyElement, Context, IntoElement, SharedString, div, prelude::*, px};

pub const BRANCH_MAX_W: f32 = 96.0;

pub fn turn_label_key(files: usize) -> &'static str {
    if files == 1 { "board.turn.one" } else { "board.turn.many" }
}

impl OrbitView {
    pub(super) fn reveal_line(&self, r: &SessionRef, reveal: Reveal, sk: &str, cx: &mut Context<Self>) -> AnyElement {
        let th = theme(cx);
        let (branch, turn) = match reveal {
            Reveal::Normal => (None, None),
            Reveal::Branch(b) => (Some(b), None),
            Reveal::Turn { branch, turn } => (branch, Some(turn)),
        };
        let mut line = div().flex().items_center().gap(Space::SM).min_w_0().overflow_hidden().text_size(Type::SM);
        if let Some(b) = branch {
            line = line.child(kit::icon(Icon::Branch, Tone::Tertiary, cx)).child(kit::truncate(SharedString::from(b)).flex_none().max_w(px(BRANCH_MAX_W)).text_color(th.ink_muted));
        }
        match turn {
            Some(tn) => line = self.turn_parts(line, r, &tn, sk, cx),
            None => line = line.child(div().flex_1()),
        }
        line.into_any_element()
    }

    fn turn_parts(&self, line: gpui::Div, r: &SessionRef, tn: &LastTurn, sk: &str, cx: &mut Context<Self>) -> gpui::Div {
        let th = theme(cx);
        let label = t_args(cx, turn_label_key(tn.files), &[("count", tn.files.to_string())]);
        let mut line = line.child(kit::truncate(label).text_color(th.ink_muted));
        if tn.added > 0 {
            line = line.child(div().flex_none().text_color(th.diff_add).child(SharedString::from(format!("+{}", tn.added))));
        }
        if tn.removed > 0 {
            line = line.child(div().flex_none().text_color(th.diff_del).child(SharedString::from(format!("-{}", tn.removed))));
        }
        let target = r.clone();
        let hover = th.hover;
        let button = div()
            .id(SharedString::from(format!("board-turn-{sk}")))
            .flex()
            .flex_none()
            .items_center()
            .gap(Space::XS)
            .h(Size::KBD)
            .px(Space::SM)
            .rounded(shape::radius(Corner::Tag, cx))
            .cursor_pointer()
            .hover(move |s| s.bg(hover))
            .text_color(th.ink)
            .tooltip(kit::tip(t(cx, "board.turn.viewTip")))
            .child(kit::icon(Icon::Diff, Tone::Secondary, cx))
            .child(t(cx, "board.turn.view"))
            .on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.open_turn_review(&target, cx);
            }));
        line.child(button)
    }
}
