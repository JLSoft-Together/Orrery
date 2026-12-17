use super::view::NewSessionView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit;
use crate::ui::tokens::Space;
use crate::vm::status::Status;
use core_vm::workspace::templates::template_args_preview;
use gpui::{AnyElement, Context, IntoElement, SharedString, div, prelude::*};

pub fn clock(at_secs: i64) -> String {
    jiff::Timestamp::from_second(at_secs).map(|t| t.to_zoned(jiff::tz::TimeZone::system()).strftime("%H:%M").to_string()).unwrap_or_default()
}

impl NewSessionView {
    pub(super) fn soon_note(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let s = self.model.soon()?;
        let text = t_args(cx, "launch.soon", &[("provider", t(cx, if s.provider == "claude" { "sbar.claude" } else { "sbar.codex" }).to_string()), ("at", clock(s.at)), ("min", s.minutes.to_string())]);
        Some(kit::status_label(Status::Waiting, text, cx).into_any_element())
    }

    pub(super) fn recent_row(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let recent = self.model.recent();
        if recent.is_empty() {
            return None;
        }
        let mut row = div().flex().flex_wrap().gap(Space::SM);
        for p in recent {
            let path = p.path.clone();
            let on = self.model.project.as_deref() == Some(p.path.as_str());
            row = row.child(kit::filter_chip(SharedString::from(format!("launch-recent-{path}")), Some(Icon::Clock), SharedString::from(p.name.clone()), None, on, cx).on_click(cx.listener(move |this, _, _, cx| {
                this.model.select_project(&path);
                cx.notify();
            })));
        }
        Some(kit::field_group(t(cx, "launch.recent"), row, cx).into_any_element())
    }

    pub(super) fn templates_row(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.model.agent.program().is_none() || !self.model.machine().is_some_and(|m| m.info.is_local()) {
            return None;
        }
        let mut row = div().flex().flex_wrap().items_center().gap(Space::SM);
        for tpl in self.model.templates_here() {
            let id = tpl.id.clone();
            let on = self.model.template.as_deref() == Some(tpl.id.as_str());
            row = row.child(kit::filter_chip(SharedString::from(format!("launch-tpl-{id}")), None, SharedString::from(tpl.name.clone()), None, on, cx).on_click(cx.listener(move |this, _, _, cx| {
                this.model.toggle_template(&id);
                cx.notify();
            })));
        }
        if let Some(sel) = self.model.selected_template() {
            let id = sel.id.clone();
            row = row.child(kit::filter_chip("launch-tpl-edit", Some(Icon::Edit), t(cx, "tpl.edit"), None, false, cx).on_click(cx.listener(move |this, _, window, cx| this.open_form(Some(&id), window, cx))));
        }
        row = row.child(kit::filter_chip("launch-tpl-new", Some(Icon::Plus), t(cx, "tpl.new"), None, false, cx).on_click(cx.listener(|this, _, window, cx| this.open_form(None, window, cx))));
        let mut col = div().flex().flex_col().gap(Space::XS).child(row);
        if let Some(sel) = self.model.selected_template() {
            col = col.child(kit::caption(SharedString::from(template_args_preview(sel)), cx));
        }
        Some(kit::field_group(t(cx, "tpl.title"), col, cx).into_any_element())
    }

    pub(super) fn accounts_row(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.model.show_accounts() {
            return None;
        }
        let now = self.model.account_now().map(str::to_owned);
        let mut row = div().flex().flex_wrap().gap(Space::SM);
        for a in self.model.accounts_here() {
            let id = a.id.clone();
            let on = now.as_deref() == Some(a.id.as_str());
            row = row.child(kit::filter_chip(SharedString::from(format!("launch-acc-{id}")), Some(Icon::Account), SharedString::from(a.label.clone()), None, on, cx).on_click(cx.listener(move |this, _, _, cx| {
                this.model.set_account(&id);
                cx.notify();
            })));
        }
        let col = div().flex().flex_col().gap(Space::XS).child(row).child(kit::caption(t(cx, "launch.account.note"), cx));
        Some(kit::field_group(t(cx, "launch.account"), col, cx).into_any_element())
    }
}
