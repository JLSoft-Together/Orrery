mod actions;
mod comments;
pub mod model;
mod render;
mod render_diff;
mod view;

pub use view::{ChangesDeps, ChangesView, CommitStaged, Menu, ToggleChangesSide, ToggleChangesWrap};
