mod types;

use crate::git::fwd::{bind, NoArgs};
use crate::pos_req;
use crate::wire::StrArg;
use core_desk::{Desk, DeskEnv};

pub use types::*;

pub const MODULE: &str = "accounts";
pub const CHANNELS: &[&str] = &[
    "ccm:accounts-list",
    "ccm:accounts-add",
    "ccm:accounts-relogin",
    "ccm:accounts-cancel",
    "ccm:accounts-pick",
    "ccm:accounts-remove",
];

pos_req!(AccountsRefReq { 0 provider: s, 1 id: s });
pos_req!(AccountsPickReq { 0 provider: s, 1 pick: s });
pos_req!(AccountsRemoveReq { 0 provider: s, 1 id: s, 2 in_use: v });

pub fn channels() -> Vec<&'static str> {
    CHANNELS.to_vec()
}

pub fn register(desk: &mut Desk, _env: &DeskEnv) {
    bind::<NoArgs, CliAccounts>(desk, MODULE, "ccm:accounts-list");
    bind::<StrArg, Option<CliAccountAdded>>(desk, MODULE, "ccm:accounts-add");
    bind::<AccountsRefReq, CliAccountResult>(desk, MODULE, "ccm:accounts-relogin");
    bind::<AccountsRefReq, CliAccountResult>(desk, MODULE, "ccm:accounts-cancel");
    bind::<AccountsPickReq, CliAccountResult>(desk, MODULE, "ccm:accounts-pick");
    bind::<AccountsRemoveReq, CliAccountResult>(desk, MODULE, "ccm:accounts-remove");
}
