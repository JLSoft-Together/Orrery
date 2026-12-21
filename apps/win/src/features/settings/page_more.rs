use super::data::{Then, card_of, label_value, state_line};
use super::view::SettingsView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind};
use crate::vm::channels::{bool_of, list_of, str_of};
use gpui::{AnyElement, Context, Div, IntoElement, SharedString, div, prelude::*};
use serde_json::Value;

impl SettingsView {
    fn capture_card(&self, cx: &mut Context<Self>) -> Div {
        let load = self.data("ccm:capture-get");
        let col = crate::features::settings::look::group(t(cx, "set.int.capture"), cx);
        if let Some(s) = state_line(load, cx) {
            return col.child(s);
        }
        let v = load.ready().cloned().unwrap_or(Value::Null);
        let dir = v.get("active").and_then(Value::as_str).or_else(|| v.get("config").and_then(|c| str_of(c, "dir"))).unwrap_or("-").to_owned();
        let mut rows = vec![label_value(t(cx, "set.int.captureDir"), dir, cx)];
        if str_of(&v, "problem").is_some() {
            rows.push(kit::caption(t(cx, "set.int.captureMissing"), cx));
        }
        self.flash_row("capture", col.child(card_of(rows, cx)), cx)
    }

    pub(super) fn integrations_page(&mut self, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(crate::ui::tokens::parts::SettingsPage::GROUP_GAP)
            .child(self.github_card(cx))
            .child(self.deepseek_card(cx))
            .child(self.capture_card(cx))
            .children(self.integrations_extra.clone())
            .into_any_element()
    }

    pub(super) fn data_page(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let backup = kit::button("settings-backup-export", Some(Icon::Download), t(cx, "set.data.export"), ButtonKind::Secondary, self.busy.is_none(), cx)
            .on_click(cx.listener(|this, _, _, cx| this.act("ccm:backup-export", Vec::new(), Then::Note, cx)));
        let backup = self.flash_row("backup", kit::setting_row(t(cx, "set.data.backup"), Some(t(cx, "set.data.backupHint")), backup, cx), cx);
        let restore = self.restore_row(cx);
        let load = self.data("ccm:agentdata-state").clone();
        let mut agent = crate::features::settings::look::group(t(cx, "set.data.agent"), cx);
        if let Some(s) = state_line(&load, cx) {
            agent = agent.child(s);
        } else {
            let v = load.ready().cloned().unwrap_or(Value::Null);
            let mut rows = Vec::new();
            for p in list_of(&v, "places") {
                let who = str_of(p, "agent").unwrap_or("?").to_owned();
                let root = str_of(p, "root").unwrap_or("-").to_owned();
                let exists = bool_of(p, "exists");
                rows.push(label_value(SharedString::from(who), if exists { root } else { t_args(cx, "set.data.missing", &[("path", root)]).to_string() }, cx));
            }
            if rows.is_empty() {
                rows.push(kit::caption(t(cx, "set.data.agentEmpty"), cx));
            }
            agent = self.flash_row("agentData", agent.child(card_of(rows, cx)), cx);
        }
        let disk = self.flash_row("disk", kit::notice(t(cx, "set.data.diskOpen"), cx), cx);
        let mut col = div().flex().flex_col().gap(crate::ui::tokens::parts::SettingsPage::GROUP_GAP).child(card_of(vec![backup, restore], cx)).child(agent).child(disk);
        if self.env.grants {
            col = col.child(self.access_section(cx));
        }
        col.into_any_element()
    }
}
