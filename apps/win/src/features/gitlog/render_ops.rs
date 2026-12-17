use super::ops::Popup;
use super::refs::BAR_STOPS;
use super::view::LogView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Banner, BannerKind, BannerModel, Button, CheckState, Toggle, ToggleKind, ToggleModel};
use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space};
use crate::vm::status::Status;
use gpui::{AnyElement, App, Context, Div, FocusHandle, Focusable, KeyDownEvent, MouseButton, SharedString, Window, deferred, div, prelude::*};

type Act = fn(&mut LogView, &mut Window, &mut Context<LogView>);

pub(super) fn error_line(text: SharedString, cx: &mut Context<LogView>) -> AnyElement {
    let c = Status::Error.color(theme(cx));
    div()
        .flex()
        .items_start()
        .gap(Space::SM)
        .child(kit::icon(Icon::Error, kit::Tone::Status(Status::Error), cx).flex_none())
        .child(div().flex_1().min_w_0().child(kit::caption(text, cx).text_color(c)))
        .into_any_element()
}

pub(super) fn check_line(id: &'static str, on: bool, disabled: bool, label: SharedString, focus: &FocusHandle, cx: &mut Context<LogView>, f: fn(&mut LogView, &mut Context<LogView>)) -> AnyElement {
    let mut model = ToggleModel::new(ToggleKind::Checkbox, if on { CheckState::On } else { CheckState::Off });
    model.disabled = disabled;
    let view = cx.entity();
    div()
        .flex()
        .items_center()
        .gap(Space::MD)
        .child(Toggle::new(id, model).focus(focus.clone()).on_change(move |_, _, cx| view.update(cx, f)))
        .child(div().id((id, 1usize)).flex_1().min_w_0().cursor_pointer().on_click(cx.listener(move |this, _, _, cx| f(this, cx))).child(kit::body(label, cx)))
        .into_any_element()
}

pub(super) fn cycle_tab(stops: &[FocusHandle], ev: &KeyDownEvent, window: &mut Window, cx: &mut App) {
    let m = ev.keystroke.modifiers;
    if ev.keystroke.key != "tab" || m.control || m.alt || m.platform || stops.is_empty() {
        return;
    }
    let n = stops.len();
    let next = match (stops.iter().position(|f| f.is_focused(window)), m.shift) {
        (Some(i), false) => (i + 1) % n,
        (Some(i), true) => (i + n - 1) % n,
        (None, false) => 0,
        (None, true) => n - 1,
    };
    window.focus(&stops[next], cx);
    cx.stop_propagation();
    window.refresh();
}

pub(super) fn tabbed(part: impl IntoElement, stops: &[FocusHandle]) -> Div {
    let stops = stops.to_vec();
    div().min_h_0().flex().flex_col().on_key_down(move |ev, window, cx| cycle_tab(&stops, ev, window, cx)).child(part)
}

pub(super) fn no_repeat<E: InteractiveElement>(part: E) -> E {
    part.capture_key_down(|ev, _, cx| {
        if ev.is_held && matches!(ev.keystroke.key.as_str(), "enter" | "space") {
            cx.stop_propagation();
        }
    })
}

impl LogView {
    pub(super) fn bar_stop(&self, ix: usize) -> FocusHandle {
        self.ops.refs.bar[ix].clone()
    }

