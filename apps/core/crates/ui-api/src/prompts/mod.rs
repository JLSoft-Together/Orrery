mod types;

use crate::git::fwd::{bind, NoArgs};
use crate::lenient_req;
use crate::pos_req;
use core_desk::{Desk, DeskEnv};

pub use types::*;

pub const MODULE: &str = "prompts";
pub const CHANNELS: &[&str] = &["ccm:prompts-get", "ccm:prompts-set", "ccm:prompts-export", "ccm:prompts-import"];

lenient_req!(PromptsSetReq(PromptsOp));
pos_req!(PromptsExportReq { 0 text: s });

pub fn channels() -> Vec<&'static str> {
    CHANNELS.to_vec()
}

pub fn register(desk: &mut Desk, _env: &DeskEnv) {
    bind::<NoArgs, PromptsReply>(desk, MODULE, "ccm:prompts-get");
    bind::<PromptsSetReq, PromptsReply>(desk, MODULE, "ccm:prompts-set");
    bind::<PromptsExportReq, PromptsExportReply>(desk, MODULE, "ccm:prompts-export");
    bind::<NoArgs, PromptsImportReply>(desk, MODULE, "ccm:prompts-import");
}
