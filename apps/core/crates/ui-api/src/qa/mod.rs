mod types;

use crate::git::fwd::{bind, NoArgs};
use crate::obj_req;
use core_desk::{Desk, DeskEnv};
use serde_json::Value;

pub use types::*;

pub const LAB_MODULE: &str = "qaLab";
pub const CHECKLIST_MODULE: &str = "qaChecklist";

pub const CHANNELS: &[&str] = &[
    "ccm:qa-case-cancel",
    "ccm:qa-case-list",
    "ccm:qa-case-mark",
    "ccm:qa-case-read",
    "ccm:qa-case-send",
    "ccm:qa-case-start",
    "ccm:qa-case-state",
    "ccm:qa-case-stop",
    "ccm:qa-checklist-create",
    "ccm:qa-checklist-load",
    "ccm:qa-export",
    "ccm:qa-fail",
    "ccm:qa-scn-export",
    "ccm:qa-scn-image",
    "ccm:qa-scn-list",
    "ccm:qa-scn-run",
    "ccm:qa-scn-stop",
    "ccm:qa-watch-clear",
    "ccm:qa-watch-set",
    "ccm:qa-watch-state",
];

obj_req!(QaRootReq { root => "root": s });
obj_req!(QaScnRunReq { root => "root": s, stamp => "stamp": s, device => "device": s, label => "label": s, flows => "flows": v, threshold => "threshold": f });
obj_req!(QaScnImageReq { root => "root": s, path => "path": s });
obj_req!(QaScnExportReq { root => "root": s, stamp => "stamp": s, day => "day": s });
obj_req!(QaCaseStartReq { root => "root": s, device => "device": s, package => "package": s, stamp => "stamp": s, label => "label": s });
obj_req!(QaCaseReadReq { root => "root": s, stamp => "stamp": s });
obj_req!(QaCaseSendReq { root => "root": s, stamp => "stamp": s, caption => "caption": s });
obj_req!(QaCaseNoteReq { device => "device": s, note => "note": s });
obj_req!(QaCaseDeviceReq { device => "device": s });
obj_req!(QaWatchSetReq { device => "device": s, on => "on": v, label => "label": s });
obj_req!(QaWatchClearReq { key => "key": s });
obj_req!(QaChecklistReq { root => "root": s, lang => "lang": s });
obj_req!(QaChecklistExportReq { root => "root": s, stamp => "stamp": s, lang => "lang": s, build => "build": s, when => "when": s, results => "results": v });
obj_req!(QaFailReq { root => "root": s, stamp => "stamp": s, item => "item": v, note => "note": s, device => "device": s });

pub fn channels() -> Vec<&'static str> {
    CHANNELS.to_vec()
}

pub fn register(desk: &mut Desk, _env: &DeskEnv) {
    bind::<QaRootReq, OpOutcome<QaScnList>>(desk, LAB_MODULE, "ccm:qa-scn-list");
    bind::<QaScnRunReq, OpOutcome<QaStamp>>(desk, LAB_MODULE, "ccm:qa-scn-run");
    bind::<QaRootReq, OpOutcome<QaOk>>(desk, LAB_MODULE, "ccm:qa-scn-stop");
    bind::<QaScnImageReq, OpOutcome<QaImage>>(desk, LAB_MODULE, "ccm:qa-scn-image");
    bind::<QaScnExportReq, OpOutcome<QaFile>>(desk, LAB_MODULE, "ccm:qa-scn-export");
    bind::<QaCaseStartReq, OpOutcome<QaCaseStarted>>(desk, LAB_MODULE, "ccm:qa-case-start");
    bind::<QaRootReq, OpOutcome<QaCaseList>>(desk, LAB_MODULE, "ccm:qa-case-list");
    bind::<QaCaseReadReq, OpOutcome<QaCaseDone>>(desk, LAB_MODULE, "ccm:qa-case-read");
    bind::<QaCaseSendReq, Value>(desk, LAB_MODULE, "ccm:qa-case-send");
    bind::<NoArgs, QaCaseState>(desk, LAB_MODULE, "ccm:qa-case-state");
    bind::<QaCaseNoteReq, OpOutcome<QaMarked>>(desk, LAB_MODULE, "ccm:qa-case-mark");
    bind::<QaCaseNoteReq, OpOutcome<QaCaseDone>>(desk, LAB_MODULE, "ccm:qa-case-stop");
    bind::<QaCaseDeviceReq, OpOutcome<QaOk>>(desk, LAB_MODULE, "ccm:qa-case-cancel");
    bind::<NoArgs, QaWatchState>(desk, LAB_MODULE, "ccm:qa-watch-state");
    bind::<QaWatchSetReq, OpOutcome<QaWatchState>>(desk, LAB_MODULE, "ccm:qa-watch-set");
    bind::<QaWatchClearReq, QaWatchState>(desk, LAB_MODULE, "ccm:qa-watch-clear");
    bind::<QaChecklistReq, OpOutcome<QaChecklist>>(desk, CHECKLIST_MODULE, "ccm:qa-checklist-load");
    bind::<QaChecklistReq, OpOutcome<QaChecklist>>(desk, CHECKLIST_MODULE, "ccm:qa-checklist-create");
    bind::<QaFailReq, OpOutcome<QaFailed>>(desk, CHECKLIST_MODULE, "ccm:qa-fail");
    bind::<QaChecklistExportReq, OpOutcome<QaChecklistExport>>(desk, CHECKLIST_MODULE, "ccm:qa-export");
}