    pub(super) fn refs_toolbar(&self, cx: &mut Context<Self>) -> AnyElement {
        let a = self.allowed();
        let shown = self.refs_open(cx);
        let busy = self.ops.busy.clone();
        let spin = |op: fn(&super::ops::Op) -> bool| busy.as_ref().is_some_and(op);
        let items: [(&'static str, Icon, &str, bool, bool, Act); BAR_STOPS] = [
            ("log-refs-toggle", Icon::Sidebar, if shown { "log.refs.hide" } else { "log.refs.show" }, true, false, |v, _, cx| v.toggle_refs(cx)),
            ("log-fetch", Icon::Download, "log.branches.fetch", a.fetch, spin(|o| matches!(o, super::ops::Op::Fetch)), |v, _, cx| v.fetch(cx)),
            ("log-update", Icon::Jump, "log.branches.update", a.update, spin(|o| matches!(o, super::ops::Op::Update(_))), |v, _, cx| v.update_branch(cx)),
            ("log-push", Icon::Upload, "log.branches.push", a.push, false, |v, w, cx| v.open_push(w, cx)),
            ("log-refs-search", Icon::Search, "log.branches.search", true, false, |v, w, cx| v.search_refs(w, cx)),
            ("log-refs-more", Icon::More, "log.branches.more", true, false, |v, w, cx| v.toggle_refs_menu(w, cx)),
        ];
        let mut bar = div().id("log-refs-bar").relative().flex_none().h_full().flex().flex_col().gap(Space::XS).p(Space::XS).border_r_1().border_color(theme(cx).line);
        for (ix, (id, glyph, key, on, loading, act)) in items.into_iter().enumerate() {
            let (view, label) = (cx.entity(), t(cx, key));
            let button = Button::icon_only(id, glyph, label.clone())
                .focus(self.bar_stop(ix))
                .disabled(!on && !loading)
                .loading(loading)
                .on_click(move |window, cx| view.update(cx, |v, cx| act(v, window, cx)));
            let mut slot = div().id((id, 1usize)).flex_none().tooltip(kit::tip(label)).child(button);
            if ix == BAR_STOPS - 1 {
                slot = slot.relative().on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, _| this.ops.press_trigger(Popup::Refs)));
                if let Some((menu, _)) = &self.ops.refs.menu {
                    let pop = div().id("log-refs-menu").absolute().top_0().left(Size::CONTROL + Space::SM).occlude().child(menu.clone()).on_mouse_down_out(cx.listener(|this, _, _, cx| {
                        this.ops.refs.menu = None;
                        this.ops.pressed_out = Some(Popup::Refs);
                        cx.notify();
                    }));
                    slot = slot.child(deferred(pop).with_priority(1));
                }
            }
            bar = bar.child(slot);
        }
        no_repeat(bar).on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
            let step = match ev.keystroke.key.as_str() {
                "down" => 1,
                "up" => BAR_STOPS - 1,
                _ => return,
            };
            let at = (0..BAR_STOPS).find(|i| this.ops.refs.bar[*i].is_focused(window));
            if let Some(i) = at {
                cx.stop_propagation();
                let next = this.bar_stop((i + step) % BAR_STOPS);
                window.focus(&next, cx);
            }
        }))
        .into_any_element()
    }

    pub(super) fn ops_banners(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut out = Vec::new();
        if let Some((a, b)) = self.compared() {
            let (swap, clear) = (cx.entity(), cx.entity());
            let text = t_args(cx, "log.branches.comparing", &[("a", a), ("b", b)]);
            out.push(
                div()
                    .flex()
                    .items_center()
                    .gap(Space::SM)
                    .child(kit::icon(Icon::Diff, kit::Tone::Secondary, cx).flex_none())
                    .child(div().flex_1().min_w_0().child(kit::body(text, cx)))
                    .child(Button::new("log-compare-swap", t(cx, "log.branches.swap")).focus(self.ops.compare_stops[0].clone()).on_click(move |_, cx| swap.update(cx, |v, cx| v.swap_compare(cx))))
                    .child(Button::new("log-compare-clear", t(cx, "log.branches.clear")).focus(self.ops.compare_stops[1].clone()).on_click(move |_, cx| clear.update(cx, |v, cx| v.clear_compare(cx))))
                    .into_any_element(),
            );
        }
        if let Some(text) = self.busy_text(cx) {
            out.push(Banner::new("log-busy", BannerModel::new(BannerKind::Info, false), text).into_any_element());
        } else if let Some(n) = &self.ops.notice {
            let view = cx.entity();
            let kind = if n.failed { BannerKind::Error } else { BannerKind::Info };
            let banner = Banner::new("log-notice", BannerModel::new(kind, true), n.text.clone()).on_dismiss(move |_, cx| view.update(cx, |v, cx| v.dismiss_notice(cx)));
            out.push(banner.into_any_element());
        }
        out.into_iter().map(|b| div().px(Space::LG).py(Space::XS).child(b).into_any_element()).collect()
    }

    pub(super) fn on_tab(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let m = ev.keystroke.modifiers;
        if self.ops.dialog_open() || m.control || m.alt || m.platform {
            return;
        }
        if ev.keystroke.key == "escape" && self.ops.notice.is_some() {
            self.dismiss_notice(cx);
            cx.stop_propagation();
            return;
        }
        if ev.keystroke.key != "tab" {
            return;
        }
        let mut stops: Vec<FocusHandle> = vec![self.ops.stash.button.clone(), self.text_input.read(cx).focus_handle(cx), self.path_input.read(cx).focus_handle(cx)];
        if self.compared().is_some() {
            stops.extend(self.ops.compare_stops.iter().cloned());
        }
        if !self.diff_full {
            stops.extend(self.ops.refs.bar.iter().cloned());
            if self.refs_open(cx) {
                stops.push(self.ops.refs.input.read(cx).focus_handle(cx));
                stops.push(self.ops.refs.focus.clone());
            }
        }
        stops.push(self.focus.clone());
        cycle_tab(&stops, ev, window, cx);
    }
}
