use super::view::SettingsView;
use crate::ui::i18n::{t, t_args};
use crate::ui::kit::{self, FieldSize, TextInput};
use crate::vm::channels::{self, ChannelEvent, Load};
use crate::vm::setup_accounts::{self as acc, Login};
use crate::vm::setup_secret::{clean_detail, failure, now_ms};
use crate::vm::status::Status;
use crate::vm::{setup_deepseek as ds, setup_github as gh, setup_telegram as tele};
use gpui::{AppContext, Context, Div, Entity, SharedString, Task, div, prelude::*};
use serde_json::Value;
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Accounts,
    Telegram,
    GitHub,
    DeepSeek,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    pub key: &'static str,
    pub ok: bool,
    pub detail: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Confirm {
    RemoveAccount(String, String),
    RemoveGitHub(String),
    Unpair,
    ClearToken,
}

pub struct Setup {
    pub(super) tele_token: Entity<TextInput>,
    pub(super) gh_token: Entity<TextInput>,
    pub(super) ds_key: Entity<TextInput>,
    pub(super) busy: Vec<(Section, &'static str)>,
    pub(super) notes: Vec<(Section, Note)>,
    pub(super) logins: Vec<Login>,
    pub(super) confirm: Option<Confirm>,
    pub(super) tele_edit: bool,
    pub(super) tick: Option<Task<()>>,
}

fn secret_input(placeholder: &str, name: &'static str, cx: &mut Context<SettingsView>) -> Entity<TextInput> {
    cx.new(|cx| TextInput::new(t(cx, placeholder), None, cx).named(name).framed(FieldSize::Md).secret())
}

impl Setup {
    pub fn new(cx: &mut Context<SettingsView>) -> Setup {
        Setup {
            tele_token: secret_input("w9.tele.tokenHint", "w9-tele-token", cx),
            gh_token: secret_input("w9.gh.tokenHint", "w9-gh-token", cx),
            ds_key: secret_input("w9.ds.keyHint", "w9-ds-key", cx),
            busy: Vec::new(),
            notes: Vec::new(),
            logins: Vec::new(),
            confirm: None,
            tele_edit: false,
            tick: None,
        }
    }
}

fn key_of(section: Section, code: &str) -> Option<&'static str> {
    match section {
        Section::Accounts => Some(acc::err_key(code)),
        Section::Telegram => Some(tele::err_key(code)),
        Section::GitHub => (!gh::silent(code)).then(|| gh::err_key(code)),
        Section::DeepSeek => (!ds::silent(code)).then(|| ds::err_key(code)),
    }
}

