pub mod cache;
pub mod cmd_gate;
mod clip;
pub mod drop_paths;
pub mod element;
mod find;
pub mod font;
#[cfg(feature = "host")]
pub mod hub;
mod ime;
mod input;
mod keys;
pub mod marks;
mod marks_strip;
mod mouse;
pub mod paint;
pub mod problem_cursor;
pub mod problem_scan;
pub mod pane_input;
pub mod remote;
pub mod rows;
mod select;
pub mod session;
mod view;

pub use cmd_gate::{Block, Facts, PromptScan};
pub use find::{FindHit, FindState};
pub use remote::{LocalFallback, PaneHost, PaneHosts, PaneOpen, pane_host};
pub use session::{RemotePty, TermError, TermFeed, TermSession};
pub use session::LocalPty;
pub use view::{Copy, Find, LinkKind, Paste, TermEvent, TerminalView};

pub fn surface(cx: &gpui::App) -> gpui::Hsla {
    crate::ui::theme::hsla(crate::ui::theme::theme(cx).term.bg.opaque())
}
