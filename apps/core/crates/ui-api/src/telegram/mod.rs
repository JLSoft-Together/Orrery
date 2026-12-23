mod types;
mod types_io;

use crate::git::fwd::{bind, NoArgs};
use crate::wire::StrArg;
use crate::{lenient_req, pos_req};
use core_desk::{Desk, DeskEnv};

pub use types::*;
pub use types_io::*;

pub const MODULE: &str = "telegram";
pub const CHANNELS: &[&str] = &[
    "ccm:telegram-state",
    "ccm:telegram-set",
    "ccm:telegram-route-set",
    "ccm:telegram-route-remove",
    "ccm:telegram-test",
    "ccm:telegram-command",
    "ccm:telegram-discover",
    "ccm:telegram-user",
    "ccm:telegram-create-topic",
    "ccm:telegram-pair",
    "ccm:telegram-unpair",
    "ccm:telegram-receive-command",
    "ccm:telegram-session-route-set",
    "ccm:telegram-session-route-remove",
    "ccm:telegram-panes",
    "ccm:telegram-check-token",
];

lenient_req!(TelegramSetReq(TelegramPatch));
lenient_req!(TelegramRouteSetReq(TelegramRouteInput));
lenient_req!(TelegramSessionRouteSetReq(TelegramSessionRouteInput));
lenient_req!(TelegramPanesReq(Vec<TelegramPaneLink>));
lenient_req!(TelegramUserReq(TelegramUserInput));
lenient_req!(TelegramCreateTopicReq(TelegramCreateTopicInput));
pos_req!(TelegramTestReq { 0 project: s, 1 session: s });
pos_req!(TelegramDiscoverReq { 0 cached: b });
pos_req!(TelegramPairReq { 0 on: b });

pub fn channels() -> Vec<&'static str> {
    CHANNELS.to_vec()
}

pub fn register(desk: &mut Desk, _env: &DeskEnv) {
    bind::<NoArgs, TelegramState>(desk, MODULE, "ccm:telegram-state");
    bind::<TelegramSetReq, TelegramOutcome<TelegramStateOk>>(desk, MODULE, "ccm:telegram-set");
    bind::<TelegramRouteSetReq, TelegramOutcome<TelegramStateOk>>(desk, MODULE, "ccm:telegram-route-set");
    bind::<StrArg, TelegramOutcome<TelegramStateOk>>(desk, MODULE, "ccm:telegram-route-remove");
    bind::<TelegramTestReq, TelegramOutcome<TelegramTestOk>>(desk, MODULE, "ccm:telegram-test");
    bind::<NoArgs, TelegramOutcome<TelegramStateOk>>(desk, MODULE, "ccm:telegram-command");
    bind::<TelegramDiscoverReq, TelegramOutcome<TelegramChatsOk>>(desk, MODULE, "ccm:telegram-discover");
    bind::<TelegramUserReq, TelegramOutcome<TelegramUserOk>>(desk, MODULE, "ccm:telegram-user");
    bind::<TelegramCreateTopicReq, TelegramOutcome<TelegramTopicOk>>(desk, MODULE, "ccm:telegram-create-topic");
    bind::<TelegramPairReq, TelegramOutcome<TelegramStateOk>>(desk, MODULE, "ccm:telegram-pair");
    bind::<NoArgs, TelegramOutcome<TelegramStateOk>>(desk, MODULE, "ccm:telegram-unpair");
    bind::<NoArgs, TelegramOutcome<TelegramStateOk>>(desk, MODULE, "ccm:telegram-receive-command");
    bind::<TelegramSessionRouteSetReq, TelegramOutcome<TelegramStateOk>>(desk, MODULE, "ccm:telegram-session-route-set");
    bind::<StrArg, TelegramOutcome<TelegramStateOk>>(desk, MODULE, "ccm:telegram-session-route-remove");
    bind::<StrArg, TelegramOutcome<TelegramTestOk>>(desk, MODULE, "ccm:telegram-check-token");
    bind::<TelegramPanesReq, bool>(desk, MODULE, "ccm:telegram-panes");
}
