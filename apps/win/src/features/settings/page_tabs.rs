use super::pages::SettingsPage;
use super::view::SettingsView;
use crate::ui::i18n::t;
use crate::ui::kit::{self, e2e_id, mark};
use crate::ui::theme::theme;
use crate::ui::tokens::parts::SettingsPage as S;
use crate::ui::tokens::Space;
use core_vm::settings::SettingsHit;
use gpui::{AnyView, App, Context, Div, FontWeight, SharedString, div, prelude::*};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tab {
    pub id: &'static str,
    pub key: &'static str,
}

const fn tab(id: &'static str, key: &'static str) -> Tab {
    Tab { id, key }
}

pub const NAV: [(&str, &[SettingsPage]); 4] = [
    ("k1.nav.app", &[SettingsPage::General, SettingsPage::Appearance, SettingsPage::Workspace, SettingsPage::Notify, SettingsPage::Shortcuts]),
    ("k1.nav.connect", &[SettingsPage::Remote, SettingsPage::Telegram, SettingsPage::Devices]),
    ("k1.nav.agent", &[SettingsPage::Accounts, SettingsPage::Integrations]),
    ("k1.nav.machine", &[SettingsPage::Data, SettingsPage::About]),
];

const APPEARANCE: &[Tab] = &[tab("theme", "k1.tab.theme"), tab("custom", "k1.tab.custom"), tab("layout", "k1.tab.layout")];
const WORKSPACE: &[Tab] = &[tab("pane", "k1.tab.pane"), tab("agent", "k1.tab.agent"), tab("editor", "k1.tab.editor"), tab("prompts", "k1.tab.prompts")];
const NOTIFY: &[Tab] = &[tab("events", "k1.tab.events"), tab("quiet", "k1.tab.quiet"), tab("remind", "k1.tab.remind"), tab("push", "k1.tab.push")];
const REMOTE: &[Tab] = &[tab("phones", "k1.tab.phones"), tab("away", "k1.tab.away"), tab("share", "k1.tab.share"), tab("security", "k1.tab.security")];
const TELEGRAM: &[Tab] = &[tab("bot", "k1.tab.bot"), tab("times", "k1.tab.times"), tab("routes", "k1.tab.routes"), tab("templates", "k1.tab.templates")];
const ACCOUNTS: &[Tab] = &[tab("claude", "k1.tab.claude"), tab("codex", "k1.tab.codex")];
const INTEGRATIONS: &[Tab] = &[tab("github", "k1.tab.github"), tab("hooks", "k1.tab.hooks"), tab("mcp", "k1.tab.mcp"), tab("plugins", "k1.tab.plugins"), tab("capture", "k1.tab.capture")];

impl SettingsPage {
    pub fn tabs(self) -> &'static [Tab] {
        match self {
            SettingsPage::Appearance => APPEARANCE,
            SettingsPage::Workspace => WORKSPACE,
            SettingsPage::Notify => NOTIFY,
            SettingsPage::Remote => REMOTE,
            SettingsPage::Telegram => TELEGRAM,
            SettingsPage::Accounts => ACCOUNTS,
            SettingsPage::Integrations => INTEGRATIONS,
            _ => &[],
        }
    }
}

pub fn first_tab(page: SettingsPage) -> &'static str {
    page.tabs().first().map_or("", |t| t.id)
}

pub fn tab_of(page: SettingsPage, entry: &str) -> &'static str {
    match (page, entry) {
        (SettingsPage::Appearance, "uiFont" | "codeFont" | "codesize" | "appzoom" | "density" | "footerSys" | "motion") => "layout",
        (SettingsPage::Workspace, "clickMenu" | "menuToast" | "secretGuard" | "compactAuto" | "agentShim") => "agent",
        (SettingsPage::Workspace, "autoSave" | "minimap" | "shell" | "shellDone" | "shortcuts") => "editor",
        (SettingsPage::Workspace, "savedPrompts") => "prompts",
        (SettingsPage::Notify, "quiet" | "idle") => "quiet",
        (SettingsPage::Notify, "break" | "stuck" | "contextWarn" | "budget") => "remind",
        (SettingsPage::Notify, "phone") => "push",
        (SettingsPage::Remote, "remoteRelay" | "remotePush" | "remoteAwake") => "away",
        (SettingsPage::Remote, "remoteInstall") => "share",
        (SettingsPage::Remote, "remoteLog" | "remoteBlocked" | "remoteTrusted" | "remoteAccess") => "security",
        (SettingsPage::Telegram, "tgQuiet" | "tgDigest" | "tgSummary" | "tgBrief") => "times",
        (SettingsPage::Telegram, "tgGroup" | "tgTopicsAll") => "routes",
        (SettingsPage::Telegram, "tgTemplates") => "templates",
        (SettingsPage::Integrations, "statusLine") => "plugins",
        (SettingsPage::Integrations, "capture") => "capture",
        _ => first_tab(page),
    }
}

pub fn page_of(h: &SettingsHit) -> Option<SettingsPage> {
    if h.id == "remoteAwake" { Some(SettingsPage::Remote) } else { SettingsPage::parse(&h.page) }
}

pub fn row_of(entry: &str) -> &str {
    match entry {
        "remoteConnect" | "remoteAdd" => "remoteDevices",
        "remoteInstall" => "remoteApk",
        "remoteTrusted" => "remoteTrust",
        "remoteBlocked" | "remoteAccess" => "remoteLog",
        "savedPrompts" => "prompts",
        "devicesList" | "devicesAdb" => "devices",
        "codesize" => "termFont",
        "tgToken" | "tgPair" | "tgReceive" => "telegram",
        "tgDigest" => "tgSummary",
        "tgTopicsAll" => "tgGroup",
        e => e,
    }
}