impl SettingsView {
    pub fn setup_busy(&self, section: Section) -> Option<&'static str> {
        self.setup.busy.iter().find(|(s, _)| *s == section).map(|(_, c)| *c)
    }

    pub(super) fn idle(&self, section: Section) -> bool {
        self.setup_busy(section).is_none()
    }

    pub fn setup_note(&self, section: Section) -> Option<&Note> {
        self.setup.notes.iter().find(|(s, _)| *s == section).map(|(_, n)| n)
    }

    pub fn setup_confirm(&self) -> Option<&Confirm> {
        self.setup.confirm.as_ref()
    }

    pub fn setup_logins(&self) -> &[Login] {
        &self.setup.logins
    }

    pub fn secret_input(&self, section: Section) -> Option<Entity<TextInput>> {
        match section {
            Section::Telegram => Some(self.setup.tele_token.clone()),
            Section::GitHub => Some(self.setup.gh_token.clone()),
            Section::DeepSeek => Some(self.setup.ds_key.clone()),
            Section::Accounts => None,
        }
    }

    pub(super) fn set_note(&mut self, section: Section, note: Option<Note>) {
        self.setup.notes.retain(|(s, _)| *s != section);
        if let Some(n) = note {
            self.setup.notes.push((section, n));
        }
    }

    pub(super) fn ok_note(&mut self, section: Section, key: &'static str) {
        self.set_note(section, Some(Note { key, ok: true, detail: None }));
    }

    pub(super) fn take_secret(&mut self, section: Section, cx: &mut Context<Self>) -> Option<String> {
        let input = self.secret_input(section)?;
        let typed = crate::vm::setup_secret::typed(input.read(cx).text());
        input.update(cx, |i, cx| i.clear(cx));
        typed
    }

    pub(super) fn setup_call(&mut self, section: Section, channel: &'static str, args: Vec<Value>, secret: Option<String>, on_ok: impl FnOnce(&mut SettingsView, &Value, &mut Context<SettingsView>) + 'static, cx: &mut Context<Self>) {
        if !self.idle(section) && channel != acc::CANCEL && channel != ds::CANCEL {
            return;
        }
        self.setup.busy.push((section, channel));
        self.setup.confirm = None;
        self.set_note(section, None);
        cx.notify();
        channels::request(cx, channel, args, move |this, r, cx| {
            if let Some(i) = this.setup.busy.iter().position(|b| *b == (section, channel)) {
                this.setup.busy.remove(i);
            }
            match r {
                Ok(v) => match failure(&v) {
                    Some(code) => {
                        let detail = v.get("detail").and_then(Value::as_str).map(|d| clean_detail(d, secret.as_deref().unwrap_or("")));
                        let note = key_of(section, &code).map(|key| Note { key, ok: false, detail });
                        this.set_note(section, note);
                    }
                    None => on_ok(this, &v, cx),
                },
                Err(e) => this.set_note(section, Some(Note { key: e.key(), ok: false, detail: Some(clean_detail(&e.detail(), secret.as_deref().unwrap_or(""))) })),
            }
            cx.notify();
        });
    }

    pub(super) fn on_setup_event(&mut self, ev: &ChannelEvent, cx: &mut Context<Self>) {
        match ev.name.as_str() {
            acc::EV_LOGIN => {
                if let Some(l) = acc::login_event(&ev.payload) {
                    let settled = l.phase != acc::Phase::Waiting;
                    acc::merge_login(&mut self.setup.logins, l);
                    if settled {
                        self.fetch(acc::LIST, Vec::new(), cx);
                    }
                    cx.notify();
                }
            }
            acc::EV_CHANGED => self.fetch(acc::LIST, Vec::new(), cx),
            tele::EVENT => {
                if let Some(s) = tele::state_of(&ev.payload) {
                    self.data.insert(tele::STATE, Load::Ready(s.clone()));
                    cx.notify();
                }
            }
            _ => {}
        }
    }

    pub(super) fn store_tele(&mut self, v: &Value, cx: &mut Context<Self>) {
        if let Some(s) = tele::state_of(v) {
            self.data.insert(tele::STATE, Load::Ready(s.clone()));
        }
        if self.tele().pairing(now_ms()) {
            self.start_tick(cx);
        }
    }

    pub fn tele(&self) -> tele::Tele {
        self.value(tele::STATE).map(tele::parse).unwrap_or_default()
    }

    fn start_tick(&mut self, cx: &mut Context<Self>) {
        self.setup.tick = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                let live = this
                    .update(cx, |v, cx| {
                        cx.notify();
                        v.tele().pairing(now_ms())
                    })
                    .unwrap_or(false);
                if !live {
                    break;
                }
            }
        }));
    }

    pub(super) fn leave_setup(&mut self, cx: &mut Context<Self>) {
        for input in [self.setup.tele_token.clone(), self.setup.gh_token.clone(), self.setup.ds_key.clone()] {
            input.update(cx, |i, cx| i.clear(cx));
        }
        self.setup.confirm = None;
        self.setup.tele_edit = false;
    }

    pub fn ask_confirm(&mut self, c: Confirm, cx: &mut Context<Self>) {
        self.setup.confirm = Some(c);
        cx.notify();
    }

    pub fn drop_confirm(&mut self, cx: &mut Context<Self>) {
        self.setup.confirm = None;
        cx.notify();
    }

    pub(super) fn note_line(&self, section: Section, cx: &mut Context<Self>) -> Option<Div> {
        let n = self.setup_note(section)?;
        let detail = n.detail.clone().unwrap_or_default();
        let inline = t(cx, n.key).contains("{detail}");
        let label = t_args(cx, n.key, &[("detail", detail.clone())]);
        let status = if n.ok { Status::Done } else { Status::Error };
        let row = div().flex().flex_col().gap(crate::ui::tokens::Space::XS).py(crate::ui::tokens::Space::SM).child(kit::status_label(status, label, cx));
        Some(row.when(!n.ok && !detail.is_empty() && !inline, |d| d.child(kit::caption(SharedString::from(detail), cx))))
    }

    pub(super) fn secret_row(&self, section: Section, id: &'static str, label: &'static str, enabled: bool, then: fn(&mut SettingsView, &mut Context<SettingsView>), cx: &mut Context<Self>) -> Div {
        let input = self.secret_input(section).map(|i| div().flex_1().min_w_0().child(i));
        let save = kit::button(id, Some(crate::ui::icons::Icon::Key), t(cx, label), kit::ButtonKind::Primary, enabled && self.idle(section), cx).on_click(cx.listener(move |this, _, _, cx| then(this, cx)));
        div().flex().items_center().gap(crate::ui::tokens::Space::MD).py(crate::ui::tokens::Space::SM).children(input).child(save)
    }
}
