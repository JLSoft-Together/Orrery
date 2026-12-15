pub mod bookmarks;
pub mod copy;
pub mod dump;
pub mod handler;
pub mod history;
pub mod line_counted;
pub mod links;
pub mod listener;
pub mod marks;
pub mod menu;
pub mod model;
pub mod prescan;
pub mod problems;
pub mod rows;
pub mod search;
pub mod slice;
pub mod snapshot;
pub mod utf8;

pub use line_counted::{LineCounted, SLACK_LINES};
pub use listener::{ModelEvent, Platform};
pub use model::{MarkAt, ModelConfig, TermModel, DEFAULT_SCROLLBACK};
pub use ui_base::term_palette as palette;
pub mod client;
pub mod flow;
pub mod reattach;
pub mod record;

pub use client::{AttachMode, ClientEvent, Endpoint, Launch, PtyClient, SpawnSpec, NATIVE_ORIGIN};
