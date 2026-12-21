use super::view::{ExtensionsView, card, group};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Tone};
use crate::ui::tokens::Space;
use crate::vm::channels::Load;
use crate::vm::extensions::{McpView, StatusView};
use crate::vm::status::Status;
use gpui::{Context, Div, SharedString, div, prelude::*};

fn flag(on: bool, cx: &gpui::App) -> Div {
    let (icon, tone, key) = if on { (Icon::Check, Tone::Status(Status::Done), "w6.ext.yes") } else { (Icon::Close, Tone::Tertiary, "w6.ext.no") };
    div().flex().items_center().gap(Space::SM).child(kit::icon(icon, tone, cx)).child(kit::caption(t(cx, key), cx))
}

fn mcp_state(s: &str) -> (Icon, Tone) {
    match s {
        "connected" => (Icon::Check, Tone::Status(Status::Done)),
        "needs-auth" | "needsAuth" => (Icon::Waiting, Tone::Status(Status::Waiting)),
        "failed" => (Icon::Error, Tone::Status(Status::Error)),
        _ => (Icon::Info, Tone::Tertiary),
    }
}

impl ExtensionsView {
    fn status_rows(&self, st: &StatusView, cx: &mut Context<Self>) -> Vec<Div> {
        let mut rows = vec![
            kit::setting_row(t(cx, "w6.ext.cli"), None, flag(st.cli, cx), cx),
            kit::setting_row(t(cx, "w6.ext.node"), None, flag(st.node, cx), cx),
            kit::setting_row(t(cx, "w6.ext.uv"), None, flag(st.uv, cx), cx),
            kit::setting_row(t(cx, "w6.ext.docker"), None, flag(st.docker, cx), cx),
            kit::setting_row(t(cx, "w6.ext.skills"), None, kit::mono(SharedString::from(format!("{} / {}", st.user_skills, st.project_skills)), Tone::Secondary, cx), cx),
            kit::setting_row(t(cx, "w6.ext.marketplaces"), None, kit::mono(SharedString::from(st.marketplaces.to_string()), Tone::Secondary, cx), cx),
        ];
        for (i, p) in st.plugins.iter().enumerate() {
            let scope = t(cx, &format!("w6.ext.scope.{}", p.scope));
            let control = self.plugin_control(i, p, flag(p.enabled, cx), cx);
            rows.push(kit::setting_row(SharedString::from(p.id.clone()), Some(scope), control, cx));
        }
        rows
    }

    fn mcp_rows(&self, list: &[McpView], cx: &mut Context<Self>) -> Vec<Div> {
        list.iter()
            .enumerate()
            .map(|(i, m)| {
                let (icon, tone) = mcp_state(&m.state);
                let sub = [m.plugin.clone(), Some(m.scopes.join(", ")).filter(|s| !s.is_empty())].into_iter().flatten().collect::<Vec<_>>().join(", ");
                let state = div().flex().items_center().gap(Space::SM).child(kit::icon(icon, tone, cx)).child(kit::caption(SharedString::from(m.state.clone()), cx)).children(self.mcp_login_button(i, &m.name, &m.state, cx));
                kit::setting_row(SharedString::from(m.name.clone()), Some(SharedString::from(sub)).filter(|s| !s.is_empty()), state, cx)
            })
            .collect()
    }

    pub(super) fn extensions_group(&self, cx: &mut Context<Self>) -> Div {
        let head = group(t(cx, "w6.ext.title"), cx);
        let mut out = head;
        match &self.status {
            Load::Idle | Load::Loading => out = out.child(kit::shimmer(2, cx)),
            Load::Failed(e) => out = out.child(kit::notice(t_args(cx, e.key(), &[("detail", e.detail())]), cx)),
            Load::Ready(None) => out = out.child(kit::notice(t(cx, "w6.ext.noCli"), cx)),
            Load::Ready(Some(st)) => out = out.child(card(self.status_rows(st, cx), cx)).child(self.catalog_group(&st.plugins, cx)),
        }
        let mcp = group(t(cx, "w6.ext.mcp"), cx);
        let mcp = match &self.mcp {
            Load::Idle | Load::Loading => mcp.child(kit::shimmer(1, cx)),
            Load::Failed(e) => mcp.child(kit::notice(t_args(cx, e.key(), &[("detail", e.detail())]), cx)),
            Load::Ready(list) if list.is_empty() => mcp.child(kit::caption(t(cx, "w6.ext.mcpEmpty"), cx)),
            Load::Ready(list) => mcp.child(card(self.mcp_rows(list, cx), cx)),
        };
        div().flex().flex_col().gap(crate::ui::tokens::parts::SettingsPage::GROUP_GAP).child(out).child(mcp)
    }
}
