use crate::features::palette::{PaletteItem, Section};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::theme::ThemeId;
use crate::vm::tree::RailTree;
use gpui::{App, SharedString};
use ui_base::i18n::Locale;

#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    NewShell,
    SplitRight,
    ToggleView,
    CloseTab,
    Theme(ThemeId),
    Locale(Locale),
    OpenSession(String),
}

pub fn catalog(tree: &RailTree, cx: &App) -> Vec<(Command, PaletteItem)> {
    let cmd = |c: Command, label: SharedString, icon: Icon, hint: Option<&str>| (c, PaletteItem { label, icon, hint: hint.map(SharedString::new), section: Section::Commands });
    let mut v = vec![
        cmd(Command::NewShell, t(cx, "cmd.newShell"), Icon::Terminal, Some("Ctrl+Shift+T")),
        cmd(Command::SplitRight, t(cx, "cmd.splitRight"), Icon::Split, Some("Ctrl+Shift+D")),
        cmd(Command::ToggleView, t(cx, "cmd.toggleView"), Icon::Chat, Some("Ctrl+.")),
        cmd(Command::CloseTab, t(cx, "cmd.closeTab"), Icon::Close, Some("Ctrl+Shift+W")),
    ];
    for id in ThemeId::ALL {
        let name = t(cx, &format!("theme.{}", id.as_str()));
        v.push(cmd(Command::Theme(id), t_args(cx, "cmd.theme", &[("name", name.to_string())]), Icon::Theme, None));
    }
    for (loc, key) in [(Locale::En, "locale.en"), (Locale::Vi, "locale.vi")] {
        v.push(cmd(Command::Locale(loc), t_args(cx, "cmd.locale", &[("name", t(cx, key).to_string())]), Icon::Globe, None));
    }
    for p in &tree.projects {
        for w in &p.worktrees {
            for s in &w.sessions {
                let label = SharedString::from(format!("{} / {}", p.name, s.title));
                v.push((Command::OpenSession(s.id.clone()), PaletteItem { label, icon: s.status.icon(), hint: None, section: Section::Sessions }));
            }
        }
    }
    v
}
