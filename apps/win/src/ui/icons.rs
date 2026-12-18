use gpui::{AssetSource, Hsla, Pixels, Result, SharedString, Styled, Svg, px, svg};
use std::borrow::Cow;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Icon {
    Search,
    Inbox,
    Tasks,
    Folder,
    Branch,
    Working,
    Waiting,
    Done,
    Error,
    Idle,
    Unknown,
    Stale,
    Claude,
    Codex,
    Terminal,
    Chat,
    Close,
    Plus,
    Gear,
    Help,
    Read,
    Edit,
    Send,
    At,
    Slash,
    Mem,
    ChevronDown,
    ChevronRight,
    Agent,
    Split,
    Theme,
    Globe,
    Shield,
    Desktop,
    Clock,
    Pin,
    Link,
    File,
    ChevronUp,
    Jump,
    Copy,
    Bell,
    Diff,
    Minus,
    Sidebar,
    SidebarRight,
    Wrap,
    Comment,
    Commit,
    Undo,
    Check,
    Keyboard,
    Info,
    Refresh,
    Account,
    Orbit,
    Chart,
    More,
    Filter,
    Trash,
    Snooze,
    Board,
    Grid,
    Layout,
    Focus,
    Expand,
    List,
    Play,
    Stop,
    Device,
    Disk,
    History,
    Tool,
    Phone,
    Key,
    Plug,
    Queue,
    Prompt,
    Telegram,
    Upload,
    Download,
    Checklist,
    Question,
    ArrowLeft,
    FileCode,
    FileText,
    FileImage,
    FileData,
    FolderOpen,
}

macro_rules! icon_table {
    ($($v:ident => $name:literal),* $(,)?) => {
        impl Icon {
            pub fn name(self) -> &'static str {
                match self { $(Icon::$v => $name,)* }
            }
        }
        const FILES: &[(&str, &[u8])] = &[
            $((concat!("icons/", $name, ".svg"), include_bytes!(concat!("../../assets/icons/", $name, ".svg"))),)*
        ];
    };
}

icon_table! {
    Search => "search", Inbox => "inbox", Tasks => "tasks", Folder => "folder", Branch => "branch",
    Working => "working", Waiting => "waiting", Done => "done", Error => "error", Idle => "idle",
    Unknown => "unknown", Stale => "stale", Claude => "claude", Codex => "codex", Terminal => "terminal",
    Chat => "chat", Close => "close", Plus => "plus", Gear => "gear", Help => "help", Read => "read",
    Edit => "edit", Send => "send", At => "at", Slash => "slash", Mem => "mem",
    ChevronDown => "chevron-down", ChevronRight => "chevron-right", Agent => "agent", Split => "split",
    Theme => "theme", Globe => "globe", Shield => "shield", Desktop => "desktop", Clock => "clock",
    Pin => "pin", Link => "link", File => "file", ChevronUp => "chevron-up", Jump => "jump",
    Copy => "copy", Bell => "bell", Diff => "diff", Minus => "minus", Sidebar => "sidebar", SidebarRight => "sidebar-right", Wrap => "wrap",
    Comment => "comment", Commit => "commit", Undo => "undo", Check => "check", Keyboard => "keyboard", Info => "info", Refresh => "refresh",
    Account => "account", Orbit => "orbit", Chart => "chart", More => "more", Filter => "filter", Trash => "trash",
    Snooze => "snooze", Board => "board", Grid => "grid", Layout => "layout", Focus => "focus", Expand => "expand", List => "list",
    Play => "play", Stop => "stop", Device => "device", Disk => "disk", History => "history", Tool => "tool", Phone => "phone", Key => "key",
    Plug => "plug", Queue => "queue", Prompt => "prompt", Telegram => "telegram", Upload => "upload", Download => "download", Checklist => "checklist", Question => "question",
    ArrowLeft => "arrow-left",
    FileCode => "file-code", FileText => "file-text", FileImage => "file-image", FileData => "file-data", FolderOpen => "folder-open",
}

impl Icon {
    pub fn path(self) -> SharedString {
        SharedString::from(format!("icons/{}.svg", self.name()))
    }
}

pub fn icon(i: Icon, color: Hsla) -> Svg {
    sized(i, color, px(14.0))
}

pub fn sized(i: Icon, color: Hsla, size: Pixels) -> Svg {
    svg().path(i.path()).size(size).flex_none().text_color(color)
}

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if let Some((_, bytes)) = FILES.iter().find(|(p, _)| *p == path) {
            return Ok(Some(Cow::Borrowed(*bytes)));
        }
        gpui_kit::assets::Assets.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut out: Vec<SharedString> = FILES.iter().filter(|(p, _)| p.starts_with(path)).map(|(p, _)| SharedString::from(*p)).collect();
        out.extend(gpui_kit::assets::Assets.list(path)?);
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_is_bundled() {
        for (p, bytes) in FILES {
            assert!(Assets.load(p).ok().flatten().is_some(), "{p}");
            assert!(std::str::from_utf8(bytes).is_ok_and(|s| s.starts_with("<svg")));
        }
        assert!(Assets.load(&Icon::Waiting.path()).ok().flatten().is_some());
    }
}
