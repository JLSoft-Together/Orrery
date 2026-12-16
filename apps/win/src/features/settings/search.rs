use super::pages::SettingsPage;
use super::view::SettingsView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Tone};
use crate::ui::tokens::Space;
use crate::vm::settings_reg::search;
use core_vm::settings::SettingsHit;
use gpui::{AnyElement, App, Context, Div, SharedString, IntoElement, div, prelude::*};
use std::time::Duration;

impl SettingsView {
    pub(super) fn search_box(&self, _cx: &App) -> Div {
        div().pb(Space::SM).child(self.search.clone())
    }

    pub fn search_hits(&self, cx: &App) -> Vec<SettingsHit> {
        search(&self.query, &self.env, &|k| t(cx, k).to_string()).into_iter().filter(|h| super::registry::hit_visible(h, &self.env)).collect()
    }

    pub fn jump_first(&mut self, cx: &mut Context<Self>) -> bool {
        let hits = self.search_hits(cx);
        match super::registry::first_hit(&hits) {
            Some(h) => {
                self.jump(h, cx);
                true
            }
            None => false,
        }
    }

    pub fn set_query(&mut self, q: &str, cx: &mut Context<Self>) {
        self.search.update(cx, |s, cx| s.set_text(q, cx));
        self.query = q.to_owned();
        cx.notify();
    }

    pub fn jump(&mut self, h: &SettingsHit, cx: &mut Context<Self>) {
        if let Some(p) = SettingsPage::parse(&h.page) {
            self.set_query("", cx);
            self.set_page(p, cx);
            self.flash = Some(h.id.clone());
            kit::delayed(cx, Duration::from_millis(u64::from(super::registry::FLASH_MS)), |v, cx| {
                v.flash = None;
                cx.notify();
            });
        }
    }

    pub fn flashing(&self) -> Option<&str> {
        self.flash.as_deref()
    }

    pub(super) fn search_results(&self, cx: &mut Context<Self>) -> AnyElement {
        let hits = self.search_hits(cx);
        let mut col = div().flex().flex_col().gap(Space::XXS).child(kit::caption(t_args(cx, "set.searchCount", &[("count", hits.len().to_string())]), cx));
        for (i, h) in hits.into_iter().enumerate() {
            let page = SettingsPage::parse(&h.page).map(|p| t(cx, p.key())).unwrap_or_default();
            let name = format!("set-hit-{i}");
            col = col.child(
                kit::row(&name, h.label.clone(), false, cx)
                    .child(kit::icon(Icon::ChevronRight, Tone::Tertiary, cx))
                    .child(kit::truncate(SharedString::from(h.label.clone())).flex_1())
                    .child(kit::caption(page, cx))
                    .on_click(cx.listener(move |this, _, _, cx| this.jump(&h, cx))),
            );
        }
        col.into_any_element()
    }

    pub(super) fn status_line(&self, cx: &App) -> Option<Div> {
        if let Some(e) = &self.error {
            return Some(kit::banner(Icon::Error, crate::vm::status::Status::Error, cx).child(t_args(cx, e.key(), &[("detail", e.detail())])));
        }
        if let Some(b) = self.busy {
            return Some(kit::notice(t_args(cx, "set.busy", &[("what", b.trim_start_matches("ccm:").to_owned())]), cx));
        }
        self.note.map(|n| kit::notice(t(cx, n), cx))
    }

    pub(super) fn flash_row(&self, id: &'static str, row: Div, cx: &App) -> Div {
        if self.flash.as_deref() == Some(id) { row.bg(crate::ui::theme::theme(cx).fill_strong).rounded(crate::ui::tokens::Radius::CONTROL).px(Space::SM) } else { row }
    }
}
