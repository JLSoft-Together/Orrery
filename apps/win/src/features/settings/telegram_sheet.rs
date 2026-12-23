use super::accounts_setup::{Note, Section};
use super::view::SettingsView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Button, ButtonKind, Dialog, DialogSize};
use crate::ui::tokens::Space;
use crate::vm::channels;
use crate::vm::connect::{self, Found, TeleStep};
use crate::vm::setup_secret::now_ms;
use crate::vm::setup_telegram as tele;
use crate::vm::status::Status;
use gpui::{AnyElement, Context, Div, SharedString, Window, div, prelude::*};
use serde_json::{Value, json};

#[derive(Default)]
pub struct TeleSheet {
    pub open: bool,
    pub found: Option<Found>,
    pub armed: bool,
    pub more: bool,
    pub manual: bool,
}

impl SettingsView {
    pub fn watch_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let sub = cx.observe_window_activation(window, |this, window, cx| {
            if window.is_window_active() && this.tele_sheet.open {
                this.probe_clipboard(cx);
            }
        });
        self.focus_sub = Some(sub);
    }

    pub fn tele_sheet_open(&self) -> bool {
        self.tele_sheet.open
    }

    pub fn open_tele_sheet(&mut self, cx: &mut Context<Self>) {
        self.tele_sheet = TeleSheet { open: true, ..TeleSheet::default() };
        self.fetch(tele::STATE, Vec::new(), cx);
        cx.notify();
    }

    pub fn close_tele_sheet(&mut self, cx: &mut Context<Self>) {
        self.tele_sheet = TeleSheet::default();
        self.leave_setup(cx);
        cx.notify();
    }

    fn probe_clipboard(&mut self, cx: &mut Context<Self>) {
        let clip = cx.read_from_clipboard().and_then(|c| c.text());
        let Some(found) = connect::found_of(clip.as_deref(), self.tele_sheet.found.as_ref()) else { return };
        let token = found.token.clone();
        self.tele_sheet.found = Some(found);
        cx.notify();
        channels::request(cx, connect::CHECK_TOKEN, vec![json!(token)], move |this, r, cx| {
            let Some(f) = this.tele_sheet.found.as_mut().filter(|f| f.token == token) else { return };
            let reply = r.ok();
            let ok = reply.as_ref().and_then(|v| v.get("ok")).and_then(Value::as_bool) == Some(true);
            f.bot = reply.as_ref().filter(|_| ok).and_then(|v| v.get("bot")).and_then(Value::as_str).map(str::to_owned);
            f.bad = !ok;
            cx.notify();
        });
    }

    fn use_found(&mut self, cx: &mut Context<Self>) {
        let Some(found) = self.tele_sheet.found.clone().filter(|f| !f.bad) else { return };
        self.save_token_then_pair(found.token, cx);
    }

    fn use_typed(&mut self, cx: &mut Context<Self>) {
        let Some(token) = self.take_secret(Section::Telegram, cx) else {
            self.set_note(Section::Telegram, Some(Note { key: "w9.err.empty", ok: false, detail: None }));
            cx.notify();
            return;
        };
        self.save_token_then_pair(token, cx);
    }

    fn save_token_then_pair(&mut self, token: String, cx: &mut Context<Self>) {
        let args = tele::token_args(&token);
        self.setup_call(
            Section::Telegram,
            tele::SET,
            args,
            Some(token),
            |this, v, cx| {
                this.setup.tele_edit = false;
                this.tele_sheet.found = None;
                this.tele_sheet.manual = false;
                this.store_tele(v, cx);
                if this.tele().owner.is_none() {
                    this.tele_sheet.armed = true;
                    this.start_pairing(true, cx);
                }
            },
            cx,
        );
    }

    pub(super) fn after_tele_state(&mut self, before_owner: bool, cx: &mut Context<Self>) {
        let tv = self.tele();
        let Some(_) = connect::auto_after_paired(before_owner, tv.owner.is_some(), self.tele_sheet.armed, tv.receiving) else { return };
        self.tele_sheet.armed = false;
        self.setup_call(
            Section::Telegram,
            tele::SET,
            vec![json!({ "enabled": true, "receiving": true })],
            None,
            |this, v, cx| {
                this.store_tele(v, cx);
                this.send_tele_test(cx);
            },
            cx,
        );
    }

    fn step_row(&self, cur: TeleStep, cx: &mut Context<Self>) -> Div {
        let mut row = div().flex().flex_wrap().gap(Space::XL);
        let at = TeleStep::ALL.iter().position(|s| *s == cur).unwrap_or(0);
        for (i, s) in TeleStep::ALL.iter().enumerate() {
            let status = if i < at || cur == TeleStep::Done {
                Status::Done
            } else if i == at {
                Status::Waiting
            } else {
                Status::Idle
            };
            row = row.child(kit::status_label(status, t(cx, s.key()), cx));
        }
        row
    }

    fn token_body(&self, tv: &tele::Tele, cx: &mut Context<Self>) -> Div {
        let idle = self.idle(Section::Telegram);
        let father = kit::button("k1-tele-father", Some(Icon::Telegram), t(cx, "k1.tele.father"), ButtonKind::Secondary, true, cx).on_click(cx.listener(|_, _, _, cx| cx.open_url(tele::BOTFATHER)));
        let mut col = div().flex().flex_col().gap(Space::MD).child(kit::caption(t(cx, "k1.tele.tokenHow"), cx)).child(div().flex().child(father));
        if !tv.keychain {
            col = col.child(kit::status_label(Status::Error, t(cx, "w9.tele.err.keychain"), cx));
        }
        match self.tele_sheet.found.clone() {
            Some(f) if f.bad => {
                col = col.child(kit::status_label(Status::Error, t_args(cx, "k1.tele.clipBad", &[("token", f.masked())]), cx));
            }
            Some(f) => {
                let label = match &f.bot {
                    Some(bot) => t_args(cx, "k1.tele.useBot", &[("bot", format!("@{bot}"))]),
                    None => t_args(cx, "k1.tele.useToken", &[("token", f.masked())]),
                };
                let ready = f.bot.is_some() && idle && tv.keychain;
                col = col.child(kit::status_label(Status::Done, t(cx, "k1.tele.clipFound"), cx)).child(
                    div().flex().child(
                        kit::button("k1-tele-use", Some(Icon::Check), label, ButtonKind::Primary, ready, cx)
                            .on_click(cx.listener(|this, _, _, cx| this.use_found(cx))),
                    ),
                );
            }
            None => {
                col = col.child(kit::status_label(Status::Idle, t(cx, "k1.tele.clipWait"), cx));
            }
        }
        if self.setup.tele_edit {
            col = col.child(div().flex().child(kit::button("k1-tele-edit-cancel", None, t(cx, "w9.cancel"), ButtonKind::Ghost, true, cx).on_click(cx.listener(|this, _, _, cx| this.edit_tele_token(false, cx)))));
        }
        if self.tele_sheet.manual {
            col = col.child(self.secret_row(Section::Telegram, "k1-tele-save", "w9.tele.save", tv.keychain, Self::use_typed, cx));
        } else {
            col = col.child(div().flex().child(kit::button("k1-tele-manual", None, t(cx, "k1.tele.manual"), ButtonKind::Ghost, true, cx).on_click(cx.listener(|this, _, _, cx| {
                this.tele_sheet.manual = true;
                cx.notify();
            }))));
        }
        col
    }

    fn start_body(&self, tv: &tele::Tele, cx: &mut Context<Self>) -> Div {
        let now = now_ms();
        let bot = tv.bot_label().unwrap_or_default();
        let mut col = div().flex().flex_col().gap(Space::MD).child(kit::caption(t_args(cx, "k1.tele.startHow", &[("bot", bot)]), cx));
        if tv.pairing(now) {
            let left = tv.countdown(now).unwrap_or_default();
            col = col.child(kit::status_label(Status::Waiting, t_args(cx, "w9.tele.pairWaiting", &[("time", left)]), cx));
            if let Some(link) = tv.link() {
                col = col.child(div().flex().child(
                    kit::button("k1-tele-open", Some(Icon::Telegram), t(cx, "k1.tele.open"), ButtonKind::Primary, true, cx).on_click(cx.listener(move |_, _, _, cx| cx.open_url(&link))),
                ));
            }
        } else {
            let idle = self.idle(Section::Telegram);
            col = col.child(div().flex().child(kit::button("k1-tele-pair", Some(Icon::Refresh), t(cx, "k1.tele.again"), ButtonKind::Primary, idle, cx).on_click(cx.listener(|this, _, _, cx| {
                this.tele_sheet.armed = true;
                this.start_pairing(true, cx);
            }))));
        }
        col
    }

    fn done_body(&self, tv: &tele::Tele, cx: &mut Context<Self>) -> Div {
        let bot = tv.bot_label().unwrap_or_default();
        let owner = tv.owner.clone().unwrap_or_default();
        let mut col = div().flex().flex_col().gap(Space::MD).child(kit::status_label(Status::Done, t_args(cx, "k1.tele.done", &[("bot", bot), ("name", owner)]), cx));
        let recv = if tv.receiving { (Status::Done, "k1.tele.recvOn") } else { (Status::Idle, "k1.tele.recvOff") };
        col = col.child(kit::status_label(recv.0, t(cx, recv.1), cx));
        if !tv.receiving {
            let idle = self.idle(Section::Telegram);
            col = col.child(div().flex().child(kit::button("k1-tele-recv", None, t(cx, "k1.tele.recvTurnOn"), ButtonKind::Secondary, idle, cx).on_click(cx.listener(|this, _, _, cx| this.set_tele_flag("receiving", true, cx)))));
        }
        col
    }

    fn more_body(&self, tv: &tele::Tele, cx: &mut Context<Self>) -> Div {
        let open = self.tele_sheet.more;
        let head = kit::button("k1-tele-more", Some(if open { Icon::ChevronDown } else { Icon::ChevronRight }), t(cx, "k1.tele.more"), ButtonKind::Ghost, true, cx)
            .debug_selector(|| "k1-tele-more".into())
            .on_click(cx.listener(|this, _, _, cx| {
                this.tele_sheet.more = !this.tele_sheet.more;
                cx.notify();
            }));
        let mut col = div().flex().flex_col().gap(Space::XS).child(div().flex().child(head));
        if !open {
            return col.child(kit::caption(t(cx, "k1.tele.moreHint"), cx));
        }
        col = col.children(self.tele_more_rows(tv, cx));
        col
    }

    pub(super) fn tele_dialog(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.tele_sheet.open {
            return None;
        }
        let tv = self.tele();
        let step = connect::tele_step(tv.configured, tv.owner.is_some(), self.setup.tele_edit);
        let body_step = match step {
            TeleStep::Token => self.token_body(&tv, cx),
            TeleStep::Start => self.start_body(&tv, cx),
            TeleStep::Done => self.done_body(&tv, cx),
        };
        let mut body = div().flex().flex_col().gap(Space::XL).child(self.step_row(step, cx)).child(body_step);
        if let Some(e) = tv.last_error.clone() {
            body = body.child(kit::status_label(Status::Error, SharedString::from(e), cx));
        }
        body = body.children(self.note_line(Section::Telegram, cx));
        if tv.configured {
            body = body.child(self.more_body(&tv, cx));
        }
        let (close_a, close_b) = (cx.entity(), cx.entity());
        let done = Button::new("k1-tele-close", t(cx, if step == TeleStep::Done { "k1.done" } else { "w9.cancel" }))
            .kind(if step == TeleStep::Done { ButtonKind::Primary } else { ButtonKind::Secondary })
            .on_click(move |_, cx| close_a.update(cx, |v, cx| v.close_tele_sheet(cx)));
        let footer = div().flex().items_center().gap(Space::MD).child(done);
        let d = Dialog::new("k1-tele", Icon::Telegram, t(cx, "k1.tele.title"), body, footer)
            .size(DialogSize::Lg)
            .on_close(move |_, cx| close_b.update(cx, |v, cx| v.close_tele_sheet(cx)));
        Some(d.into_any_element())
    }
}
