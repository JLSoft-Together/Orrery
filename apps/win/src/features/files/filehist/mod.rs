mod blame;
pub mod blame_model;
mod history;
pub mod history_model;
mod history_render;
pub(crate) use history_render::tone_of;
mod host;
mod version_diff;

use std::time::Duration;

pub use blame::BlameColumn;
pub use history::{DiffPane, HistoryEvent, HistoryView};
pub use version_diff::VersionDiff;
pub use host::{Hooks, NoticeFn, OpenCommitFn};

pub const DEADLINE: Duration = Duration::from_secs(10);
pub const BLAME_DEADLINE: Duration = Duration::from_secs(35);
