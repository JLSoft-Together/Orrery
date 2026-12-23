use super::view::{ExtensionsView, card, group};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind};
use crate::ui::tokens::Space;
use crate::vm::channels;
use crate::vm::extensions::PluginView;
use crate::vm::setup_plugins::{self as sp, CatalogPlugin};
use crate::vm::status::Status;
use gpui::{Context, Div, PromptLevel, SharedString, Window, div, prelude::*};
use serde_json::Value;

impl ExtensionsView {
    fn ask(&self, window: &mut Window, cx: &mut Context<Self>, title: SharedString, body: SharedString, ok: SharedString, then: impl FnOnce(&mut Self, &mut Context<Self>) + 'static) {
        let cancel = t(cx, "set.cancel");
        let answer = window.prompt(PromptLevel::Warning, &title, Some(&body), &[ok.as_ref(), cancel.as_ref()], cx);
        cx.spawn(async move |this, cx| {
            if answer.await == Ok(0) {
                let _ = this.update(cx, |v, cx| then(v, cx));
            }
        })
        .detach();
    }

    pub fn run_ext(&mut self, channel: &'static str, args: Vec<Value>, owner: String, cx: &mut Context<Self>) {
        if self.busy.is_some() {
            return;
        }
        self.busy = Some(owner);
        self.failure = None;
        cx.notify();
        channels::request(cx, channel, args, |this, r, cx| {
            this.busy = None;
            match r.map(|v| sp::outcome(&v)) {
                Ok(Ok(())) => this.reload(cx),
                Ok(Err(e)) if e.silent() => {}
                Ok(Err(e)) => this.failure = Some(e.key()),
                Err(e) => this.failure = Some(e.key().to_owned()),
            }
            cx.notify();
        });
    }

    pub fn install_plugin(&mut self, entry: CatalogPlugin, cx: &mut Context<Self>) {
        self.run_ext(sp::INSTALL, sp::install_args(&entry), entry.id.to_owned(), cx);
    }

    pub fn remove_plugin(&mut self, plugin: PluginView, cx: &mut Context<Self>) {
        self.run_ext(sp::REMOVE, sp::remove_args(&plugin, self.dir()), plugin.id.clone(), cx);
    }

    pub fn login_mcp(&mut self, name: String, window: &mut Window, cx: &mut Context<Self>) {
        let Some(args) = sp::login_args(&name, self.dir()) else { return };
        let title = t_args(cx, "w6.mcp.loginTitle", &[("name", name.clone())]);
        let (body, ok) = (t(cx, "w6.mcp.loginBody"), t(cx, "w6.mcp.login"));
        self.ask(window, cx, title, body, ok, move |this, cx| this.run_ext(sp::LOGIN, args, name, cx));
    }

    pub(super) fn plugin_control(&self, i: usize, p: &PluginView, flag: Div, cx: &mut Context<Self>) -> Div {
        let plugin = p.clone();
        let remove = kit::button(("ext-plugin-remove", i), Some(Icon::Trash), t(cx, "w6.plugin.remove"), ButtonKind::Ghost, !self.busy(), cx)
            .on_click(cx.listener(move |this, _, _, cx| this.remove_plugin(plugin.clone(), cx)));
        div().flex().items_center().gap(Space::MD).child(flag).child(remove)
    }

    pub(super) fn mcp_login_button(&self, i: usize, name: &str, state: &str, cx: &mut Context<Self>) -> Option<gpui::Stateful<Div>> {
        if !sp::needs_login(state) || !sp::login_ok(name) {
            return None;
        }
        let n = name.to_owned();
        Some(kit::button(("ext-mcp-login", i), Some(Icon::Key), t(cx, "w6.mcp.login"), ButtonKind::Secondary, !self.busy(), cx).on_click(cx.listener(move |this, _, window, cx| this.login_mcp(n.clone(), window, cx))))
    }

    pub(super) fn catalog_group(&self, have: &[PluginView], cx: &mut Context<Self>) -> Div {
        let mut rows = Vec::new();
        for (i, entry) in sp::CATALOG.iter().enumerate() {
            let control = if sp::installed(entry, have) {
                div().child(kit::status_label(Status::Done, t(cx, "w6.plugin.installed"), cx))
            } else {
                let e = *entry;
                let busy_here = self.busy.as_deref() == Some(entry.id);
                let label = t(cx, if busy_here { "w6.plugin.installing" } else { "w6.plugin.install" });
                div().child(kit::button(("ext-plugin-install", i), Some(Icon::Download), label, ButtonKind::Secondary, !self.busy(), cx).on_click(cx.listener(move |this, _, _, cx| this.install_plugin(e, cx))))
            };
            rows.push(kit::setting_row(SharedString::from(entry.name), Some(SharedString::from(entry.plugins.join(", "))), control, cx));
        }
        group(t(cx, "w6.plugin.title"), cx).child(card(rows, cx)).child(kit::caption(t(cx, "w6.plugin.hint"), cx))
    }
}

#[cfg(test)]
#[path = "plugins_flows.rs"]
mod flows;
