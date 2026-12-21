pub mod data;
mod render;
mod view;

pub use data::{Activity, Compare, MergeMode, Removal, WtRow};
pub use view::{ActivityFn, Busy, Note, WorktreeView, removal_note};
