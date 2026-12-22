mod types;

use crate::error::{ErrorCode, UiError};
use crate::git::fwd::NoArgs;
use crate::hostcall::call;
use crate::obj_req;
use crate::pos_req;
use host_core::ipc::CallerPage;
use host_core::HostCore;
use serde_json::Value;

pub use types::*;

pub const CHANNELS: &[&str] = &[
    "ccm:remote-status",
    "ccm:remote-enable",
    "ccm:remote-pair-start",
    "ccm:remote-pair-cancel",
    "ccm:remote-revoke",
    "ccm:remote-revoke-undo",
    "ccm:remote-revoke-all",
    "ccm:remote-check",
    "ccm:remote-device-rename",
    "ccm:remote-device-role",
    "ccm:remote-publish",
    "ccm:remote-keep-awake",
    "ccm:remote-relay-status",
    "ccm:remote-relay-token",
    "ccm:remote-relay-deploy",
    "ccm:remote-relay-remove",
    "ccm:remote-relay-quick",
    "ccm:remote-relay-cancel",
    "ccm:remote-relay-clipboard",
    "ccm:remote-push-status",
    "ccm:remote-push-setup",
    "ccm:remote-push-test",
    "ccm:remote-push-remove",
    "ccm:remote-push-device",
    "ccm:remote-push-clash",
    "ccm:remote-guard",
    "ccm:remote-guest",
    "ccm:remote-install",
    "ccm:remote-send-pane",
    "ccm:remote-offer-apk",
    "ccm:remote-clip-send",
];

pub fn channels() -> Vec<&'static str> {
    CHANNELS.to_vec()
}

pos_req!(RemoteEnableReq { 0 on: b });
pos_req!(RemoteTargetReq { 0 target: v });
pos_req!(RemoteSummaryReq { 0 summary: v });
pos_req!(RemoteKeepAwakeReq { 0 on: b });
pos_req!(RemoteAccountReq { 0 account: s });
pos_req!(RemoteTokenReq { 0 token: v });
obj_req!(RemotePairReq { via => "via": s, adb_serial_hash => "adbSerialHash": s, extra_lan => "extraLan": v });
obj_req!(RemoteRenameReq { device_id => "deviceId": s, name => "name": s });
obj_req!(RemoteRoleReq { device_id => "deviceId": s, role => "role": s });
obj_req!(RemoteRelayRemoveReq { delete_worker => "deleteWorker": v });
obj_req!(RemotePushSetupReq { google_services => "googleServices": s, service_account => "serviceAccount": s });
obj_req!(RemotePushTestReq { device_id => "deviceId": s });
obj_req!(RemotePushDeviceReq { device_id => "deviceId": s, on => "on": v, content => "content": v });
obj_req!(RemotePushClashReq { file => "file": v, projects => "projects": v, terminal_id => "terminalId": s });
obj_req!(RemoteGuardReq { op => "op": s, key => "key": s, cidr => "cidr": s, ttl => "ttl": v, list => "list": v, device => "device": s, ip => "ip": s });
obj_req!(RemoteGuestReq { op => "op": s, id => "id": s, panes => "panes": v, ttl => "ttl": v });
obj_req!(RemoteInstallReq { op => "op": s, url => "url": s });

pub fn dispatch(core: &HostCore, page: CallerPage<'_>, channel: &str, args: &[Value]) -> Result<Value, UiError> {
    match channel {
        "ccm:remote-status" => call::<NoArgs, RemoteStatus>(core, page, channel, args),
        "ccm:remote-enable" => call::<RemoteEnableReq, RemoteStatus>(core, page, channel, args),
        "ccm:remote-pair-start" => call::<RemotePairReq, Option<RemotePairStart>>(core, page, channel, args),
        "ccm:remote-pair-cancel" => call::<NoArgs, bool>(core, page, channel, args),
        "ccm:remote-revoke" | "ccm:remote-revoke-undo" => call::<RemoteTargetReq, bool>(core, page, channel, args),
        "ccm:remote-revoke-all" => call::<NoArgs, bool>(core, page, channel, args),
        "ccm:remote-check" => call::<RemoteTargetReq, Option<RemoteCheck>>(core, page, channel, args),
        "ccm:remote-device-rename" => call::<RemoteRenameReq, bool>(core, page, channel, args),
        "ccm:remote-device-role" => call::<RemoteRoleReq, bool>(core, page, channel, args),
        "ccm:remote-publish" => call::<RemoteSummaryReq, bool>(core, page, channel, args),
        "ccm:remote-keep-awake" => call::<RemoteKeepAwakeReq, RemoteStatus>(core, page, channel, args),
        "ccm:remote-relay-status" => call::<NoArgs, RemoteRelayStatus>(core, page, channel, args),
        "ccm:remote-relay-token" => call::<RemoteTokenReq, RemoteRelayOutcome>(core, page, channel, args),
        "ccm:remote-relay-deploy" | "ccm:remote-relay-quick" => call::<RemoteAccountReq, RemoteRelayOutcome>(core, page, channel, args),
        "ccm:remote-relay-remove" => call::<RemoteRelayRemoveReq, RemoteRelayOutcome>(core, page, channel, args),
        "ccm:remote-relay-cancel" => call::<NoArgs, RemoteOutcome>(core, page, channel, args),
        "ccm:remote-relay-clipboard" => call::<NoArgs, RemoteRelayOutcome>(core, page, channel, args),
        "ccm:remote-push-status" => call::<NoArgs, RemotePushStatus>(core, page, channel, args),
        "ccm:remote-push-setup" => call::<RemotePushSetupReq, RemoteOutcome>(core, page, channel, args),
        "ccm:remote-push-test" => call::<RemotePushTestReq, RemoteOutcome>(core, page, channel, args),
        "ccm:remote-push-remove" => call::<NoArgs, RemoteOutcome>(core, page, channel, args),
        "ccm:remote-push-device" => call::<RemotePushDeviceReq, RemoteOutcome>(core, page, channel, args),
        "ccm:remote-push-clash" => call::<RemotePushClashReq, RemoteOutcome>(core, page, channel, args),
        "ccm:remote-guard" => call::<RemoteGuardReq, RemoteGuardOutcome>(core, page, channel, args),
        "ccm:remote-guest" => call::<RemoteGuestReq, RemoteGuestOutcome>(core, page, channel, args),
        "ccm:remote-install" => call::<RemoteInstallReq, RemoteInstall>(core, page, channel, args),
        "ccm:remote-send-pane" | "ccm:remote-offer-apk" => call::<RemoteTargetReq, RemoteOutcome>(core, page, channel, args),
        "ccm:remote-clip-send" => call::<NoArgs, RemoteOutcome>(core, page, channel, args),
        other => Err(UiError::with_detail(ErrorCode::NotFound, other)),
    }
}
