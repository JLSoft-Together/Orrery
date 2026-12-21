use super::view::{SettingsEvent, SettingsView};
use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind};
use gpui::{Context, Div, prelude::*};

impl SettingsView {
    pub(super) fn about_extra(&self, cx: &mut Context<Self>) -> Div {
        let tour = kit::button("settings-show-tour", Some(Icon::Help), t(cx, "w6.about.tourOpen"), ButtonKind::Secondary, true, cx).on_click(cx.listener(|_, _, _, cx| cx.emit(SettingsEvent::ShowTour)));
        let news = kit::button("settings-show-whats-new", Some(Icon::Info), t(cx, "w6.about.newsOpen"), ButtonKind::Secondary, true, cx).on_click(cx.listener(|_, _, _, cx| cx.emit(SettingsEvent::ShowWhatsNew)));
        let mut rows = vec![kit::setting_row(t(cx, "w6.about.tour"), Some(t(cx, "w6.about.tourHint")), tour, cx), kit::setting_row(t(cx, "w6.about.news"), Some(t(cx, "w6.about.newsHint")), news, cx)];
        if self.env.bug_report {
            rows.push(self.bug_row(cx));
        }
        super::look::field(t(cx, "w6.about.title"), super::look::card_of(rows, cx), cx)
    }
}
