use crate::features::palette::{PaletteItem, Section};
use crate::ui::i18n::{os_name, t, t_args};
use crate::ui::icons::Icon;
use crate::ui::theme::ThemeId;
use crate::vm::prefs_store;
use crate::vm::tree::{MachineNode, RailTree};
use gpui::{App, SharedString};
use ui_base::i18n::Locale;

#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    NewSession,
    NewShell,
    SplitRight,
    SplitDown,
    ToggleView,
    CloseTab,
    Inbox,
    NextAsked,
    Jump,
    Find,
    Theme(ThemeId),
    Locale(Locale),
    OpenSession(String),
    Changes,
    Files,
    GitLog,
    Settings,
    CycleTheme,
    Orbit,
    Usage,
    ReopenClosed,
    Overview,
    FocusMode,
    Projects,
    Layouts,
    Compact,
    RailMode,
    SideRight,
    SaveLayout,
    OpenLayout(String),
    DeleteLayout(String),
    StartLayout(String),
    OpenProject { machine: String, path: String },
    ShareMode,
    Tool(ToolCmd),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolCmd {
    Run,
    Devices,
    Disk,
    History,
    DevTools,
    Resources,
    PlanBoard,
    Prompts,
    Queue,
    Release,
    PairPhone,
    DiskClean,
    DiskDupes,
    DiskApps,
    DiskMove,
    DiskSnap,
    Processes,
    CompareText,
    CompareTrees,
}

impl ToolCmd {
    pub const ALL: [ToolCmd; 19] = [
        ToolCmd::Run,
        ToolCmd::Devices,
        ToolCmd::Disk,
        ToolCmd::History,
        ToolCmd::DevTools,
        ToolCmd::Resources,
        ToolCmd::PlanBoard,
        ToolCmd::Prompts,
        ToolCmd::Queue,
        ToolCmd::Release,
        ToolCmd::PairPhone,
        ToolCmd::DiskClean,
        ToolCmd::DiskDupes,
        ToolCmd::DiskApps,
        ToolCmd::DiskMove,
        ToolCmd::DiskSnap,
        ToolCmd::Processes,
        ToolCmd::CompareText,
        ToolCmd::CompareTrees,
    ];

    pub fn parse(s: &str) -> Option<ToolCmd> {
        ToolCmd::ALL.into_iter().find(|t| t.id() == s)
    }

