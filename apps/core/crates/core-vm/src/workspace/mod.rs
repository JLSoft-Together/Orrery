pub mod clean;
pub mod closed;
pub mod layout;
pub mod model;
pub mod persist;
pub(crate) mod num;
pub mod presets;
pub mod snap;
pub mod stage;
pub mod store;
pub mod undo;

pub use model::{base_of, folder_name, primary_pane_key, project_of, tab_project, tab_title, Attention, Pane, PaneKind, PaneState, ShellLast, Tab};
pub use store::{WorkspaceModel, WsAction, WsChanges, WsEnv, WsOut, WsStorage};
