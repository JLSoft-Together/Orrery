use super::data::{card_of, label_value, state_line, yes_no};
use super::view::SettingsView;
use crate::ui::i18n::{t, t_args};
use crate::ui::kit;
use crate::vm::channels::{bool_of, str_of};
use gpui::{AnyElement, Context, Div, IntoElement, div, prelude::*};
use serde_json::Value;

impl SettingsView {
    fn phone_card(&self, cx: &mut Context<Self>) -> Div {
        let load = self.data("ccm:phone-state");
        let col = crate::features::settings::look::group(t(cx, "set.notify.phone"), cx);
        if let Some(s) = state_line(load, cx) {
            return col.child(s);
        }
        let v = load.ready().cloned().unwrap_or(Value::Null);
        let channel = str_of(&v, "channel").unwrap_or("ntfy").to_owned();
        let idle = v.get("idleMinutes").and_then(Value::as_u64).unwrap_or(0);
        let rows = vec![
            kit::setting_row(t(cx, "set.phone.enabled"), None, yes_no(bool_of(&v, "enabled"), cx), cx),
            kit::setting_row(t(cx, "set.phone.configured"), None, yes_no(bool_of(&v, "configured"), cx), cx),
            label_value(t(cx, "set.phone.channel"), channel, cx),
            label_value(t(cx, "set.phone.idle"), t_args(cx, "set.minutes", &[("n", idle.to_string())]).to_string(), cx),
        ];
        self.flash_row("phone", col.child(card_of(rows, cx)), cx)
    }

    pub(super) fn notify_page(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let mut page = div().flex().flex_col().gap(crate::ui::tokens::parts::SettingsPage::GROUP_GAP);
        for (title, rows) in self.notify_groups(cx) {
            page = page.child(self.group_card(title, rows, cx));
        }
        let (title, rows) = self.reminders_group(cx);
        page.child(self.telegram_card(cx)).child(self.phone_card(cx)).child(self.group_card(title, rows, cx)).into_any_element()
    }
}
