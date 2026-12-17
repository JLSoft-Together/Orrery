use super::ops::Popup;
use super::stash::StashOp;
use super::view::LogView;
use crate::ui::i18n::{I18n, t};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Tone};
use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space};
use crate::vm::git_remote::StashItem;
use crate::vm::status::Status;
use core_vm::git_view::{short_date, stash_title};
use gpui::{AnyElement, Context, KeyDownEvent, MouseButton, SharedString, deferred, div, prelude::*};

impl LogView {
    pub(super) fn stash_button(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.state.root.as_ref()?;
        let view = cx.entity();
        let n = self.ops.stash.items.len();
        let button = kit::Button::icon_only("log-stash", Icon::Queue, t(cx, "log.stash.title"))
            .focus(self.ops.stash.button.clone())
            .on_click(move |window, cx| view.update(cx, |v, cx| v.toggle_stash(window, cx)));
        let slot = div()
            .id("log-stash-slot")
            .flex()
            .flex_none()
            .items_center()
            .gap(Space::XS)
            .tooltip(kit::tip(t(cx, "log.stash.title")))
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, _| this.ops.press_trigger(Popup::Stash)))
            .child(button)
            .children((n > 0).then(|| kit::tag(n.to_string(), cx)));
        Some(slot.into_any_element())
    }

    fn stash_row(&self, ix: usize, s: &StashItem, cx: &mut Context<Self>) -> AnyElement {
        let th = theme(cx).clone();
        let free = self.ops.busy.is_none();
        let when = short_date(s.time * 1000, cx.global::<I18n>().locale().as_str(), &super::view::zone());
        let place = if s.branch.is_empty() { when } else { format!("{}, {when}", s.branch) };
        let title = SharedString::from(stash_title(&s.message, s.index));
        let act = |id: &'static str, key: &str, kind: ButtonKind, op: StashOp, cx: &mut Context<Self>| {
            let hash = s.hash.clone();
            kit::button((id, ix), None, t(cx, key), kind, free, cx)
                .h(Size::SEG)
                .px(Space::MD)
                .when(free, |b| b.on_click(cx.listener(move |this, _, _, cx| this.run_stash(op, &hash, cx))))
        };
        let buttons = div()
            .flex()
            .items_center()
            .gap(Space::SM)
            .child(act("log-stash-apply", "log.stash.apply", ButtonKind::Secondary, StashOp::Apply, cx))
            .child(act("log-stash-pop", "log.stash.pop", ButtonKind::Secondary, StashOp::Pop, cx))
            .child(div().flex_1())
            .child(act("log-stash-drop", "log.stash.drop", ButtonKind::Ghost, StashOp::Drop, cx).when(free, |b| b.text_color(th.error)));
        div()
            .id(("log-stash-row", ix))
            .flex()
            .flex_col()
            .flex_none()
            .gap(Space::XS)
            .p(Space::MD)
            .rounded(crate::ui::shape::radius(crate::ui::shape::Corner::Control, cx))
            .when(ix == self.ops.stash.active, |d| d.bg(th.fill_strong))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| {
                    this.ops.stash.active = ix;
                    cx.notify();
                }),
            )
            .child(
                div()
                    .id(("log-stash-title", ix))
                    .flex()
                    .items_center()
                    .gap(Space::SM)
                    .tooltip(kit::tip(title.clone()))
                    .child(kit::body(title, cx).flex_1().min_w_0().truncate().text_color(th.ink))
                    .children(s.untracked.then(|| kit::tag(t(cx, "log.stash.untracked"), cx).flex_none())),
            )
            .child(kit::caption(SharedString::from(place), cx))
            .child(buttons)
            .into_any_element()
    }

    pub(super) fn stash_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let s = &self.ops.stash;
        if !s.open {
            return None;
        }
        let list: AnyElement = if s.items.is_empty() {
            let key = if s.loading { "log.stash.loading" } else { "log.stash.empty" };
            kit::caption(t(cx, key), cx).p(Space::MD).into_any_element()
        } else {
            let rows: Vec<AnyElement> = s.items.iter().enumerate().map(|(i, it)| self.stash_row(i, it, cx)).collect();
            div().id("log-stash-list").flex().flex_col().gap(Space::XXS).max_h(Size::PALETTE_LIST).overflow_y_scroll().track_scroll(&s.scroll).children(rows).into_any_element()
        };
        let note = s.note.as_ref().map(|n| {
            let (ic, tone) = if n.failed { (Icon::Error, Tone::Status(Status::Error)) } else { (Icon::Done, Tone::Status(Status::Done)) };
            div().flex().items_start().gap(Space::SM).p(Space::MD).child(kit::icon(ic, tone, cx).flex_none()).child(div().flex_1().min_w_0().child(kit::body(n.text.clone(), cx)))
        });
        let panel = kit::popover(cx)
            .id("log-stash-menu")
            .absolute()
            .top(Size::PANE_HEAD)
            .right(Space::MD)
            .w(Size::TOAST_W)
            .track_focus(&s.focus)
            .occlude()
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| this.on_stash_key(ev, window, cx)))
            .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                this.ops.stash.open = false;
                this.ops.pressed_out = Some(Popup::Stash);
                cx.notify();
            }))
            .child(kit::menu_section(t(cx, "log.stash.title"), cx))
            .child(list)
            .children(note)
            .children((!s.items.is_empty()).then(|| kit::caption(t(cx, "log.stash.keys"), cx).p(Space::MD)));
        Some(deferred(panel).with_priority(1).into_any_element())
    }
}
