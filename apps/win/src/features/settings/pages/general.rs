use super::super::view::SettingsView;
use crate::ui::i18n::t;
use gpui::{Context, Div};

impl SettingsView {
    pub(in crate::features::settings) fn general_app_rows(&self, language: Div, cx: &mut Context<Self>) -> Vec<Div> {
        let mut rows = vec![language, self.flag_row("keyHints", true, cx)];
        if self.env.terminals {
            rows.push(self.flag_row("tips", true, cx));
        }
        rows
    }

    pub(in crate::features::settings) fn general_system_rows(&self, login: Div, awake: Div, cx: &mut Context<Self>) -> Vec<Div> {
        let mut rows = Vec::new();
        if self.env.terminals {
            rows.push(self.choice_row("restore", &|v, cx| t(cx, &format!("wsRestore.modes.{v}")), cx));
        }
        if self.env.login_item {
            rows.push(login);
        }
        if self.env.awake {
            rows.push(awake);
        }
        rows
    }
}
