mod actions;
mod comments;
pub mod model;
mod render;
mod render_diff;
mod secret;
mod view;

pub use view::{ChangesDeps, ChangesView, CommitStaged, Menu, ToggleChangesSide, ToggleChangesWrap};
