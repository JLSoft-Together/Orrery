use super::accounts_setup::{Confirm, Section};
use super::data::state_line;
use super::view::SettingsView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind};
use crate::ui::theme::theme;
use crate::ui::tokens::Space;
use crate::ui::tokens::parts::SettingsPage as S;
use crate::vm::setup_accounts::{self as acc, Group, Login, Phase, Row};
use crate::vm::setup_secret::now_ms;
use crate::vm::status::Status;
use core_vm::accounts::expiry::ExpiryUnit;
use gpui::{AnyElement, Context, Div, SharedString, div, prelude::*};
use serde_json::{Value, json};

fn title_key(provider: &str) -> &'static str {
    if provider == "codex" { "settings.accounts.codex" } else { "settings.accounts.claude" }
}

fn phase_status(p: Phase) -> Status {
    match p {
        Phase::Waiting => Status::Waiting,
        Phase::Done => Status::Done,
        Phase::Cancelled => Status::Idle,
        Phase::Failed | Phase::Duplicate => Status::Error,
    }
}

impl SettingsView {
    pub fn account_groups(&self) -> Vec<Group> {
        let v = self.value(acc::LIST).cloned().unwrap_or(Value::Null);
        let now = now_ms();
        acc::providers().into_iter().map(|p| acc::group(&v, p, now)).collect()
    }

    fn login_of(&self, provider: &str) -> Option<&Login> {
        self.setup.logins.iter().find(|l| l.provider == provider)
    }

    pub fn pick_account(&mut self, provider: &'static str, id: &str, cx: &mut Context<Self>) {
        self.setup_call(Section::Accounts, acc::PICK, acc::pick_args(provider, id), None, |this, _, cx| this.fetch(acc::LIST, Vec::new(), cx), cx);
    }

    pub fn add_account(&mut self, provider: &'static str, cx: &mut Context<Self>) {
        self.setup_call(
            Section::Accounts,
            acc::ADD,
            vec![json!(provider)],
            None,
            move |this, v, _| match acc::added_id(v) {
                Some(id) => acc::merge_login(&mut this.setup.logins, Login::waiting(provider, &id)),
                None => this.set_note(Section::Accounts, Some(super::accounts_setup::Note { key: "w9.acc.err.start", ok: false, detail: None })),
            },
            cx,
        );
    }

    pub fn relogin_account(&mut self, provider: &'static str, id: &str, cx: &mut Context<Self>) {
        let owned = id.to_owned();
        self.setup_call(Section::Accounts, acc::RELOGIN, acc::pick_args(provider, id), None, move |this, _, _| acc::merge_login(&mut this.setup.logins, Login::waiting(provider, &owned)), cx);
    }

    pub fn cancel_login(&mut self, provider: &'static str, id: &str, cx: &mut Context<Self>) {
        let owned = id.to_owned();
        self.setup_call(
            Section::Accounts,
            acc::CANCEL,
            acc::pick_args(provider, id),
            None,
            move |this, _, _| acc::merge_login(&mut this.setup.logins, Login { provider: provider.to_owned(), id: owned, phase: Phase::Cancelled, reason: None }),
            cx,
        );
    }

    pub fn confirm_remove_account(&mut self, cx: &mut Context<Self>) {
        let Some(Confirm::RemoveAccount(p, id)) = self.setup.confirm.clone() else { return };
        let provider = if p == "codex" { "codex" } else { "claude" };
        let still = self.account_groups().into_iter().filter(|g| g.provider == provider).flat_map(|g| g.rows).any(|r| r.id == id && r.can_remove());
        if !still {
            self.set_note(Section::Accounts, Some(super::accounts_setup::Note { key: "w9.acc.err.changed", ok: false, detail: None }));
            self.drop_confirm(cx);
            return;
        }
        let in_use = acc::in_use(cx, provider);
        self.setup_call(
            Section::Accounts,
            acc::REMOVE,
            acc::remove_args(provider, &id, &in_use),
            None,
            |this, _, cx| {
                this.ok_note(Section::Accounts, "w9.acc.removed");
                this.fetch(acc::LIST, Vec::new(), cx);
            },
            cx,
        );
    }

