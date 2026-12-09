mod types;

use crate::git::fwd::{bind, NoArgs};
use crate::obj_req;
use crate::pos::{read, write};
use crate::args::{self, FromArgs};
use crate::error::UiError;
use crate::pos_req;
use crate::wire::{StrArg, ToArgs};
use core_desk::{Desk, DeskEnv};
use serde_json::Value;

pub use types::*;

pub const MODULE: &str = "preview";
pub const CHANNELS: &[&str] = &[
    "ccm:layout-status",
    "ccm:layout-download",
    "ccm:layout-install-status",
    "ccm:layout-uninstall",
    "ccm:layout-render",
    "ccm:drawable-render",
    "ccm:layout-warmup",
    "ccm:layout-model-status",
    "ccm:layout-model-refresh",
    "ccm:layout-model-pick",
    "ccm:layouts-list",
    "ccm:layouts-save",
    "ccm:layouts-delete",
    "ccm:layouts-start",
    "ccm:fwp-scan",
    "ccm:fwp-start",
    "ccm:fwp-show",
    "ccm:fwp-stop",
    "ccm:fwp-get",
];

pub fn channels() -> Vec<&'static str> {
    CHANNELS.to_vec()
}

obj_req!(LayoutRenderReq { file => "file": v, text => "text": v, device => "device": v, slot => "slot": v, theme => "theme": v, locale => "locale": v, night => "night": v, scale => "scale": v });
obj_req!(DrawableRenderReq { file => "file": v, width => "width": v, height => "height": v, density => "density": v, text => "text": v, states => "states": v, night => "night": v });
obj_req!(LayoutFileReq { file => "file": v });
obj_req!(LayoutModelPickReq { file => "file": v, module => "module": v });
pos_req!(LayoutsDeleteReq { 0 project: s, 1 id: s });
pos_req!(LayoutsSaveReq { 0 layout: v });
pos_req!(FwpScanReq { 0 path: s, 1 with_entries: b });
pos_req!(FwpStartReq { 0 root: s, 1 device_id: s, 2 flavor: s });

#[derive(Debug, Clone, PartialEq, Default)]
pub struct LayoutsStartReq {
    pub project: Option<String>,
    pub id: Option<String>,
    pub argc: usize,
}

impl FromArgs for LayoutsStartReq {
    fn from_args(a: &[Value]) -> Result<Self, UiError> {
        Ok(LayoutsStartReq { project: read::s(args::nth(a, 0)), id: read::s(args::nth(a, 1)), argc: a.len() })
    }
}

impl ToArgs for LayoutsStartReq {
    fn to_args(&self) -> Vec<Value> {
        let mut out = vec![write::s(&self.project), write::s(&self.id)];
        out.truncate(self.argc.max(1));
        out
    }
}

pub fn register(desk: &mut Desk, _env: &DeskEnv) {
    bind::<NoArgs, LayoutStatus>(desk, MODULE, "ccm:layout-status");
    bind::<NoArgs, LayoutBundleStatus>(desk, MODULE, "ccm:layout-download");
    bind::<NoArgs, LayoutInstallStatus>(desk, MODULE, "ccm:layout-install-status");
    bind::<NoArgs, LayoutUninstall>(desk, MODULE, "ccm:layout-uninstall");
    bind::<LayoutRenderReq, LayoutOutcome<LayoutRenderOk>>(desk, MODULE, "ccm:layout-render");
    bind::<DrawableRenderReq, LayoutOutcome<DrawableRenderOk>>(desk, MODULE, "ccm:drawable-render");
    bind::<LayoutFileReq, LayoutOutcome<LayoutOk>>(desk, MODULE, "ccm:layout-warmup");
    bind::<LayoutFileReq, Option<LayoutModelInfo>>(desk, MODULE, "ccm:layout-model-status");
    bind::<LayoutFileReq, Option<LayoutModelInfo>>(desk, MODULE, "ccm:layout-model-refresh");
    bind::<LayoutModelPickReq, Option<LayoutModelInfo>>(desk, MODULE, "ccm:layout-model-pick");
    bind::<StrArg, Vec<Value>>(desk, MODULE, "ccm:layouts-list");
    bind::<LayoutsSaveReq, LayoutsSaveResult>(desk, MODULE, "ccm:layouts-save");
    bind::<LayoutsDeleteReq, bool>(desk, MODULE, "ccm:layouts-delete");
    bind::<LayoutsStartReq, bool>(desk, MODULE, "ccm:layouts-start");
    bind::<FwpScanReq, FwpScanResult>(desk, MODULE, "ccm:fwp-scan");
    bind::<FwpStartReq, FwpResult>(desk, MODULE, "ccm:fwp-start");
    bind::<StrArg, FwpResult>(desk, MODULE, "ccm:fwp-show");
    bind::<NoArgs, FwpResult>(desk, MODULE, "ccm:fwp-stop");
    bind::<NoArgs, FwpSnapshot>(desk, MODULE, "ccm:fwp-get");
}
