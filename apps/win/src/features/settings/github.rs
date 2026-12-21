use super::accounts_setup::{Confirm, Note, Section};
use super::data::{card_of, state_line};
use super::view::SettingsView;
use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Tone};
use crate::ui::tokens::Space;
use crate::vm::channels::Load;
use crate::vm::setup_github::{self as gh, GhRow};
use gpui::{Context, Div, SharedString, div, prelude::*};
use serde_json::Value;

impl SettingsView {
    pub fn github_rows(&self) -> Vec<GhRow> {
        self.value(gh::LIST).map(gh::rows).unwrap_or_default()
    }

    fn store_gh(&mut self, v: &Value) {
        self.data.insert(gh::LIST, Load::Ready(v.clone()));
    }

    pub fn add_github(&mut self, cx: &mut Context<Self>) {
        let Some(token) = self.take_secret(Section::GitHub, cx) else {
            self.set_note(Section::GitHub, Some(Note { key: "w9.err.empty", ok: false, detail: None }));
            cx.notify();
            return;
        };
        let args = gh::token_args(&token);
        self.setup_call(
            Section::GitHub,
            gh::ADD,
            args,
            Some(token),
            |this, v, _| {
                this.store_gh(v);
                this.ok_note(Section::GitHub, "w9.gh.added");
            },
            cx,
        );
    }

    pub fn remove_github(&mut self, id: &str, cx: &mut Context<Self>) {
        self.ask_confirm(Confirm::RemoveGitHub(id.to_owned()), cx);
    }

    pub fn confirm_remove_github(&mut self, cx: &mut Context<Self>) {
        let Some(Confirm::RemoveGitHub(id)) = self.setup.confirm.clone() else { return };
        if !self.github_rows().iter().any(|r| r.id == id) {
            self.drop_confirm(cx);
            return;
        }
        self.setup_call(
            Section::GitHub,
            gh::REMOVE,
            gh::id_args(&id),
            None,
            |this, v, _| {
                this.store_gh(v);
                this.ok_note(Section::GitHub, "w9.gh.removed");
            },
            cx,
        );
    }

    pub fn default_github(&mut self, id: &str, cx: &mut Context<Self>) {
        self.setup_call(Section::GitHub, gh::DEFAULT, gh::id_args(id), None, |this, v, _| this.store_gh(v), cx);
    }

    fn github_line(&self, i: usize, r: &GhRow, cx: &mut Context<Self>) -> Div {
        let idle = self.idle(Section::GitHub);
        let title = match &r.name {
            Some(n) => format!("{} ({n})", r.login),
            None => r.login.clone(),
        };
        let mut actions = div().flex().flex_wrap().items_center().justify_end().gap(Space::SM).flex_none();
        if r.default {
            actions = actions.child(kit::tag(t(cx, "set.int.default"), cx));
        } else {
            let id = r.id.clone();
            actions = actions.child(
                kit::button(SharedString::from(format!("w9-gh-default-{i}")), None, t(cx, "w9.gh.makeDefault"), ButtonKind::Ghost, idle, cx)
                    .on_click(cx.listener(move |this, _, _, cx| this.default_github(&id, cx))),
            );
        }
        let id = r.id.clone();
        actions = actions.child(
            kit::button(SharedString::from(format!("w9-gh-remove-{i}")), Some(Icon::Trash), t(cx, "w9.gh.remove"), ButtonKind::Ghost, idle, cx)
                .on_click(cx.listener(move |this, _, _, cx| this.remove_github(&id, cx))),
        );
        let asking = self.setup.confirm == Some(Confirm::RemoveGitHub(r.id.clone()));
        let line = div()
            .flex()
            .items_center()
            .gap(Space::MD)
            .child(kit::icon(Icon::Account, Tone::Secondary, cx))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(kit::truncate(SharedString::from(title)))
                    .children(r.scope_text().map(|s| kit::caption(SharedString::from(s), cx))),
            )
            .child(actions);
        let col = div().flex().flex_col().child(line);
        if asking { col.child(self.confirm_row(Section::GitHub, "w9-gh-remove", "w9.gh.removeAsk", "w9.gh.remove", Self::confirm_remove_github, cx)) } else { col }
    }

    pub(super) fn github_card(&self, cx: &mut Context<Self>) -> Div {
        let load = self.data(gh::LIST).clone();
        let col = super::look::group(t(cx, "set.int.github"), cx);
        if let Some(s) = state_line(&load, cx) {
            return col.child(s);
        }
        let mut rows: Vec<Div> = self.github_rows().iter().enumerate().map(|(i, r)| self.github_line(i, r, cx)).collect();
        if rows.is_empty() {
            rows.push(kit::caption(t(cx, "set.int.githubEmpty"), cx));
        }
        let create = kit::button("w9-gh-create", Some(Icon::Link), t(cx, "w9.gh.create"), ButtonKind::Ghost, true, cx).on_click(cx.listener(|_, _, _, cx| cx.open_url(gh::TOKEN_URL)));
        rows.push(
            div()
                .flex()
                .flex_col()
                .gap(Space::SM)
                .py(Space::SM)
                .child(kit::body(t(cx, "w9.gh.addTitle"), cx))
                .child(kit::caption(t(cx, "w9.gh.addHint"), cx))
                .child(div().flex().justify_end().child(create))
                .child(self.secret_row(Section::GitHub, "w9-gh-add", "w9.gh.add", true, Self::add_github, cx)),
        );
        rows.extend(self.note_line(Section::GitHub, cx));
        self.flash_row("github", col.child(card_of(rows, cx)), cx)
    }
}
