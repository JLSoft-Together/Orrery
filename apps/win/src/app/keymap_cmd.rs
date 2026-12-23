use super::commands::{Command, PaletteKind, ToolCmd};
use super::root::Root;
use crate::ui::keymap::{
    Palette, PaletteTerm, Settings, WsAccountNext, WsAsked, WsAttention, WsBookmark, WsClose, WsDropTerm, WsExplorer, WsFind, WsFocusMode, WsGroupAdd, WsJumpSource, WsMru, WsNavBack,
    WsNavForward, WsNew, WsNotes, WsOldestWait, WsOutline, WsProjects, WsPrompts, WsQuickOpen, WsRecent, WsReopen, WsSearch, WsShareMode, WsShowDiff, WsSplit, WsSplitDown,
    WsSplitRight, WsTermSearch, WsUsages, WsZoom,
};
use gpui::{Context, InteractiveElement, Window};

#[derive(Clone, Debug, PartialEq)]
pub enum Handler {
    Run(Command),
    Palette(PaletteKind),
    QuickOpen,
    Search,
    Notes,
    JumpSource,
    ShowDiff,
    GroupAdd,
    Nav(i32),
    Outline,
    Usages,
    Noop,
}

pub const NO_OP: &[&str] = &["wsBookmark", "wsAccountNext", "wsDropTerm"];

pub fn handler(id: &str) -> Handler {
    match id {
        "settings" => Handler::Run(Command::Settings),
        "wsNew" => Handler::Run(Command::NewShell),
        "wsSplit" | "wsSplitRight" => Handler::Run(Command::SplitRight),
        "wsSplitDown" => Handler::Run(Command::SplitDown),
        "wsClose" => Handler::Run(Command::CloseTab),
        "wsReopen" => Handler::Run(Command::ReopenClosed),
        "wsFind" | "wsTermSearch" => Handler::Run(Command::Find),
        "wsZoom" | "wsFocusMode" => Handler::Run(Command::FocusMode),
        "wsExplorer" => Handler::Run(Command::Files),
        "wsAttention" => Handler::Run(Command::Inbox),
        "wsAsked" => Handler::Run(Command::NextAsked),
        "wsProjects" => Handler::Run(Command::Projects),
        "wsMru" => Handler::Run(Command::Overview),
        "wsPrompts" => Handler::Run(Command::Tool(ToolCmd::Prompts)),
        "wsShareMode" => Handler::Run(Command::ShareMode),
        "palette" | "paletteTerm" => Handler::Palette(PaletteKind::Commands),
        "wsOldestWait" => Handler::Palette(PaletteKind::Jump),
        "wsQuickOpen" | "wsRecent" => Handler::QuickOpen,
        "wsSearch" => Handler::Search,
        "wsNotes" => Handler::Notes,
        "wsJumpSource" => Handler::JumpSource,
        "wsShowDiff" => Handler::ShowDiff,
        "wsGroupAdd" => Handler::GroupAdd,
        "wsNavBack" => Handler::Nav(-1),
        "wsNavForward" => Handler::Nav(1),
        "wsOutline" => Handler::Outline,
        "wsUsages" => Handler::Usages,
        _ => Handler::Noop,
    }
}

impl Root {
    pub fn run_cmd(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.tips_key(id, cx);
        match handler(id) {
            Handler::Run(c) => self.run(c, window, cx),
            Handler::Palette(k) => self.open_palette(k, window, cx),
            Handler::QuickOpen => self.open_quick_open(window, cx),
            Handler::Search => self.open_search_here(window, cx),
            Handler::Notes => self.notes_here(window, cx),
            Handler::JumpSource => self.jump_source(window, cx),
            Handler::ShowDiff => self.show_diff_here(window, cx),
            Handler::GroupAdd => self.group_add(window, cx),
            Handler::Nav(step) => self.nav_trail(step, window, cx),
            Handler::Outline => self.outline_here(cx),
            Handler::Usages => self.usages_here(cx),
            Handler::Noop => self.not_yet(id, cx),
        }
    }
}

macro_rules! cmd_table {
    ($($ty:ident => $id:literal),* $(,)?) => {
        pub const ATTACHED: &[&str] = &[$($id),*];

        pub fn attach<E: InteractiveElement>(mut el: E, cx: &mut Context<Root>) -> E {
            $(el = el.on_action(cx.listener(|this, _: &$ty, window, cx| this.run_cmd($id, window, cx)));)*
            el
        }
    };
}

cmd_table! {
    Settings => "settings",
    WsNew => "wsNew",
    WsSplit => "wsSplit",
    WsSplitRight => "wsSplitRight",
    WsSplitDown => "wsSplitDown",
    WsClose => "wsClose",
    WsReopen => "wsReopen",
    WsFind => "wsFind",
    WsTermSearch => "wsTermSearch",
    WsSearch => "wsSearch",
    WsZoom => "wsZoom",
    WsFocusMode => "wsFocusMode",
    WsExplorer => "wsExplorer",
    WsAttention => "wsAttention",
    WsShareMode => "wsShareMode",
    Palette => "palette",
    PaletteTerm => "paletteTerm",
    WsQuickOpen => "wsQuickOpen",
    WsRecent => "wsRecent",
    WsProjects => "wsProjects",
    WsOutline => "wsOutline",
    WsUsages => "wsUsages",
    WsBookmark => "wsBookmark",
    WsNavBack => "wsNavBack",
    WsNavForward => "wsNavForward",
    WsJumpSource => "wsJumpSource",
    WsShowDiff => "wsShowDiff",
    WsMru => "wsMru",
    WsAsked => "wsAsked",
    WsOldestWait => "wsOldestWait",
    WsPrompts => "wsPrompts",
    WsNotes => "wsNotes",
    WsGroupAdd => "wsGroupAdd",
    WsAccountNext => "wsAccountNext",
    WsDropTerm => "wsDropTerm",
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_vm::menu::SLOTS;

    #[test]
    fn every_registry_command_has_a_handler_or_is_listed_as_noop() {
        for s in SLOTS {
            let noop = handler(s.command_id) == Handler::Noop;
            assert_eq!(noop, NO_OP.contains(&s.command_id), "{}", s.command_id);
        }
        for id in NO_OP {
            assert!(SLOTS.iter().any(|s| s.command_id == *id), "{id} not in registry");
        }
    }

    #[test]
    fn every_registry_command_is_attached_to_root() {
        let mut attached: Vec<&str> = ATTACHED.to_vec();
        let mut slots: Vec<&str> = SLOTS.iter().map(|s| s.command_id).collect();
        attached.sort_unstable();
        slots.sort_unstable();
        assert_eq!(attached, slots);
    }
}
