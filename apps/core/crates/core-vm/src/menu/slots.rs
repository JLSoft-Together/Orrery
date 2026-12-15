#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MenuId {
    App,
    File,
    Edit,
    View,
    Go,
    Tools,
}

impl MenuId {
    pub const ALL: [MenuId; 6] = [MenuId::App, MenuId::File, MenuId::Edit, MenuId::View, MenuId::Go, MenuId::Tools];

    pub fn id(self) -> &'static str {
        match self {
            MenuId::App => "app",
            MenuId::File => "file",
            MenuId::Edit => "edit",
            MenuId::View => "view",
            MenuId::Go => "go",
            MenuId::Tools => "tools",
        }
    }

    pub fn title_key(self) -> &'static str {
        match self {
            MenuId::App => "menu.app",
            MenuId::File => "menu.file",
            MenuId::Edit => "menu.edit",
            MenuId::View => "menu.view",
            MenuId::Go => "menu.go",
            MenuId::Tools => "menu.tools",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MenuSlot {
    pub command_id: &'static str,
    pub menu: MenuId,
    pub separator_before: bool,
}

const fn slot(command_id: &'static str, menu: MenuId, separator_before: bool) -> MenuSlot {
    MenuSlot { command_id, menu, separator_before }
}

pub const SLOTS: &[MenuSlot] = &[
    slot("settings", MenuId::App, false),
    slot("wsNew", MenuId::File, false),
    slot("wsSplit", MenuId::File, false),
    slot("wsSplitRight", MenuId::File, false),
    slot("wsSplitDown", MenuId::File, false),
    slot("wsClose", MenuId::File, true),
    slot("wsReopen", MenuId::File, false),
    slot("wsFind", MenuId::Edit, false),
    slot("wsTermSearch", MenuId::Edit, false),
    slot("wsSearch", MenuId::Edit, false),
    slot("wsZoom", MenuId::View, false),
    slot("wsFocusMode", MenuId::View, false),
    slot("wsExplorer", MenuId::View, false),
    slot("wsAttention", MenuId::View, true),
    slot("wsShareMode", MenuId::View, false),
    slot("palette", MenuId::Go, false),
    slot("paletteTerm", MenuId::Go, false),
    slot("wsQuickOpen", MenuId::Go, true),
    slot("wsRecent", MenuId::Go, false),
    slot("wsProjects", MenuId::Go, false),
    slot("wsOutline", MenuId::Go, false),
    slot("wsUsages", MenuId::Go, false),
    slot("wsBookmark", MenuId::Go, false),
    slot("wsNavBack", MenuId::Go, true),
    slot("wsNavForward", MenuId::Go, false),
    slot("wsJumpSource", MenuId::Go, false),
    slot("wsShowDiff", MenuId::Go, false),
    slot("wsMru", MenuId::Go, true),
    slot("wsAsked", MenuId::Go, false),
    slot("wsOldestWait", MenuId::Go, false),
    slot("wsPrompts", MenuId::Tools, false),
    slot("wsNotes", MenuId::Tools, false),
    slot("wsGroupAdd", MenuId::Tools, true),
    slot("wsAccountNext", MenuId::Tools, false),
    slot("wsDropTerm", MenuId::Tools, false),
];

pub const DISPLAY_ONLY: &[&str] = &["wsCycle", "wsMoveTab", "wsTab", "wsFocus", "wsSwap", "wsGroupFocus", "wsGroupMove", "wsNextChange", "wsDiffFile"];

pub fn slot_of(command_id: &str) -> Option<&'static MenuSlot> {
    SLOTS.iter().find(|s| s.command_id == command_id)
}

pub fn title_key(command_id: &str) -> String {
    format!("menu.cmd.{command_id}")
}
