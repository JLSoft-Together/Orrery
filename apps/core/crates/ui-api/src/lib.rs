pub mod agent_status;
pub mod args;
pub mod bridge;
pub mod claude_hooks;
pub mod cmdhist;
pub mod error;
pub mod git;
pub mod files;
pub mod hostmap;
pub mod legacy;
pub mod registry;
pub mod tools;
pub mod wire;
pub mod worktree;

pub use args::FromArgs;
pub use error::{ApiError, ErrorCode, UiError};
pub use legacy::{Legacy, LegacyShape};
pub use registry::{ChannelState, Registry};

pub const UI_API_VERSION: u32 = 1;
