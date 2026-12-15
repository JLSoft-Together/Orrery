use super::data::{Then, card_of, label_value, state_line, yes_no};
use super::page_workspace::pref_switch;
use super::view::SettingsView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind};
use crate::ui::tokens::Space;
use crate::vm::channels::{bool_of, str_of};
use gpui::{AnyElement, Context, Div, IntoElement, SharedString, div, prelude::*};
use serde_json::{Value, json};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TeleStep {
    pub bot: bool,
    pub paired: bool,
    pub enabled: bool,
    pub receiving: bool,
}

pub fn tele_steps(v: &Value) -> TeleStep {
    TeleStep { bot: bool_of(v, "configured"), paired: v.get("owner").is_some_and(|o| !o.is_null()), enabled: bool_of(v, "enabled"), receiving: bool_of(v, "receiving") }
}

impl SettingsView {
    fn telegram_card(&self, cx: &mut Context<Self>) -> Div {
        let load = self.data("ccm:telegram-state");
        let col = kit::section(t(cx, "set.tele.title"), cx);
        if let Some(s) = state_line(load, cx) {
            return col.child(s);
        }
        let v = load.ready().cloned().unwrap_or(Value::Null);
        let st = tele_steps(&v);
        let step = |done: bool, key: &str| {
            div().flex().items_center().gap(Space::SM).child(kit::icon(if done { Icon::Done } else { Icon::Idle }, kit::Tone::Secondary, cx)).child(kit::caption(t(cx, key), cx))
        };
        let steps = div()
            .flex()
            .flex_wrap()
            .gap(Space::XL)
            .child(step(st.bot, "set.tele.step.bot"))
            .child(step(st.paired, "set.tele.step.paired"))
            .child(step(st.enabled, "set.tele.step.enabled"))
            .child(step(st.receiving, "set.tele.step.receiving"));
        let owner = v.get("owner").and_then(|o| str_of(o, "name")).map(str::to_owned).unwrap_or_else(|| t(cx, "set.tele.noOwner").to_string());
        let enabled = st.enabled;
        let toggle = kit::switch("settings-tele-enabled", enabled, st.bot && self.busy.is_none(), cx).on_click(cx.listener(move |this, _, _, cx| {
            if this.busy.is_none() {
                this.act("ccm:telegram-set", vec![json!({ "enabled": !enabled })], Then::Refetch("ccm:telegram-state"), cx);
            }
        }));
        let test = kit::button("settings-tele-test", Some(Icon::Send), t(cx, "set.tele.test"), ButtonKind::Secondary, st.bot && self.busy.is_none(), cx)
            .on_click(cx.listener(|this, _, _, cx| this.act("ccm:telegram-test", Vec::new(), Then::Note, cx)));
        let mut rows = vec![
            div().child(steps),
            kit::setting_row(t(cx, "set.tele.enabled"), (!st.bot).then(|| t(cx, "set.tele.enabledHint")), toggle, cx),
            label_value(t(cx, "set.tele.owner"), owner, cx),
            kit::setting_row(t(cx, "set.tele.receiving"), Some(t(cx, "set.tele.receivingHint")), yes_no(st.receiving, cx), cx),
        ];
        if let Some(e) = str_of(&v, "lastError") {
            rows.push(kit::banner(Icon::Error, crate::vm::status::Status::Error, cx).child(SharedString::from(e.to_owned())));
        }
        rows.push(div().flex().justify_end().child(test));
        self.flash_row("telegram", col.child(card_of(rows, cx)), cx)
    }

    fn phone_card(&self, cx: &mut Context<Self>) -> Div {
        let load = self.data("ccm:phone-state");
        let col = kit::section(t(cx, "set.notify.phone"), cx);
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
        let on = self.flash_row("notifications", self.notify_row(cx), cx);
        let clash = self.flash_row(
            "clashToast",
            kit::setting_row(t(cx, "set.notify.clash"), Some(t(cx, "set.notify.clashHint")), pref_switch("set-clash-toast", |p| p.clash_toast, |p, v| p.clash_toast = v, cx), cx),
            cx,
        );
        div()
            .flex()
            .flex_col()
            .gap(Space::XXL)
            .child(kit::field_group(t(cx, "set.notify.app"), card_of(vec![on, clash, kit::caption(t(cx, "set.notify.osHint"), cx)], cx), cx))
            .child(self.telegram_card(cx))
            .child(self.phone_card(cx))
            .into_any_element()
    }
}
