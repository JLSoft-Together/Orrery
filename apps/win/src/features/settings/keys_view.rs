use super::pages::Flat;
use super::view::SettingsView;
use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, KeyCapture};
use crate::ui::theme::theme;
use crate::ui::tokens::parts::SettingsPage as S;
use crate::ui::tokens::{Size, Space, Type};
use gpui::{AnyElement, Context, SharedString, div, prelude::*, uniform_list};
use std::ops::Range;

impl SettingsView {
    fn key_cell(&self, ix: usize, id: Option<&str>, keys: &str, cx: &mut Context<Self>) -> AnyElement {
        let Some(id) = id.map(str::to_owned) else { return kit::kbd(SharedString::from(keys.to_owned()), cx).into_any_element() };
        if self.keys.editing.as_deref() == Some(id.as_str()) {
            let (input, start) = (cx.entity().downgrade(), cx.entity().downgrade());
            return KeyCapture::new(format!("set-key-{ix}"), self.keys.model.clone(), t(cx, "keys.press"), t(cx, "keys.recording"))
                .focus(self.keys.focus.clone())
                .on_input(move |ev, window, app| {
                    let _ = input.update(app, |v, cx| v.feed_key(ev, window, cx));
                })
                .on_start(move |window, app| {
                    let _ = start.update(app, |v, cx| v.restart_key_edit(window, cx));
                })
                .into_any_element();
        }
        let line = theme(cx).line_strong;
        div()
            .id(("set-key-chord", ix))
            .debug_selector(move || format!("set-key-chord-{ix}"))
            .cursor_pointer()
            .rounded(S::NAV_RADIUS)
            .border_1()
            .border_color(gpui::transparent_black())
            .hover(move |s| s.border_color(line))
            .child(kit::kbd(SharedString::from(keys.to_owned()), cx))
            .on_click(cx.listener(move |this, _, window, cx| this.start_key_edit(&id, window, cx)))
            .into_any_element()
    }

    fn shortcut_rows(&self, range: Range<usize>, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let flat = self.shortcut_flat();
        range
            .filter_map(|ix| flat.get(ix).map(|f| (ix, *f)))
            .map(|(ix, f)| match f {
                Flat::Head(scope) => div().id(("set-key-head", ix)).w_full().h(S::ROW_MIN_H).flex().items_end().px(Space::MD).pb(Space::SM).child(kit::menu_section(t(cx, scope), cx)).into_any_element(),
                Flat::Item(n) => {
                    let Some(r) = self.shortcuts.get(n).cloned() else { return div().into_any_element() };
                    let editing = r.id.is_some() && self.keys.editing == r.id;
                    let error = theme(cx).error;
                    let mut row = div()
                        .id(("set-key", ix))
                        .debug_selector(move || format!("set-key-{ix}"))
                        .w_full()
                        .flex()
                        .items_center()
                        .gap(Space::MD)
                        .h(S::ROW_MIN_H)
                        .px(Space::MD)
                        .child(kit::body(t(cx, &r.key), cx).flex_1().min_w_0());
                    if r.missing {
                        row = row.child(kit::tag(t(cx, "keys.notYetTag"), cx).debug_selector(move || format!("set-key-missing-{ix}")));
                    }
                    if let Some(msg) = self.key_message(cx).filter(|_| editing) {
                        row = row.child(div().debug_selector(move || format!("set-key-msg-{ix}")).text_size(Type::XS).text_color(error).child(msg));
                    }
                    if r.changed && !editing {
                        let id = r.id.clone().unwrap_or_default();
                        row = row.child(kit::icon_button(("set-key-reset", ix), Icon::Undo, cx).tooltip(kit::tooltip(t(cx, "keys.reset"), None)).on_click(cx.listener(move |this, _, _, cx| this.reset_key(&id, cx))));
                    }
                    row.child(div().w(Size::KEYS_W).flex().justify_end().child(self.key_cell(ix, r.id.as_deref(), &r.keys, cx))).into_any_element()
                }
            })
            .collect()
    }

    pub(super) fn shortcuts_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let count = self.shortcut_flat().len();
        let list = uniform_list("set-keys", count, cx.processor(|this, r: Range<usize>, _, cx| this.shortcut_rows(r, cx))).track_scroll(&self.keys.scroll).flex_1().min_h_0();
        let reset = kit::button("set-keys-reset-all", None, t(cx, "keys.resetAll"), ButtonKind::Secondary, self.any_key_changed(), cx);
        let reset = if self.any_key_changed() { reset.on_click(cx.listener(|this, _, _, cx| this.reset_all_keys(cx))) } else { reset };
        let head = div().flex().items_center().gap(Space::MD).child(kit::caption(t(cx, "keys.hintEdit"), cx).flex_1().min_w_0()).child(reset);
        div().size_full().flex().flex_col().gap(Space::SM).child(head).child(list).into_any_element()
    }
}
