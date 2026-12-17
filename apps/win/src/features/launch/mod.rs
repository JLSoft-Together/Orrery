pub mod agent_choice;
pub mod extras;
pub mod layouts_dialog;
mod layouts_view;
pub mod model;
mod extras_parts;
mod parts;
pub mod restore_view;
pub mod switcher;
mod template_form;
mod switcher_view;
mod view;

pub use agent_choice::{AgentChoiceEvent, AgentChoiceView};
pub use layouts_view::{LayoutsDialogView, LayoutsEvent};
pub use parts::model_label;
pub use restore_view::{RestoreChoice, RestoreEvent, RestorePickerView};
pub use switcher_view::{ProjectSwitcherView, SwitcherEvent};
pub use view::{LaunchEvent, NewSessionView};
