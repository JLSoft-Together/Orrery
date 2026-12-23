use super::accounts_setup::{Confirm, Note, Section};
use super::data::{card_of, label_value, state_line};
use super::view::SettingsView;
use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind};
use crate::ui::tokens::Space;
use crate::vm::setup_secret::now_ms;
use crate::vm::setup_telegram::{self as tele, Tele};
use crate::vm::status::Status;
use gpui::{AnyElement, Context, Div, SharedString, div, prelude::*};

impl SettingsView {
    pub fn save_tele_token(&mut self, cx: &mut Context<Self>) {
        let Some(token) = self.take_secret(Section::Telegram, cx) else {
            self.set_note(Section::Telegram, Some(Note { key: "w9.err.empty", ok: false, detail: None }));
            cx.notify();
            return;
        };
        let args = tele::token_args(&token);
        self.setup_call(
            Section::Telegram,
            tele::SET,
            args,
            Some(token),
            |this, v, cx| {
                this.setup.tele_edit = false;
                this.store_tele(v, cx);
                this.ok_note(Section::Telegram, "w9.tele.saved");
            },
            cx,
        );
    }

    pub fn edit_tele_token(&mut self, on: bool, cx: &mut Context<Self>) {
        self.setup.tele_edit = on;
        if !on {
            self.setup.tele_token.update(cx, |i, cx| i.clear(cx));
        }
        cx.notify();
    }

    pub fn confirm_clear_token(&mut self, cx: &mut Context<Self>) {
        self.setup_call(
            Section::Telegram,
            tele::SET,
            tele::clear_token_args(),
            None,
            |this, v, cx| {
                this.store_tele(v, cx);
                this.ok_note(Section::Telegram, "w9.tele.cleared");
            },
            cx,
        );
    }

    pub fn set_tele_flag(&mut self, key: &'static str, on: bool, cx: &mut Context<Self>) {
        self.setup_call(Section::Telegram, tele::SET, tele::patch_args(key, on), None, |this, v, cx| this.store_tele(v, cx), cx);
    }

    pub fn set_tele_patch(&mut self, args: Vec<serde_json::Value>, cx: &mut Context<Self>) {
        self.setup_call(Section::Telegram, tele::SET, args, None, |this, v, cx| this.store_tele(v, cx), cx);
    }

    pub fn send_tele_test(&mut self, cx: &mut Context<Self>) {
        let routes = self.value(tele::STATE).and_then(|v| v.get("routes")).and_then(serde_json::Value::as_array);
        if routes.is_some_and(Vec::is_empty) {
            self.set_note(Section::Telegram, Some(Note { key: "w9.tele.noRoute", ok: false, detail: None }));
            cx.notify();
            return;
        }
        self.setup_call(Section::Telegram, tele::TEST, Vec::new(), None, |this, _, _| this.ok_note(Section::Telegram, "w9.tele.sent"), cx);
    }

    fn token_step(&self, tv: &Tele, cx: &mut Context<Self>) -> Div {
        let idle = self.idle(Section::Telegram);
        let mut col = div().flex().flex_col().gap(Space::SM).py(Space::SM).child(kit::body(t(cx, "w9.tele.tokenTitle"), cx));
        if !tv.keychain {
            col = col.child(kit::status_label(Status::Error, t(cx, "w9.tele.err.keychain"), cx));
        }
        if tv.configured && !self.setup.tele_edit {
            let bot = tv.bot_label().unwrap_or_else(|| t(cx, "w9.tele.noBot").to_string());
            let change = kit::button("w9-tele-change", Some(Icon::Key), t(cx, "w9.tele.change"), ButtonKind::Ghost, idle, cx).on_click(cx.listener(|this, _, _, cx| this.edit_tele_token(true, cx)));
            let clear = kit::button("w9-tele-clear", Some(Icon::Trash), t(cx, "w9.tele.clear"), ButtonKind::Ghost, idle, cx)
                .on_click(cx.listener(|this, _, _, cx| this.ask_confirm(Confirm::ClearToken, cx)));
            col = col.child(label_value(t(cx, "w9.tele.bot"), bot, cx)).child(div().flex().flex_wrap().justify_end().gap(Space::SM).child(change).child(clear));
            if self.setup.confirm == Some(Confirm::ClearToken) {
                col = col.child(self.confirm_row(Section::Telegram, "w9-tele-clear", "w9.tele.clearAsk", "w9.tele.clear", Self::confirm_clear_token, cx));
            }
            return col;
        }
        let father = kit::button("w9-tele-botfather", Some(Icon::Link), t(cx, "w9.tele.botfather"), ButtonKind::Ghost, true, cx).on_click(cx.listener(|_, _, _, cx| cx.open_url(tele::BOTFATHER)));
        col = col.child(kit::caption(t(cx, "w9.tele.tokenHelp"), cx)).child(div().flex().justify_end().child(father));
        col = col.child(self.secret_row(Section::Telegram, "w9-tele-save", "w9.tele.save", tv.keychain, Self::save_tele_token, cx));
        if self.setup.tele_edit {
            col = col.child(
                div().flex().justify_end().child(kit::button("w9-tele-change-cancel", None, t(cx, "w9.cancel"), ButtonKind::Secondary, true, cx).on_click(cx.listener(|this, _, _, cx| this.edit_tele_token(false, cx)))),
            );
        }
        col
    }