    fn account_line(&self, provider: &'static str, i: usize, r: &Row, cx: &mut Context<Self>) -> Div {
        let idle = self.idle(Section::Accounts);
        let name = if r.system { t(cx, "settings.accounts.thisMachine").to_string() } else { r.email.clone().unwrap_or_else(|| r.id.clone()) };
        let sub = [r.email.clone().filter(|_| r.system), r.plan.clone()].into_iter().flatten().collect::<Vec<_>>().join(", ");
        let state = if r.logged_in { kit::status_label(Status::Done, t(cx, "set.accounts.in"), cx) } else { kit::status_label(Status::Idle, t(cx, "set.accounts.out"), cx) };
        let expiry = r.expiry.map(|e| {
            let key = if e.unit == ExpiryUnit::M { "w9.acc.expiresM" } else { "w9.acc.expiresH" };
            kit::status_label(Status::Waiting, t_args(cx, key, &[("n", e.value.to_string())]), cx)
        });
        let id = r.id.clone();
        let picked = r.picked;
        let pick = div()
            .id(SharedString::from(format!("w9-acc-pick-{provider}-{i}")))
            .flex_none()
            .cursor_pointer()
            .child(kit::radio(picked, cx))
            .on_click(cx.listener(move |this, _, _, cx| {
                if !picked {
                    this.pick_account(provider, &id, cx);
                }
            }));
        let mut actions = div().flex().flex_wrap().items_center().justify_end().gap(Space::SM).flex_none();
        if r.can_relogin() {
            let id = r.id.clone();
            actions = actions.child(
                kit::button(SharedString::from(format!("w9-acc-relogin-{provider}-{i}")), Some(Icon::Refresh), t(cx, "w9.acc.relogin"), ButtonKind::Ghost, idle, cx)
                    .on_click(cx.listener(move |this, _, _, cx| this.relogin_account(provider, &id, cx))),
            );
        }
        if r.can_remove() {
            let id = r.id.clone();
            actions = actions.child(
                kit::button(SharedString::from(format!("w9-acc-remove-{provider}-{i}")), Some(Icon::Trash), t(cx, "w9.acc.remove"), ButtonKind::Ghost, idle, cx)
                    .on_click(cx.listener(move |this, _, _, cx| this.ask_confirm(Confirm::RemoveAccount(provider.to_owned(), id.clone()), cx))),
            );
        }
        let asking = self.setup.confirm == Some(Confirm::RemoveAccount(provider.to_owned(), r.id.clone()));
        let line = div()
            .flex()
            .items_center()
            .gap(Space::MD)
            .min_h(S::ROW_MIN_H)
            .py(S::ROW_PAD_Y)
            .child(pick)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(Space::XXS)
                    .child(kit::truncate(SharedString::from(name)))
                    .when(!sub.is_empty(), |d| d.child(kit::caption(SharedString::from(sub), cx)))
                    .child(div().flex().flex_wrap().gap(Space::MD).child(state).children(expiry)),
            )
            .child(actions);
        let mut col = div().flex().flex_col().when(i > 0, |d| d.border_t_1().border_color(theme(cx).line)).child(line);
        if asking {
            col = col.child(self.remove_ask(cx));
        }
        col
    }

    fn remove_ask(&self, cx: &mut Context<Self>) -> Div {
        let yes = kit::button("w9-acc-remove-yes", Some(Icon::Trash), t(cx, "w9.acc.remove"), ButtonKind::Danger, self.idle(Section::Accounts), cx)
            .on_click(cx.listener(|this, _, _, cx| this.confirm_remove_account(cx)));
        let no = kit::button("w9-acc-remove-no", None, t(cx, "w9.cancel"), ButtonKind::Secondary, true, cx).on_click(cx.listener(|this, _, _, cx| this.drop_confirm(cx)));
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(Space::MD)
            .pb(Space::MD)
            .child(div().flex_1().min_w_0().child(kit::status_label(Status::Waiting, t(cx, "w9.acc.removeAsk"), cx)))
            .child(no)
            .child(yes)
    }

    fn login_banner(&self, provider: &'static str, cx: &mut Context<Self>) -> Option<Div> {
        let l = self.login_of(provider)?.clone();
        let label = t(cx, l.key());
        let mut row = div().flex().flex_wrap().items_center().gap(Space::MD).py(Space::SM).child(div().flex_1().min_w_0().child(kit::status_label(phase_status(l.phase), label, cx)));
        if l.phase == Phase::Waiting {
            let id = l.id.clone();
            row = row.child(
                kit::button(SharedString::from(format!("w9-acc-cancel-{provider}")), None, t(cx, "w9.cancel"), ButtonKind::Secondary, true, cx)
                    .on_click(cx.listener(move |this, _, _, cx| this.cancel_login(provider, &id, cx))),
            );
        }
        Some(row)
    }

    fn provider_card(&self, g: &Group, cx: &mut Context<Self>) -> Div {
        let provider = g.provider;
        let mut card = super::look::card(cx);
        if let Some(on) = g.auto {
            card = card.child(
                div()
                    .id(SharedString::from(format!("w9-acc-pick-{provider}-auto")))
                    .flex()
                    .items_center()
                    .gap(Space::MD)
                    .min_h(S::ROW_MIN_H)
                    .cursor_pointer()
                    .child(kit::radio(on, cx))
                    .child(kit::truncate(t(cx, "set.accounts.auto")))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if !on {
                            this.pick_account(provider, acc_auto(), cx);
                        }
                    })),
            );
        }
        for (i, r) in g.rows.iter().enumerate() {
            card = card.child(self.account_line(provider, i + usize::from(g.auto.is_some()), r, cx));
        }
        let waiting = self.login_of(provider).is_some_and(|l| l.phase == Phase::Waiting);
        let add = kit::button(SharedString::from(format!("w9-acc-add-{provider}")), Some(Icon::Plus), t(cx, "w9.acc.add"), ButtonKind::Secondary, !waiting && self.idle(Section::Accounts), cx)
            .on_click(cx.listener(move |this, _, _, cx| this.add_account(provider, cx)));
        let foot = div().flex().flex_col().gap(Space::SM).border_t_1().border_color(theme(cx).line).py(Space::MD).children(self.login_banner(provider, cx)).child(div().flex().justify_end().child(add));
        super::look::field(t(cx, title_key(provider)), card.child(foot), cx)
    }

    pub(super) fn accounts_page(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let load = self.data(acc::LIST).clone();
        let mut col = div().flex().flex_col().gap(S::GROUP_GAP).child(kit::caption(t(cx, "settings.accounts.note"), cx));
        if let Some(s) = state_line(&load, cx) {
            return col.child(s).into_any_element();
        }
        col = col.children(self.note_line(Section::Accounts, cx));
        for g in self.account_groups() {
            col = col.child(self.provider_card(&g, cx));
        }
        col.child(kit::caption(t(cx, "w9.acc.loginHint"), cx)).into_any_element()
    }
}

fn acc_auto() -> &'static str {
    core_vm::accounts::view::AUTO_PICK
}
