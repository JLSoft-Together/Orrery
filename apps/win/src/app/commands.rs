use crate::features::palette::{PaletteItem, Section};
use crate::ui::i18n::{os_name, t, t_args};
use crate::ui::icons::Icon;
use crate::ui::theme::ThemeId;
use crate::vm::tree::{MachineNode, RailTree};
use gpui::{App, SharedString};
use ui_base::i18n::Locale;

#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    NewSession,
    NewShell,
    SplitRight,
    ToggleView,
    CloseTab,
    Inbox,
    Jump,
    Find,
    Theme(ThemeId),
    Locale(Locale),
    OpenSession(String),
    Changes,
    Files,
    Settings,
    CycleTheme,
    Orbit,
    Usage,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaletteKind {
    Commands,
    Jump,
}

fn machine_label(m: &MachineNode, cx: &App) -> String {
    if m.info.is_local() { t_args(cx, "pane.local", &[("os", os_name().into())]).to_string() } else { m.info.name.clone() }
}

fn item(label: SharedString, icon: Icon, hint: Option<&str>, section: Section) -> PaletteItem {
    PaletteItem { label, icon, hint: hint.map(SharedString::new), section }
}

pub fn commands(cx: &App) -> Vec<(Command, PaletteItem)> {
    let cmd = |c: Command, key: &str, icon: Icon, hint: &str| (c, item(t(cx, key), icon, Some(hint), Section::Commands));
    let mut v = vec![
        cmd(Command::NewSession, "cmd.newSession", Icon::Plus, "Ctrl+Shift+N"),
        cmd(Command::NewShell, "cmd.newShell", Icon::Terminal, "Ctrl+Shift+T"),
        cmd(Command::Inbox, "cmd.inbox", Icon::Inbox, "Ctrl+Shift+I"),
        cmd(Command::Orbit, "cmd.orbit", Icon::Orbit, "Ctrl+Shift+O"),
        cmd(Command::Usage, "cmd.usage", Icon::Chart, "Ctrl+Shift+U"),
        cmd(Command::Jump, "cmd.jump", Icon::Jump, "Ctrl+J"),
        cmd(Command::Find, "cmd.find", Icon::Search, "Ctrl+Shift+F"),
        cmd(Command::SplitRight, "cmd.splitRight", Icon::Split, "Ctrl+Shift+D"),
        cmd(Command::ToggleView, "cmd.toggleView", Icon::Chat, "Ctrl+."),
        cmd(Command::CloseTab, "cmd.closeTab", Icon::Close, "Ctrl+Shift+W"),
        cmd(Command::Changes, "cmd.changes", Icon::Diff, "Ctrl+Shift+G"),
        cmd(Command::Files, "cmd.files", Icon::File, "Ctrl+Shift+E"),
        cmd(Command::Settings, "cmd.settings", Icon::Gear, "Ctrl+,"),
    ];
    for id in ThemeId::ALL {
        let name = t(cx, &format!("theme.{}", id.as_str()));
        v.push((Command::Theme(id), item(t_args(cx, "cmd.theme", &[("name", name.to_string())]), Icon::Theme, None, Section::Commands)));
    }
    for (loc, key) in [(Locale::En, "locale.en"), (Locale::Vi, "locale.vi")] {
        v.push((Command::Locale(loc), item(t_args(cx, "cmd.locale", &[("name", t(cx, key).to_string())]), Icon::Globe, None, Section::Commands)));
    }
    v
}

pub fn sessions(tree: &RailTree, cx: &App) -> Vec<(Command, PaletteItem)> {
    tree.sessions()
        .map(|(m, p, _, s)| {
            let label = SharedString::from(format!("{} / {} / {}", machine_label(m, cx), p.name, s.title));
            (Command::OpenSession(s.id.clone()), PaletteItem { label, icon: s.status.icon(), hint: s.age.clone().map(SharedString::from), section: Section::Sessions })
        })
        .collect()
}

pub fn worktrees(tree: &RailTree, cx: &App) -> Vec<(Command, PaletteItem)> {
    let mut v = Vec::new();
    for m in &tree.machines {
        for p in &m.projects {
            for w in &p.worktrees {
                let Some(first) = w.sessions.first() else { continue };
                let branch = w.branch.clone().unwrap_or_else(|| t(cx, "rail.noBranch").to_string());
                let label = SharedString::from(format!("{} / {} / {branch}", machine_label(m, cx), p.name));
                v.push((Command::OpenSession(first.id.clone()), item(label, Icon::Branch, None, Section::Projects)));
            }
        }
    }
    v
}

pub fn catalog(kind: PaletteKind, tree: &RailTree, cx: &App) -> Vec<(Command, PaletteItem)> {
    match kind {
        PaletteKind::Commands => commands(cx).into_iter().chain(sessions(tree, cx)).collect(),
        PaletteKind::Jump => sessions(tree, cx).into_iter().chain(worktrees(tree, cx)).collect(),
    }
}
