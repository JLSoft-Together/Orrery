use super::head::fold_pill;
use super::layout::TabId;
use super::view::WorkspaceView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Tone};
use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space};
use crate::vm::clash::{Clash, add_ignore, clashes_for, summarize, visible};
use crate::vm::prefs_store;
use crate::vm::status::Status;
use gpui::{AnyElement, Context, IntoElement, MouseButton, MouseDownEvent, Pixels, Point, div, prelude::*};

pub const CLASH_PATH_CHARS: usize = 44;

impl WorkspaceView {
    pub fn clashes(&self, sid: &str, cx: &gpui::App) -> Vec<Clash> {
        let ignored = prefs_store::try_get(cx).map(|p| p.clash_ignored.clone()).unwrap_or_default();
        visible(clashes_for(&self.vm.read(cx).state, sid), sid, &ignored)
    }

    pub fn clash_count(&self, sid: &str, cx: &gpui::App) -> usize {
        self.clashes(sid, cx).len()
    }

    pub fn ignore_clash(&mut self, sid: &str, path: &str, cx: &mut Context<Self>) {
        prefs_store::update(cx, |p| add_ignore(&mut p.clash_ignored, sid, path));
        cx.notify();
    }

    pub fn clash_worktree(&mut self, sid: &str, cx: &mut Context<Self>) {
        let cwd = self.vm.read(cx).state.terminal(sid).and_then(|t| t.cwd.clone());
        self.clash_pop = None;
        if let Some(cwd) = cwd {
            cx.emit(super::view::WorkspaceEvent::NewInRepo(cwd));
        }
        cx.notify();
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

    pub(super) fn clash_chip(&self, id: TabId, sid: &str, bare: bool, cx: &mut Context<Self>) -> Option<AnyElement> {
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
            .child(fold_pill(
                ("pane-clash-pill", id.0),
                Icon::Shield,
                t_args(cx, "pane.clash", &[("count", n.to_string())]),
                Tone::Status(Status::Waiting).color(theme(cx)),
                bare,
                cx,
            ));
        Some(chip.into_any_element())
    }

    pub(super) fn clash_layer(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (sid, at) = self.clash_pop.clone()?;
        let clashes = self.clashes(&sid, cx);
        if clashes.is_empty() {
            self.clash_pop = None;
            return None;
        }
        let names: Vec<String> = {
            let vm = self.vm.read(cx);
            clashes
                .iter()
                .map(|c| c.others.iter().map(|o| crate::vm::share::name(cx, &vm.state.terminal(o).map(crate::vm::tree::session_title).unwrap_or_else(|| o.clone()))).collect::<Vec<_>>().join(", "))
                .collect()
        };
        let (shown, more) = summarize(&clashes);
        let mut body = div().flex().flex_col().gap(Space::XS).child(kit::menu_section(t(cx, "pane.clash.title"), cx));
        for (i, (c, who)) in shown.iter().zip(names.iter()).enumerate() {
            let (s2, path) = (sid.clone(), c.path.clone());
            body = body.child(
                div()
                    .flex()
                    .items_center()
                    .gap(Space::SM)
                    .px(Space::MD)
                    .py(Space::XS)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(kit::path_label(&c.path, CLASH_PATH_CHARS, cx))
                            .child(kit::caption(t_args(cx, "pane.clash.with", &[("who", who.clone())]), cx)),
                    )
                    .child(
                        kit::icon_button(("clash-ignore", i), Icon::Close, cx)
                            .tooltip(kit::tip(t(cx, "agent.clash.ignore")))
                            .on_click(cx.listener(move |this, _, _, cx| this.ignore_clash(&s2, &path, cx))),
                    ),
            );
        }
        if more > 0 {
            body = body.child(div().px(Space::MD).child(kit::caption(t_args(cx, "pane.clash.more", &[("count", more.to_string())]), cx)));
        }
        let s3 = sid.clone();
        body = body.child(kit::rule(cx).my(Space::XS)).child(
            kit::menu_item("clash-worktree", false, cx)
                .child(kit::icon(Icon::Branch, Tone::Secondary, cx))
                .child(kit::truncate(t(cx, "agent.clash.worktree")))
                .on_click(cx.listener(move |this, _, _, cx| this.clash_worktree(&s3, cx))),
        );
        let pop = kit::floating(at, Size::PEEK_W, body, cx);
        let layer = div().absolute().size_full().on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.close_clash(cx))).child(pop);
        Some(layer.into_any_element())
    }
}
