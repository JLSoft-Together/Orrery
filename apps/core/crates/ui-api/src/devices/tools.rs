use super::types::*;
use super::types_misc::*;
use crate::git::fwd::{bind, NoArgs};
use crate::obj_req;
use crate::pos_req;
use crate::wire::StrArg;
use core_desk::Desk;

pub const MODULE: &str = "devices";
pub const CHANNELS: &[&str] = &[
    "ccm:dev-install",
    "ccm:dev-bundle-info",
    "ccm:dev-open-pair",
    "ccm:dev-reverse",
    "ccm:dev-pkg-version",
    "ccm:dev-variant",
    "ccm:dev-built-apk",
    "ccm:apk-pick",
    "ccm:apk-analyze",
    "ccm:apk-compare",
    "ccm:capture-get",
    "ccm:capture-pick",
    "ccm:capture-set",
    "ccm:capture-shot",
    "ccm:capture-open",
    "ccm:phone-state",
    "ccm:phone-set",
    "ccm:phone-test",
];

pos_req!(DevInstallReq { 0 id: s, 1 apk: s });
pos_req!(DevOpenPairReq { 0 id: s, 1 qr: s });
pos_req!(DevReverseReq { 0 id: s, 1 port: u, 2 on: b });
pos_req!(DevPkgVersionReq { 0 id: s, 1 pkg: s });
pos_req!(DevBuiltApkReq { 0 cwd: s, 1 module: s, 2 variant: s });
pos_req!(CaptureSetReq { 0 patch: v });
pos_req!(PhoneSetReq { 0 patch: v });
obj_req!(DevVariantReq { op => "op": v, id => "id": v, night => "night": v, font_scale => "fontScale": v });
obj_req!(ApkAnalyzeReq { path => "path": v, root => "root": v });
obj_req!(ApkCompareReq { path => "path": v, other => "other": v });
obj_req!(CaptureShotReq { png => "png": v, device => "device": v, frame => "frame": v });

pub fn register(desk: &mut Desk) {
    bind::<DevInstallReq, DevResult>(desk, MODULE, "ccm:dev-install");
    bind::<StrArg, BundleInfo>(desk, MODULE, "ccm:dev-bundle-info");
    bind::<DevOpenPairReq, DevResult>(desk, MODULE, "ccm:dev-open-pair");
    bind::<DevReverseReq, DevResult>(desk, MODULE, "ccm:dev-reverse");
    bind::<DevPkgVersionReq, PkgVersion>(desk, MODULE, "ccm:dev-pkg-version");
    bind::<DevVariantReq, VariantResult>(desk, MODULE, "ccm:dev-variant");
    bind::<DevBuiltApkReq, BuiltApk>(desk, MODULE, "ccm:dev-built-apk");
    bind::<StrArg, Option<String>>(desk, MODULE, "ccm:apk-pick");
    bind::<ApkAnalyzeReq, ApkResult>(desk, MODULE, "ccm:apk-analyze");
    bind::<ApkCompareReq, ApkCompareResult>(desk, MODULE, "ccm:apk-compare");
    bind::<NoArgs, CaptureStatus>(desk, MODULE, "ccm:capture-get");
    bind::<NoArgs, CaptureStatus>(desk, MODULE, "ccm:capture-pick");
    bind::<CaptureSetReq, Option<CaptureStatus>>(desk, MODULE, "ccm:capture-set");
    bind::<CaptureShotReq, CaptureShot>(desk, MODULE, "ccm:capture-shot");
    bind::<NoArgs, bool>(desk, MODULE, "ccm:capture-open");
    bind::<NoArgs, PhoneState>(desk, MODULE, "ccm:phone-state");
    bind::<PhoneSetReq, PhoneSetResult>(desk, MODULE, "ccm:phone-set");
    bind::<NoArgs, PhoneTestResult>(desk, MODULE, "ccm:phone-test");
}
