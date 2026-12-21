mod types;

use crate::git::fwd::{bind, NoArgs};
use crate::pos_req;
use core_desk::{Desk, DeskEnv};

pub use types::*;

pub const MODULE: &str = "backup";
pub const CHANNELS: &[&str] = &["ccm:backup-export", "ccm:backup-pick", "ccm:backup-apply", "ccm:backup-relaunch"];

pos_req!(BackupApplyReq { 0 token: v, 1 sections: v, 2 file: s });

pub fn channels() -> Vec<&'static str> {
    CHANNELS.to_vec()
}

pub fn register(desk: &mut Desk, _env: &DeskEnv) {
    bind::<NoArgs, BackupOutcome<BackupExported>>(desk, MODULE, "ccm:backup-export");
    bind::<NoArgs, BackupOutcome<BackupPreview>>(desk, MODULE, "ccm:backup-pick");
    bind::<BackupApplyReq, BackupOutcome<BackupApplied>>(desk, MODULE, "ccm:backup-apply");
    bind::<NoArgs, bool>(desk, MODULE, "ccm:backup-relaunch");
}
