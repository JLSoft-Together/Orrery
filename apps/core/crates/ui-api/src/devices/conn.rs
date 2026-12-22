use super::types::*;
use crate::git::fwd::{bind, NoArgs};
use crate::pos_req;
use crate::wire::StrArg;
use core_desk::Desk;

pub const MODULE: &str = "devices";
pub const CHANNELS: &[&str] = &[
    "ccm:dev-snapshot",
    "ccm:dev-hold",
    "ccm:dev-connect",
    "ccm:dev-pair",
    "ccm:dev-disconnect",
    "ccm:dev-connect-many",
    "ccm:dev-to-wifi",
    "ccm:dev-remove",
    "ccm:dev-alias",
    "ccm:dev-auto-connect",
    "ccm:dev-discover",
    "ccm:dev-qr-start",
    "ccm:dev-qr-cancel",
    "ccm:dev-screencap",
    "ccm:dev-uidump",
    "ccm:dev-ui-read",
    "ccm:dev-ui-set",
    "ccm:dev-ui-restore",
    "ccm:dev-manifest",
    "ccm:dev-launch",
    "ccm:avd-list",
    "ccm:avd-start",
    "ccm:avd-stop",
    "ccm:dev-agent-input",
    "ccm:dev-input",
    "ccm:dev-tap-node",
    "ccm:dev-screen",
    "ccm:dev-clipboard-get",
    "ccm:dev-clipboard-set",
];

pos_req!(DevHoldReq { 0 on: b });
pos_req!(DevPairReq { 0 address: s, 1 code: s });
pos_req!(DevIdsReq { 0 ids: v });
pos_req!(DevAliasReq { 0 id: s, 1 alias: s });
pos_req!(DevAutoConnectReq { 0 on: b });
pos_req!(DevUiReadReq { 0 id: s, 1 pkg: s });
pos_req!(DevUiSetReq { 0 id: s, 1 change: v, 2 pkg: s });
pos_req!(DevShotReq { 0 id: s, 1 limit_ms: u });
pos_req!(DevLaunchReq { 0 id: s, 1 target: v });
pos_req!(AvdStartReq { 0 name: s, 1 mode: s });
pos_req!(DevAgentInputReq { 0 on: b });
pos_req!(DevInputReq { 0 id: s, 1 action: v });
pos_req!(DevTapNodeReq { 0 id: s, 1 node: v, 2 long: b });
pos_req!(DevScreenReq { 0 id: s, 1 on: b });
pos_req!(DevClipSetReq { 0 id: s, 1 text: s, 2 paste: b });

pub fn register(desk: &mut Desk) {
    bind::<NoArgs, DevSnapshot>(desk, MODULE, "ccm:dev-snapshot");
    bind::<DevHoldReq, bool>(desk, MODULE, "ccm:dev-hold");
    bind::<StrArg, DevResult>(desk, MODULE, "ccm:dev-connect");
    bind::<DevPairReq, DevResult>(desk, MODULE, "ccm:dev-pair");
    bind::<DevIdsReq, Vec<DevBatch>>(desk, MODULE, "ccm:dev-disconnect");
    bind::<DevIdsReq, Vec<DevBatch>>(desk, MODULE, "ccm:dev-connect-many");
    bind::<StrArg, DevResult>(desk, MODULE, "ccm:dev-to-wifi");
    bind::<DevIdsReq, DevResult>(desk, MODULE, "ccm:dev-remove");
    bind::<DevAliasReq, DevResult>(desk, MODULE, "ccm:dev-alias");
    bind::<DevAutoConnectReq, DevResult>(desk, MODULE, "ccm:dev-auto-connect");
    bind::<NoArgs, DevBatchResult>(desk, MODULE, "ccm:dev-discover");
    bind::<NoArgs, QrStartResult>(desk, MODULE, "ccm:dev-qr-start");
    bind::<StrArg, DevResult>(desk, MODULE, "ccm:dev-qr-cancel");
    bind::<DevShotReq, DevCapture>(desk, MODULE, "ccm:dev-screencap");
    bind::<StrArg, DevUiDump>(desk, MODULE, "ccm:dev-uidump");
    bind::<DevUiReadReq, DevUiResult>(desk, MODULE, "ccm:dev-ui-read");
    bind::<DevUiSetReq, DevUiResult>(desk, MODULE, "ccm:dev-ui-set");
    bind::<DevUiReadReq, DevUiResult>(desk, MODULE, "ccm:dev-ui-restore");
    bind::<StrArg, DevManifest>(desk, MODULE, "ccm:dev-manifest");
    bind::<DevLaunchReq, DevResult>(desk, MODULE, "ccm:dev-launch");
    bind::<NoArgs, AvdList>(desk, MODULE, "ccm:avd-list");
    bind::<AvdStartReq, DevResult>(desk, MODULE, "ccm:avd-start");
    bind::<StrArg, DevResult>(desk, MODULE, "ccm:avd-stop");
    bind::<DevAgentInputReq, DevResult>(desk, MODULE, "ccm:dev-agent-input");
    bind::<DevInputReq, DevInputResult>(desk, MODULE, "ccm:dev-input");
    bind::<DevTapNodeReq, DevInputResult>(desk, MODULE, "ccm:dev-tap-node");
    bind::<DevScreenReq, DevInputResult>(desk, MODULE, "ccm:dev-screen");
    bind::<StrArg, DevClipResult>(desk, MODULE, "ccm:dev-clipboard-get");
    bind::<DevClipSetReq, DevInputResult>(desk, MODULE, "ccm:dev-clipboard-set");
}
