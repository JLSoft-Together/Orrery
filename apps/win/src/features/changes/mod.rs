mod actions;
mod comments;
pub mod model;
mod model_inline;
mod render;
mod render_diff;
mod render_inline;
mod secret;
mod view;

pub use view::{ChangesDeps, ChangesView, CommitStaged, Menu, ToggleChangesSide, ToggleChangesWrap};
