use super::model_opts::OptRow;
use super::view::{ChangesView, Menu};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Tone};
use crate::ui::tokens::{Size, Space};
use crate::vm::status::Status;
use core_vm::diff::DiffLayout;
use gpui::{AnyElement, Context, MouseButton, SharedString, div, prelude::*};

impl ChangesView {
    pub(super) fn diff_controls(&self, cx: &mut Context<Self>) -> AnyElement {
        let layout = self.state.opts.layout;
        let seg = kit::segmented(cx)
            .child(
                kit::segment("chg-lay-i", t(cx, "diff.layout.inline"), layout == DiffLayout::Inline, cx)
                    .on_click(cx.listener(|this, _, _, cx| this.set_layout(DiffLayout::Inline, cx))),
            )
            .child(
                kit::segment("chg-lay-s", t(cx, "diff.layout.split"), layout == DiffLayout::Split, cx)
                    .on_click(cx.listener(|this, _, _, cx| this.set_layout(DiffLayout::Split, cx))),
            );
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(Space::XS)
            .child(seg)
            .child(
                kit::toggle_button("chg-opts-btn", Icon::Gear, self.menu == Some(Menu::Options), cx)
                    .tooltip(kit::tip(t(cx, "diff.opt.title")))
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_options(cx))),
            )
            .into_any_element()
    }

    pub(super) fn options_layer(&self, cx: &mut Context<Self>) -> AnyElement {
        let mut list = div().id("chg-opts").flex().flex_col().max_h(Size::PALETTE_LIST * 1.4).overflow_y_scroll();
        for (ix, row) in self.option_list(cx).into_iter().enumerate() {
            match row {
                OptRow::Section(key) => list = list.child(kit::menu_section(t(cx, key), cx)),
                OptRow::Note(key) => list = list.child(kit::caption(t(cx, key), cx).flex_none().px(Space::MD)),
                OptRow::Item(it) => {
                    let action = it.action;
                    let tone = if it.enabled { Tone::Accent } else { Tone::Tertiary };
                    let lead = if it.checked == Some(true) { kit::icon(Icon::Check, tone, cx).into_any_element() } else { div().w(Size::ICON).flex_none().into_any_element() };
                    let mut el = kit::menu_item(("chg-opt", ix), self.opt_ix == Some(ix), cx).flex_none().child(lead).child(kit::truncate(t(cx, it.label)));
                    if !it.hint.is_empty() {
                        el = el.child(kit::caption(SharedString::from(it.hint), cx));
                    }
                    el = if it.enabled { el.on_click(cx.listener(move |this, _, _, cx| this.run_option(action, cx))) } else { el.opacity(0.45) };
                    list = list.child(el);
                }
            }
        }
        let pop = kit::popover(cx)
            .absolute()
            .top(Size::PANE_HEAD)
            .right(Space::XL)
            .w(Size::CARD_MAX / 2.0)
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(list);
        let backdrop = div().absolute().inset_0().on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                this.menu = None;
                this.opt_ix = None;
                cx.notify();
            }),
        );
        div().absolute().inset_0().child(backdrop).child(pop).into_any_element()
    }

    pub(super) fn opts_note(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let hidden = self.state.diff.hidden_imports;
        let hint = self.hint_text(cx);
        if !self.state.locked() && !self.state.diff.lossy && hidden == 0 && hint.is_none() {
            return None;
        }
        let mut row = div().flex().flex_none().items_center().gap(Space::SM).px(Space::MD).py(Space::XXS);
        if let Some(text) = hint {
            row = row.child(kit::tone_chip(Some(Icon::Info), text, Tone::Status(Status::Waiting), cx));
        }
        if hidden > 0 {
            row = row.child(kit::tone_chip(Some(Icon::Info), t_args(cx, "diff.imports.hidden", &[("count", hidden.to_string())]), Tone::Secondary, cx));
        }
        if self.state.locked() {
            row = row.child(kit::caption(t(cx, "diff.ws.locked"), cx));
        }
        if self.state.diff.lossy {
            row = row.child(kit::caption(t(cx, "changes.block.encoding"), cx));
        }
        Some(row.into_any_element())
    }
}
