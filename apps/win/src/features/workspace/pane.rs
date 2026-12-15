use super::layout::{Tab, TabKind, ViewMode};
use crate::ui::i18n::{os_name, t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Tone};
use crate::ui::tokens::Space;
use crate::vm::state::MonitorState;
use crate::vm::status::Status;
use crate::vm::tree::{project_name, session_status, session_title};
use gpui::{App, Div, FontWeight, SharedString, div, prelude::*};

pub struct TabInfo {
    pub label: SharedString,
    pub status: Option<Status>,
    pub project: Option<String>,
    pub branch: Option<String>,
}

pub fn shell_name() -> String {
    std::env::var("SHELL")
        .ok()
        .and_then(|s| s.rsplit('/').next().map(str::to_owned))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| if cfg!(windows) { "pwsh".into() } else { "sh".into() })
}

pub fn tab_info(tab: &Tab, state: &MonitorState, cx: &App) -> TabInfo {
    match &tab.kind {
        TabKind::Shell => TabInfo { label: shell_name().into(), status: None, project: dirs::home_dir().map(|h| project_name(&h.to_string_lossy())), branch: None },
        TabKind::Session(id) => match state.terminal(id) {
            Some(term) => {
                TabInfo { label: session_title(term).into(), status: Some(session_status(term)), project: term.cwd.as_deref().map(project_name), branch: term.git_branch.clone() }
            }
            None => TabInfo { label: t(cx, "ws.sessionGone"), status: Some(Status::Stale), project: None, branch: None },
        },
    }
}

pub fn tab_lead(info: &TabInfo, cx: &App) -> gpui::Svg {
    match info.status {
        Some(s) => kit::status_icon(s, cx),
        None => kit::icon(Icon::Terminal, Tone::Tertiary, cx),
    }
}

pub fn header_left(info: &TabInfo, cx: &App) -> Div {
    let mut crumb = div().flex().items_center().gap(Space::XS).min_w_0().overflow_hidden().whitespace_nowrap().child(t_args(cx, "pane.local", &[("os", os_name().into())]));
    if let Some(p) = &info.project {
        crumb = crumb.child(kit::crumb_sep(cx)).child(kit::text(SharedString::from(p.clone()), crate::ui::tokens::Type::SM, Tone::Primary, cx).font_weight(FontWeight::MEDIUM));
    }
    if let Some(b) = &info.branch {
        crumb = crumb.child(kit::crumb_sep(cx)).child(kit::icon(Icon::Branch, Tone::Tertiary, cx)).child(kit::truncate(SharedString::from(b.clone())));
    }
    crumb
}

pub fn mode_label(mode: ViewMode, cx: &App) -> (SharedString, SharedString, bool) {
    (t(cx, "pane.terminal"), t(cx, "pane.chat"), mode == ViewMode::Chat)
}