#[derive(Clone)]
pub struct ExtHost {
    pub view: AnyView,
    pub select: Rc<dyn Fn(&str, &mut App)>,
    pub count: Rc<dyn Fn(&str, &App) -> Option<usize>>,
}

impl SettingsView {
    pub fn tab_id(&self) -> &'static str {
        self.tab
    }

    pub fn set_tab(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(next) = self.page.tabs().iter().find(|t| t.id == id) else { return };
        if self.tab != next.id {
            self.tab = next.id;
            self.scroll_top();
            self.remote.log_all = false;
        }
        self.sync_ext(cx);
        cx.notify();
    }

    pub(super) fn sync_ext(&self, cx: &mut Context<Self>) {
        if let Some(h) = self.ext.as_ref().filter(|_| self.page == SettingsPage::Integrations) {
            let select = h.select.clone();
            select(self.tab, cx);
        }
    }

    pub fn integrations_extra(&self) -> Option<&AnyView> {
        self.ext.as_ref().map(|h| &h.view)
    }

    pub fn set_integrations_extra(&mut self, host: ExtHost, cx: &mut Context<Self>) {
        self.ext = Some(host);
        self.sync_ext(cx);
        cx.notify();
    }

    fn tab_count(&self, id: &str, cx: &App) -> Option<usize> {
        let n = match id {
            "phones" => self.value(crate::vm::remote_model::STATUS).map_or(0, |v| crate::vm::remote_model::phones(v).len()),
            "routes" => crate::vm::setup_tele_routes::routes(&self.tele_state(), "").len(),
            "templates" => crate::vm::setup_tele_routes::templates(&self.tele_state()).len(),
            "hooks" | "mcp" => self.ext.as_ref().and_then(|h| (h.count)(id, cx)).unwrap_or(0),
            _ => 0,
        };
        (n > 0).then_some(n)
    }

    pub(super) fn tab_bar(&self, cx: &mut Context<Self>) -> Option<Div> {
        let tabs = self.page.tabs();
        if tabs.is_empty() || self.lock().is_some() {
            return None;
        }
        let (ink, muted, line, accent) = {
            let th = theme(cx);
            (th.ink, th.ink_muted, th.line, th.accent)
        };
        let mut bar = div().debug_selector(|| "set-tabs".into()).flex().flex_wrap().gap_x(S::TAB_GAP).border_b_1().border_color(line);
        for tb in tabs {
            let (id, on) = (tb.id, tb.id == self.tab);
            let node = mark(e2e_id("tab", &format!("settings-{id}")), "tab").value(if on { "on" } else { "off" });
            let count = self.tab_count(id, cx).map(|n| kit::caption(SharedString::from(n.to_string()), cx));
            bar = bar.child(
                div()
                    .id(SharedString::from(format!("settings-tab-{id}")))
                    .debug_selector(move || format!("set-tab-{id}"))
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(Space::SM)
                    .h(S::TAB_H)
                    .border_b_2()
                    .border_color(if on { accent } else { gpui::transparent_black() })
                    .text_size(S::NAV_TEXT)
                    .line_height(S::NAV_LINE)
                    .font_weight(if on { FontWeight::SEMIBOLD } else { FontWeight::MEDIUM })
                    .text_color(if on { ink } else { muted })
                    .whitespace_nowrap()
                    .cursor_pointer()
                    .hover(move |s| s.text_color(ink))
                    .child(t(cx, tb.key))
                    .children(count)
                    .children(node)
                    .on_click(cx.listener(move |this, _, _, cx| this.set_tab(id, cx))),
            );
        }
        Some(bar)
    }

    pub(super) fn page_head(&self, cx: &mut Context<Self>) -> Div {
        let title = super::look::page_title(t(cx, self.page.key()), cx);
        let head = div().w_full().max_w(S::COLUMN).flex().flex_col().gap(Space::LG).child(title).children(self.tab_bar(cx));
        div().flex_none().w_full().flex().justify_center().px(S::COLUMN_MARGIN).pt(Space::X4L).child(head)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::settings_reg::entries;

    #[test]
    fn the_nav_lists_every_page_once() {
        let mut seen: Vec<&str> = NAV.iter().flat_map(|(_, l)| l.iter().map(|p| p.id())).collect();
        let mut all: Vec<&str> = SettingsPage::ALL.iter().map(|p| p.id()).collect();
        seen.sort_unstable();
        all.sort_unstable();
        assert_eq!(seen, all);
    }

    #[test]
    fn every_search_entry_opens_a_tab_of_its_page() {
        for e in entries() {
            let Some(p) = SettingsPage::parse(&e.page) else { continue };
            let id = tab_of(p, &e.id);
            assert!(p.tabs().is_empty() && id.is_empty() || p.tabs().iter().any(|t| t.id == id), "{} {}", e.page, e.id);
        }
        assert_eq!(tab_of(SettingsPage::Remote, "remoteLog"), "security");
        assert_eq!(tab_of(SettingsPage::Telegram, "tgBrief"), "times");
        assert_eq!(tab_of(SettingsPage::General, "language"), "");
    }
}

#[cfg(test)]
#[path = "page_tabs_flows.rs"]
mod flows;
