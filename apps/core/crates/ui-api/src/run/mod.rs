mod types;

use crate::git::fwd::{bind, NoArgs};
use crate::pos_req;
use crate::wire::StrArg;
use crate::obj_req;
use core_desk::{Desk, DeskEnv};

pub use types::*;

pub const MODULE: &str = "run";
pub const CHANNELS: &[&str] = &[
    "ccm:run-hold",
    "ccm:run-config-auto-import",
    "ccm:run-templates",
    "ccm:run-templates-set",
    "ccm:run-project-sdk-set",
    "ccm:run-configs",
    "ccm:run-config-save",
    "ccm:run-config-delete",
    "ccm:run-config-import",
    "ccm:run-preview",
    "ccm:run-settings",
    "ccm:run-settings-set",
    "ccm:run-detect",
    "ccm:run-env",
    "ccm:run-toolchain",
    "ccm:run-devices",
    "ccm:run-emulators",
    "ccm:run-launch-emulator",
    "ccm:run-start",
    "ccm:run-stop",
    "ccm:run-reload",
    "ccm:run-pub-get",
    "ccm:run-sessions",
    "ccm:run-history-list",
    "ccm:run-history-read",
    "ccm:run-history-pin",
    "ccm:run-history-delete",
];

pos_req!(RunHoldReq { 0 root: s, 1 key: s, 2 on: b });
pos_req!(RunConfigSaveReq { 0 root: s, 1 config: v });
pos_req!(RunConfigDeleteReq { 0 root: s, 1 id: s });
pos_req!(RunPreviewReq { 0 root: s, 1 config: v, 2 device_id: s });
pos_req!(RunSdkSetReq { 0 dir: s, 1 sdk: s });
pos_req!(RunKindReq { 0 dir: s, 1 kind: s });
pos_req!(RunImportReq { 0 root: s, 1 pick: v });
pos_req!(RunLaunchEmulatorReq { 0 id: s, 1 source: s });
pos_req!(RunReloadReq { 0 session_id: s, 1 full: b });
pos_req!(RunHistoryReadReq { 0 root: s, 1 id: s, 2 offset: u, 3 limit: u });
pos_req!(RunHistoryPinReq { 0 root: s, 1 id: s, 2 pinned: b });
pos_req!(RunValueReq { 0 value: v });
obj_req!(RunStartReq { root => "root": s, config_id => "configId": v, device_id => "deviceId": v, build_only => "buildOnly": v });

pub fn channels() -> Vec<&'static str> {
    CHANNELS.to_vec()
}

pub fn register(desk: &mut Desk, _env: &DeskEnv) {
    bind::<RunHoldReq, bool>(desk, MODULE, "ccm:run-hold");
    bind::<StrArg, Vec<RunConfig>>(desk, MODULE, "ccm:run-config-auto-import");
    bind::<NoArgs, RunTemplates>(desk, MODULE, "ccm:run-templates");
    bind::<RunValueReq, Option<RunTemplates>>(desk, MODULE, "ccm:run-templates-set");
    bind::<RunSdkSetReq, Option<RunSettings>>(desk, MODULE, "ccm:run-project-sdk-set");
    bind::<StrArg, Vec<RunConfig>>(desk, MODULE, "ccm:run-configs");
    bind::<RunConfigSaveReq, Option<RunConfig>>(desk, MODULE, "ccm:run-config-save");
    bind::<RunConfigDeleteReq, bool>(desk, MODULE, "ccm:run-config-delete");
    bind::<RunImportReq, Vec<RunConfig>>(desk, MODULE, "ccm:run-config-import");
    bind::<RunPreviewReq, Option<RunCommandPreview>>(desk, MODULE, "ccm:run-preview");
    bind::<NoArgs, RunSettings>(desk, MODULE, "ccm:run-settings");
    bind::<RunValueReq, Option<RunSettings>>(desk, MODULE, "ccm:run-settings-set");
    bind::<StrArg, Option<RunDetectResult>>(desk, MODULE, "ccm:run-detect");
    bind::<RunKindReq, Option<RunEnv>>(desk, MODULE, "ccm:run-env");
    bind::<RunKindReq, Option<ToolchainReport>>(desk, MODULE, "ccm:run-toolchain");
    bind::<NoArgs, Vec<RunDevice>>(desk, MODULE, "ccm:run-devices");
    bind::<NoArgs, Vec<RunEmulator>>(desk, MODULE, "ccm:run-emulators");
    bind::<RunLaunchEmulatorReq, RunResult>(desk, MODULE, "ccm:run-launch-emulator");
    bind::<RunStartReq, RunResult>(desk, MODULE, "ccm:run-start");
    bind::<StrArg, RunResult>(desk, MODULE, "ccm:run-stop");
    bind::<RunReloadReq, RunResult>(desk, MODULE, "ccm:run-reload");
    bind::<StrArg, RunResult>(desk, MODULE, "ccm:run-pub-get");
    bind::<NoArgs, Vec<RunSession>>(desk, MODULE, "ccm:run-sessions");
    bind::<StrArg, Vec<RunHistoryEntry>>(desk, MODULE, "ccm:run-history-list");
    bind::<RunHistoryReadReq, Option<RunHistoryPage>>(desk, MODULE, "ccm:run-history-read");
    bind::<RunHistoryPinReq, bool>(desk, MODULE, "ccm:run-history-pin");
    bind::<RunConfigDeleteReq, bool>(desk, MODULE, "ccm:run-history-delete");
}