    fn enable_step(&self, tv: &Tele, cx: &mut Context<Self>) -> Vec<Div> {
        let idle = self.idle(Section::Telegram);
        let (enabled, receiving) = (tv.enabled, tv.receiving);
        let on = kit::switch("w9-tele-enabled", enabled, tv.configured && idle, cx).on_click(cx.listener(move |this, _, _, cx| this.set_tele_flag("enabled", !enabled, cx)));
        let recv = kit::switch("w9-tele-receiving", receiving, tv.owner.is_some() && idle, cx).on_click(cx.listener(move |this, _, _, cx| this.set_tele_flag("receiving", !receiving, cx)));
        let test = kit::button("w9-tele-test", Some(Icon::Send), t(cx, "w9.tele.test"), ButtonKind::Secondary, tv.configured && tv.owner.is_some() && idle, cx)
            .on_click(cx.listener(|this, _, _, cx| this.send_tele_test(cx)));
        vec![
            kit::setting_row(t(cx, "set.tele.enabled"), (!tv.configured).then(|| t(cx, "set.tele.enabledHint")), on, cx),
            kit::setting_row(t(cx, "set.tele.receiving"), Some(t(cx, "set.tele.receivingHint")), recv, cx),
            kit::setting_row(t(cx, "w9.tele.testTitle"), Some(t(cx, "w9.tele.testHint")), test, cx),
        ]
    }

    fn tele_bot_rows(&self, tv: &Tele, cx: &mut Context<Self>) -> Vec<Div> {
        let mut rows = Vec::new();
        if !self.tele_sheet.open {
            rows.push(self.token_step(tv, cx));
        }
        if tv.owner.is_some() {
            rows.push(self.pair_step(tv, now_ms(), cx));
        }
        rows.extend(self.enable_step(tv, cx));
        rows
    }

    pub(super) fn telegram_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let tv = self.tele();
        let note = if self.tele_sheet.open { None } else { self.note_line(Section::Telegram, cx) };
        let head = (!tv.configured || self.tab == "bot").then(|| self.telegram_card(cx));
        let page = div().flex().flex_col().gap(Space::XL).children(head).children(note);
        if !tv.configured {
            return page.into_any_element();
        }
        let rows = match self.tab {
            "times" => self.telegram_times(&tv, cx),
            "routes" => vec![self.route_section(cx)],
            "templates" => vec![self.template_section(cx)],
            _ => self.tele_bot_rows(&tv, cx),
        };
        page.when(!rows.is_empty(), |d| d.child(card_of(rows, cx))).into_any_element()
    }

    fn telegram_card(&self, cx: &mut Context<Self>) -> Div {
        let load = self.data(tele::STATE).clone();
        let col = div().flex().flex_col().gap(Space::XL);
        if let Some(s) = state_line(&load, cx) {
            return col.child(s);
        }
        let s = crate::vm::connect::telegram(self.value(tele::STATE));
        let label = crate::ui::i18n::t_args(cx, s.key, &[("name", s.arg.clone())]);
        let open = kit::button("k1-notify-tele", Some(Icon::Telegram), t(cx, "k1.card.tele.connect"), ButtonKind::Primary, true, cx).debug_selector(|| "k1-notify-tele".into()).on_click(cx.listener(|this, _, _, cx| this.open_tele_sheet(cx)));
        let row = div().flex().flex_wrap().items_center().gap(Space::LG).child(div().flex_1().min_w_0().child(kit::status_label(s.status, label, cx))).when(s.primary, |d| d.child(open));
        let tv = self.tele();
        let mut rows = vec![row];
        if let Some(e) = tv.last_error.clone() {
            rows.push(div().py(Space::SM).child(kit::status_label(Status::Error, SharedString::from(e), cx)));
        }
        self.flash_row("telegram", col.child(card_of(rows, cx)), cx)
    }
}