    pub fn id(self) -> &'static str {
        match self {
            ToolCmd::Run => "run",
            ToolCmd::Devices => "devices",
            ToolCmd::Disk => "disk",
            ToolCmd::History => "history",
            ToolCmd::DevTools => "devtools",
            ToolCmd::Resources => "resources",
            ToolCmd::PlanBoard => "plan",
            ToolCmd::Prompts => "prompts",
            ToolCmd::Queue => "queue",
            ToolCmd::Release => "release",
            ToolCmd::PairPhone => "pair-phone",
            ToolCmd::DiskClean => "disk-clean",
            ToolCmd::DiskDupes => "disk-dupes",
            ToolCmd::DiskApps => "disk-apps",
            ToolCmd::DiskMove => "disk-move",
            ToolCmd::DiskSnap => "disk-snap",
            ToolCmd::Processes => "processes",
            ToolCmd::CompareText => "compare-text",
            ToolCmd::CompareTrees => "compare-trees",
        }
    }

    fn key(self) -> &'static str {
        match self {
            ToolCmd::Run => "cmd.tool.run",
            ToolCmd::Devices => "cmd.tool.devices",
            ToolCmd::Disk => "cmd.tool.disk",
            ToolCmd::History => "cmd.tool.history",
            ToolCmd::DevTools => "cmd.tool.devtools",
            ToolCmd::Resources => "cmd.tool.resources",
            ToolCmd::PlanBoard => "cmd.tool.plan",
            ToolCmd::Prompts => "cmd.tool.prompts",
            ToolCmd::Queue => "cmd.tool.queue",
            ToolCmd::Release => "cmd.tool.release",
            ToolCmd::PairPhone => "cmd.tool.pairPhone",
            ToolCmd::DiskClean => "cmd.tool.diskClean",
            ToolCmd::DiskDupes => "cmd.tool.diskDupes",
            ToolCmd::DiskApps => "cmd.tool.diskApps",
            ToolCmd::DiskMove => "cmd.tool.diskMove",
            ToolCmd::DiskSnap => "cmd.tool.diskSnap",
            ToolCmd::Processes => "cmd.tool.processes",
            ToolCmd::CompareText => "cmd.tool.compareText",
            ToolCmd::CompareTrees => "cmd.tool.compareTrees",
        }
    }

    fn icon(self) -> Icon {
        match self {
            ToolCmd::Run => Icon::Play,
            ToolCmd::Devices => Icon::Device,
            ToolCmd::Disk => Icon::Disk,
            ToolCmd::History => Icon::History,
            ToolCmd::DevTools => Icon::Tool,
            ToolCmd::Resources => Icon::Mem,
            ToolCmd::PlanBoard => Icon::Checklist,
            ToolCmd::Prompts => Icon::Prompt,
            ToolCmd::Queue => Icon::Queue,
            ToolCmd::Release => Icon::Download,
            ToolCmd::PairPhone => Icon::Phone,
            ToolCmd::DiskClean => Icon::Trash,
            ToolCmd::DiskDupes => Icon::Copy,
            ToolCmd::DiskApps => Icon::Grid,
            ToolCmd::DiskMove => Icon::Disk,
            ToolCmd::DiskSnap => Icon::History,
            ToolCmd::Processes => Icon::Mem,
            ToolCmd::CompareText => Icon::Diff,
            ToolCmd::CompareTrees => Icon::Branch,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaletteKind {
    Commands,
    Jump,
    Projects,
}

fn machine_label(m: &MachineNode, cx: &App) -> String {
    if m.info.is_local() { t_args(cx, "pane.local", &[("os", os_name().into())]).to_string() } else { m.info.name.clone() }
}

fn item(label: SharedString, icon: Icon, hint: Option<&str>, section: Section) -> PaletteItem {
    PaletteItem { label, icon, hint: hint.map(SharedString::new), section, rank: 0 }
}

pub fn commands(cx: &App) -> Vec<(Command, PaletteItem)> {
    let cmd = |c: Command, key: &str, icon: Icon, hint: &str| (c, item(t(cx, key), icon, Some(hint), Section::Commands));
    let mut v = vec![
        cmd(Command::NewSession, "cmd.newSession", Icon::Plus, "Ctrl+Shift+N"),
        cmd(Command::NewShell, "cmd.newShell", Icon::Terminal, "Ctrl+Shift+T"),
        cmd(Command::ReopenClosed, "cmd.reopen", Icon::Undo, "Ctrl+Shift+Z"),
        cmd(Command::Overview, "cmd.overview", Icon::Grid, "Ctrl+Tab"),
        cmd(Command::FocusMode, "cmd.focusMode", Icon::Focus, "Ctrl+Shift+Enter"),
        cmd(Command::Projects, "cmd.projects", Icon::Folder, "Ctrl+Alt+P"),
        cmd(Command::Compact, "cmd.compact", Icon::Board, "Ctrl+Shift+M"),
        cmd(Command::RailMode, "cmd.railMode", Icon::Sidebar, "Ctrl+Shift+B"),
        cmd(Command::SideRight, "cmd.sideRight", Icon::SidebarRight, "Ctrl+Alt+B"),
        cmd(Command::SaveLayout, "cmd.saveLayout", Icon::Layout, ""),
        cmd(Command::Layouts, "cmd.layouts", Icon::Layout, ""),
        cmd(Command::Inbox, "cmd.inbox", Icon::Inbox, "Ctrl+Shift+I"),
        cmd(Command::Orbit, "cmd.orbit", Icon::Orbit, "Ctrl+Shift+O"),
        cmd(Command::Usage, "cmd.usage", Icon::Chart, "Ctrl+Shift+U"),
        cmd(Command::Jump, "cmd.jump", Icon::Jump, "Ctrl+J"),
        cmd(Command::Find, "cmd.find", Icon::Search, "Ctrl+Shift+F"),
        cmd(Command::SplitRight, "cmd.splitRight", Icon::Split, "Ctrl+Shift+D"),
        cmd(Command::SplitDown, "cmd.splitDown", Icon::Split, "Alt+Shift+-"),
        cmd(Command::ToggleView, "cmd.toggleView", Icon::Chat, "Ctrl+Alt+V"),
        cmd(Command::CloseTab, "cmd.closeTab", Icon::Close, "Ctrl+Shift+W"),
        cmd(Command::Changes, "cmd.changes", Icon::Diff, "Ctrl+Shift+G"),
        cmd(Command::Files, "cmd.files", Icon::File, "Ctrl+Shift+E"),
        cmd(Command::GitLog, "cmd.log", Icon::Commit, ""),
        cmd(Command::Settings, "cmd.settings", Icon::Gear, "Ctrl+,"),
        cmd(Command::ShareMode, "cmd.shareMode", Icon::Shield, "Ctrl+Alt+H"),
    ];
    for tc in ToolCmd::ALL {
        v.push((Command::Tool(tc), item(t(cx, tc.key()), tc.icon(), None, Section::Commands)));
    }
    let start = prefs_store::try_get(cx).and_then(|p| p.start_layout.clone());
    for l in prefs_store::try_get(cx).map(|p| p.layouts.clone()).unwrap_or_default() {
        let name = l.name.clone();
        let label = t_args(cx, "cmd.openLayout", &[("name", name.clone())]);
        v.push((Command::OpenLayout(name.clone()), item(label, Icon::Layout, None, Section::Commands)));
        let key = if start.as_deref() == Some(name.as_str()) { "cmd.noStartLayout" } else { "cmd.startLayout" };
        v.push((Command::StartLayout(name.clone()), item(t_args(cx, key, &[("name", name.clone())]), Icon::Layout, None, Section::Commands)));
        v.push((Command::DeleteLayout(name.clone()), item(t_args(cx, "cmd.deleteLayout", &[("name", name)]), Icon::Trash, None, Section::Commands)));
    }
    for id in ThemeId::ALL {
        let name = crate::ui::theme::theme_label(id, cx);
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
            (
                Command::OpenSession(s.id.clone()),
                PaletteItem {
                    label,
                    icon: s.status.icon(),
                    hint: s.age.clone().map(SharedString::from),
                    section: Section::Sessions,
                    rank: crate::vm::palette_rank::session_bucket(s.status),
                },
            )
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

pub fn projects(tree: &RailTree, cx: &App) -> Vec<(Command, PaletteItem)> {
    let mut v = Vec::new();
    for m in &tree.machines {
        for p in &m.projects {
            let sessions: Vec<_> = p.worktrees.iter().flat_map(|w| &w.sessions).collect();
            let needs = sessions.iter().filter(|s| s.status.needs_owner() && !s.snoozed).count();
            let branch = p.worktrees.first().and_then(|w| w.branch.clone());
            let mut label = format!("{} / {}", p.name, machine_label(m, cx));
            if let Some(b) = branch {
                label.push_str(&format!(" / {b}"));
            }
            let hint = if needs > 0 {
                t_args(cx, "palette.projectNeeds", &[("count", needs.to_string()), ("total", sessions.len().to_string())])
            } else {
                t_args(cx, "palette.projectCount", &[("count", sessions.len().to_string())])
            };
            let icon = if needs > 0 { Icon::Waiting } else { Icon::Folder };
            let cmd = Command::OpenProject { machine: m.info.id.clone(), path: p.path.clone() };
            v.push((cmd, PaletteItem { label: SharedString::from(label), icon, hint: Some(hint), section: Section::Projects, rank: 0 }));
        }
    }
    v
}

pub fn catalog(kind: PaletteKind, tree: &RailTree, cx: &App) -> Vec<(Command, PaletteItem)> {
    match kind {
        PaletteKind::Commands => commands(cx).into_iter().chain(sessions(tree, cx)).collect(),
        PaletteKind::Jump => sessions(tree, cx).into_iter().chain(worktrees(tree, cx)).collect(),
        PaletteKind::Projects => projects(tree, cx),
    }
}
