use crate::ui::i18n::{I18n, t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Dismiss, Tone};
use crate::ui::tokens::{Size, Space};
use crate::vm::onboarding::{self as ob, ReleaseView};
use crate::vm::prefs_store;
use gpui::{App, Context, EventEmitter, FocusHandle, Focusable, IntoElement, KeyDownEvent, Render, SharedString, Window, div, prelude::*};
use ui_base::i18n::Locale;

pub struct WhatsNewView {
    focus: FocusHandle,
    releases: Vec<ReleaseView>,
}

impl EventEmitter<Dismiss> for WhatsNewView {}

impl Focusable for WhatsNewView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl WhatsNewView {
    pub fn new(cx: &mut Context<Self>) -> WhatsNewView {
        let seen = prefs_store::try_get(cx).and_then(|p| p.onboarding.whats_new_seen.clone());
        WhatsNewView { focus: cx.focus_handle(), releases: ob::unseen_releases(seen.as_deref(), ob::RELEASES_SHOWN) }
    }

    pub fn releases(&self) -> &[ReleaseView] {
        &self.releases
    }

    pub fn close(&mut self, cx: &mut Context<Self>) {
        let version = crate::boot::single::version().to_owned();
        prefs_store::update(cx, |p| ob::mark_seen(p, &version));
        cx.emit(Dismiss);
    }
}

impl Render for WhatsNewView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let vi = cx.global::<I18n>().locale() == Locale::Vi;
        let mut col = div().flex().flex_col().gap(Space::X3L);
        for r in &self.releases {
            let mut block = div().flex().flex_col().gap(Space::SM).child(kit::section(t_args(cx, "w6.whatsNew.release", &[("version", r.version.clone()), ("date", r.date.clone())]), cx));
            for (en, vn) in &r.items {
                let text = if vi { vn } else { en };
                block = block.child(div().flex().items_start().gap(Space::SM).child(kit::icon(Icon::Check, Tone::Secondary, cx)).child(div().flex_1().min_w_0().child(kit::body(SharedString::from(text.clone()), cx))));
            }
            col = col.child(block);
        }
        let foot = kit::modal_foot(cx).child(kit::button("whats-new-close", None, t(cx, "w6.whatsNew.close"), ButtonKind::Primary, true, cx).on_click(cx.listener(|this, _, _, cx| this.close(cx))));
        kit::modal(cx)
            .id(super::WHATS_NEW_ID)
            .debug_selector(|| "whats-new-modal".into())
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
                if ev.keystroke.key == "escape" {
                    this.close(cx);
                }
            }))
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .w(Size::MODAL_W)
            .max_h(Size::MODAL_H)
            .child(kit::modal_head(Icon::Info, t(cx, "w6.whatsNew.title"), cx))
            .child(div().id("whats-new-body").flex_1().min_h_0().overflow_y_scroll().p(Space::X3L).child(col))
            .child(foot)
    }
}
