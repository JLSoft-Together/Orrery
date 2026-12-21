use super::accounts_setup::{Confirm, Section};
use super::data::label_value;
use super::view::SettingsView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Tone};
use crate::ui::tokens::Space;
use crate::vm::setup_telegram::{self as tele, Tele};
use crate::vm::status::Status;
use gpui::{Context, Div, SharedString, div, prelude::*};
use serde_json::json;

impl SettingsView {
    pub fn start_pairing(&mut self, on: bool, cx: &mut Context<Self>) {
        self.setup_call(Section::Telegram, tele::PAIR, vec![json!(on)], None, |this, v, cx| this.store_tele(v, cx), cx);
    }

    pub fn confirm_unpair(&mut self, cx: &mut Context<Self>) {
        self.setup_call(
            Section::Telegram,
            tele::UNPAIR,
            Vec::new(),
            None,
            |this, v, cx| {
                this.store_tele(v, cx);
                this.ok_note(Section::Telegram, "w9.tele.unpaired");
            },
            cx,
        );
    }

    pub(super) fn confirm_row(&self, section: Section, id: &'static str, ask: &'static str, yes: &'static str, on_yes: fn(&mut SettingsView, &mut Context<SettingsView>), cx: &mut Context<Self>) -> Div {
        let ok = kit::button(SharedString::from(format!("{id}-yes")), Some(Icon::Trash), t(cx, yes), ButtonKind::Danger, self.idle(section), cx).on_click(cx.listener(move |this, _, _, cx| on_yes(this, cx)));
        let no = kit::button(SharedString::from(format!("{id}-no")), None, t(cx, "w9.cancel"), ButtonKind::Secondary, true, cx).on_click(cx.listener(|this, _, _, cx| this.drop_confirm(cx)));
        div().flex().flex_wrap().items_center().gap(Space::MD).py(Space::SM).child(div().flex_1().min_w_0().child(kit::status_label(Status::Waiting, t(cx, ask), cx))).child(no).child(ok)
    }

    pub(super) fn pair_step(&self, tv: &Tele, now: f64, cx: &mut Context<Self>) -> Div {
        let idle = self.idle(Section::Telegram);
        let mut col = div().flex().flex_col().gap(Space::SM).py(Space::SM).child(kit::body(t(cx, "w9.tele.pairTitle"), cx));
        if let Some(owner) = tv.owner.clone() {
            let unpair = kit::button("w9-tele-unpair", Some(Icon::Trash), t(cx, "w9.tele.unpair"), ButtonKind::Ghost, idle, cx)
                .on_click(cx.listener(|this, _, _, cx| this.ask_confirm(Confirm::Unpair, cx)));
            col = col.child(label_value(t(cx, "set.tele.owner"), owner, cx)).child(div().flex().justify_end().child(unpair));
            if self.setup.confirm == Some(Confirm::Unpair) {
                col = col.child(self.confirm_row(Section::Telegram, "w9-tele-unpair", "w9.tele.unpairAsk", "w9.tele.unpair", Self::confirm_unpair, cx));
            }
            return col;
        }
        if tv.pairing(now) {
            let code = tv.pair_code.clone().unwrap_or_default();
            let left = tv.countdown(now).unwrap_or_default();
            let bot = tv.bot_label().unwrap_or_default();
            let mut actions = div().flex().flex_wrap().justify_end().gap(Space::SM);
            if let Some(link) = tv.link() {
                actions = actions.child(kit::button("w9-tele-pair-open", Some(Icon::Link), t(cx, "w9.tele.pairOpen"), ButtonKind::Primary, true, cx).on_click(cx.listener(move |_, _, _, cx| cx.open_url(&link))));
            }
            actions = actions.child(kit::button("w9-tele-pair-stop", None, t(cx, "w9.tele.pairStop"), ButtonKind::Secondary, idle, cx).on_click(cx.listener(|this, _, _, cx| this.start_pairing(false, cx))));
            return col
                .child(kit::status_label(Status::Waiting, t_args(cx, "w9.tele.pairWaiting", &[("time", left)]), cx))
                .child(div().flex().items_center().gap(Space::MD).child(kit::caption(t(cx, "w9.tele.pairCode"), cx)).child(kit::mono(SharedString::from(code.clone()), Tone::Primary, cx)))
                .child(kit::caption(t_args(cx, "w9.tele.pairHow", &[("bot", bot), ("code", code)]), cx))
                .child(actions);
        }
        let start = kit::button("w9-tele-pair", Some(Icon::Link), t(cx, "w9.tele.pairStart"), ButtonKind::Secondary, tv.configured && idle, cx).on_click(cx.listener(|this, _, _, cx| this.start_pairing(true, cx)));
        col.child(kit::caption(t(cx, if tv.configured { "w9.tele.pairHint" } else { "w9.tele.pairNeedsToken" }), cx)).child(div().flex().justify_end().child(start))
    }
}
