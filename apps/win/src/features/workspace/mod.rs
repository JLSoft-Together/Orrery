mod agent_bar;
pub mod chat;
mod clash;
mod head;
pub mod layout;
pub mod layout_ops;
mod look;
mod ops;
mod overview;
mod pane;
mod regroup;
mod render;
pub mod tools;
mod view;

pub use agent_bar::{AgentTool, reset_text};
pub use tools::ToolPanes;
pub use view::{DraggedTab, WorkspaceEvent, WorkspaceView, hub_agent};
