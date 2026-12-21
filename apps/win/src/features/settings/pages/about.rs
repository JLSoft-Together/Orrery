use super::super::view::SettingsView;
use crate::ui::i18n::{t, t_args};
use crate::ui::kit::{self, Tone};
use crate::ui::tokens::Space;
use gpui::{AnyElement, App, Context, SharedString, div, prelude::*};

impl SettingsView {
    pub(in crate::features::settings) fn about_page(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let a = &self.about;
        let row = |label: SharedString, value: String, cx: &App| {
            div().flex().items_center().justify_between().gap(Space::XL).child(kit::body(label, cx)).child(kit::mono(
                SharedString::from(value),
                Tone::Secondary,
                cx,
            ))
        };
        let info = crate::features::settings::look::card_of(
            vec![
                row(t(cx, "settings.about.version"), a.version.clone(), cx),
                row(t(cx, "settings.about.build"), a.build.clone(), cx),
                row(t(cx, "settings.about.gpui"), a.gpui.clone(), cx),
                row(t(cx, "settings.about.prefs"), a.prefs_dir.clone().unwrap_or_else(|| t(cx, "settings.about.memory").to_string()), cx),
            ],
            cx,
        );
        let help = crate::features::settings::look::card(cx)
            .py(Space::XL)
            .gap(Space::SM)
            .child(kit::body(t(cx, "settings.help.palette"), cx))
            .child(kit::body(t(cx, "settings.help.jump"), cx))
            .child(kit::body(t(cx, "settings.help.inbox"), cx))
            .child(kit::caption(t(cx, "settings.help.license"), cx));
        div()
            .flex()
            .flex_col()
            .gap(crate::ui::tokens::parts::SettingsPage::GROUP_GAP)
            .child(kit::heading(t_args(cx, "settings.about.title", &[("version", a.version.clone())]), cx))
            .child(crate::features::settings::look::field(t(cx, "settings.about.app"), info, cx))
            .child(self.update_card(cx))
            .child(self.about_extra(cx))
            .children(self.env.bug_report.then(|| self.flag_row("bugReportNudge", true, cx)))
            .child(crate::features::settings::look::field(t(cx, "settings.help.title"), help, cx))
            .children(self.force_web_card(cx))
            .into_any_element()
    }
}
