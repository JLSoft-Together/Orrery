pub mod history;
pub mod layouts;
pub mod link;
pub mod restore;

pub use layouts::SaveOutcome;
pub use link::WorkspaceLink;

pub const CHANNELS: &[&str] = &[
    "ccm:layouts-list",
    "ccm:layouts-save",
    "ccm:layouts-delete",
    "ccm:layouts-start",
    "ccm:run-state",
    "ccm:dirs-exist",
    "ccm:cmdhist-list",
    "ccm:cmdhist-add",
    "ccm:cmdhist-remove",
];
