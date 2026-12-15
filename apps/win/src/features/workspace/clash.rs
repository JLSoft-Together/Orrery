use super::layout::TabId;
use super::view::WorkspaceView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Tone};
use crate::ui::tokens::{Size, Space};
use crate::vm::clash::{clashes_for, summarize};
use crate::vm::status::Status;
use gpui::{AnyElement, Context, IntoElement, MouseButton, MouseDownEvent, Pixels, Point, div, prelude::*};

pub const CLASH_PATH_CHARS: usize = 44;

impl WorkspaceView {
    pub fn clash_count(&self, sid: &str, cx: &gpui::App) -> usize {
        clashes_for(&self.vm.read(cx).state, sid).len()
    }

    pub fn clash_open(&self) -> Option<&str> {
        self.clash_pop.as_ref().map(|(s, _)| s.as_str())
    }

    pub fn open_clash(&mut self, sid: &str, at: Point<Pixels>, cx: &mut Context<Self>) {
        self.clash_pop = Some((sid.to_owned(), at));
        cx.notify();
    }

    pub fn close_clash(&mut self, cx: &mut Context<Self>) {
        if self.clash_pop.take().is_some() {
            cx.notify();
        }
    }

    pub(super) fn clash_chip(&self, id: TabId, sid: &str, cx: &mut Context<Self>) -> Option<AnyElement> {
        let n = self.clash_count(sid, cx);
        if n == 0 {
            return None;
        }
        let sid = sid.to_owned();
        let chip = div()
            .id(("pane-clash", id.0))
            .cursor_pointer()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    if this.clash_open() == Some(sid.as_str()) { this.close_clash(cx) } else { this.open_clash(&sid, ev.position, cx) }
                }),
            )
            .child(kit::tone_chip(Some(Icon::Shield), t_args(cx, "pane.clash", &[("count", n.to_string())]), Tone::Status(Status::Waiting), cx));
        Some(chip.into_any_element())
    }

    pub(super) fn clash_layer(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (sid, at) = self.clash_pop.clone()?;
        let clashes = clashes_for(&self.vm.read(cx).state, &sid);
        if clashes.is_empty() {
            self.clash_pop = None;
            return None;
        }
        let names: Vec<String> = {
            let vm = self.vm.read(cx);
            clashes
                .iter()
                .map(|c| c.others.iter().map(|o| vm.state.terminal(o).map(crate::vm::tree::session_title).unwrap_or_else(|| o.clone())).collect::<Vec<_>>().join(", "))
                .collect()
        };
        let (shown, more) = summarize(&clashes);
        let mut body = div().flex().flex_col().gap(Space::XS).child(kit::menu_section(t(cx, "pane.clash.title"), cx));
        for (c, who) in shown.iter().zip(names.iter()) {
            body = body.child(
                div()
                    .flex()
                    .flex_col()
                    .px(Space::MD)
                    .py(Space::XS)
                    .child(kit::path_label(&c.path, CLASH_PATH_CHARS, cx))
                    .child(kit::caption(t_args(cx, "pane.clash.with", &[("who", who.clone())]), cx)),
            );
        }
        if more > 0 {
            body = body.child(div().px(Space::MD).child(kit::caption(t_args(cx, "pane.clash.more", &[("count", more.to_string())]), cx)));
        }
        let pop = kit::floating(at, Size::PEEK_W, body, cx);
        let layer = div().absolute().size_full().on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.close_clash(cx))).child(pop);
        Some(layer.into_any_element())
    }
}
