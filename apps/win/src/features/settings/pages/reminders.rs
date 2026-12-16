use super::super::view::SettingsView;
use super::rows::{dollars_label, minutes_label};
use crate::ui::i18n::{t, t_args};
use gpui::{Context, Div, SharedString};

pub const BREAK_MINUTES: u64 = 45;

impl SettingsView {
    pub(in crate::features::settings) fn reminders_group(&self, cx: &mut Context<Self>) -> (SharedString, Vec<Div>) {
        let sw = self.flag_switch("break", true, cx);
        let hint = t_args(cx, "settings.breakHint", &[("n", BREAK_MINUTES.to_string())]);
        let brk = self.labeled_hint("break", sw, Some(hint), cx);
        let per_day = t(cx, "settings.perDay");
        let unit = t(cx, "settings.contextWarnUnit");
        let rows = vec![
            brk,
            self.count_row("stuck", &minutes_label, cx),
            self.count_row("contextWarn", &|n, cx| if n == 0 { t(cx, "settings.off") } else { SharedString::from(format!("{} {unit}", n / 1000)) }, cx),
            self.count_row("costWarn", &dollars_label, cx),
            self.count_row("budget", &|n, cx| if n == 0 { t(cx, "settings.off") } else { SharedString::from(format!("${n} {per_day}")) }, cx),
        ];
        (t(cx, "settings.section.reminders"), rows)
    }
}
