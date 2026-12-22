use crate::git::changes::MODULE;
use crate::git::fwd::{bind, dto, json_req, text_req};
use crate::git::reply::{reply, GitOk};
use core_desk::Desk;

pub const CHANNELS: &[&str] = &[
    "ccm:checklist",
    "ccm:cp-state",
    "ccm:cp-set",
    "ccm:cp-take",
    "ccm:cp-diff",
    "ccm:cp-file-diff",
    "ccm:cp-revert-hunk",
    "ccm:cp-restore",
];

text_req!(CpStateReq(root));

dto! {
    #[derive(Default)]
    pub struct CpSetReq {
        pub root: String,
        pub on: bool,
    }
}

dto! {
    #[derive(Default)]
    pub struct CpTakeReq {
        pub root: String,
        pub label: String,
    }
}

dto! {
    #[derive(Default)]
    #[cfg_attr(test, ts(optional_fields))]
    pub struct CpDiffReq {
        pub root: String,
        pub id: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub to: Option<String>,
    }
}

dto! {
    #[derive(Default)]
    #[cfg_attr(test, ts(optional_fields))]
    pub struct CpFileDiffReq {
        pub root: String,
        pub from: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub to: Option<String>,
        pub path: String,
    }
}

dto! {
    #[derive(Default)]
    #[cfg_attr(test, ts(optional_fields))]
    pub struct CpRevertHunkReq {
        pub root: String,
        pub path: String,
        pub patch: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub from: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub seen: Option<String>,
    }
}

dto! {
    #[derive(Default)]
    pub struct CpRestoreReq {
        pub root: String,
        pub id: String,
        pub paths: Vec<String>,
    }
}

dto! {
    #[derive(Default)]
    #[cfg_attr(test, ts(optional_fields))]
    pub struct ChecklistReq {
        pub dir: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub wt: Option<String>,
        pub op: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub text: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub id: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub done: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub script: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub state: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub head: Option<String>,
    }
}

json_req!(CpSetReq, CpTakeReq, CpDiffReq, CpFileDiffReq, CpRevertHunkReq, CpRestoreReq, ChecklistReq);

dto! {
    pub struct Checkpoint {
        pub id: String,
        #[cfg_attr(test, ts(type = "number | null"))]
        pub at: Option<i64>,
        pub label: String,
    }
}

dto! {
    pub struct CpState {
        pub ok: bool,
        pub root: String,
        pub on: bool,
        pub list: Vec<Checkpoint>,
    }
}

dto! {
    pub struct CpTaken {
        pub ok: bool,
        pub id: Option<String>,
    }
}

dto! {
    #[cfg_attr(test, ts(optional_fields))]
    pub struct CheckpointFile {
        pub path: String,
        pub status: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(type = "number"))]
        pub added: Option<i64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(type = "number"))]
        pub removed: Option<i64>,
    }
}

dto! {
    #[serde(deny_unknown_fields)]
    pub struct CpDiffDone {
        pub ok: bool,
        pub files: Vec<CheckpointFile>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    #[cfg_attr(test, ts(optional_fields))]
    pub struct CpFileDiff {
        pub ok: bool,
        pub text: String,
        pub too_large: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pub seen: Option<String>,
    }
}

dto! {
    pub struct ChecklistItem {
        pub id: String,
        pub text: String,
        pub done: bool,
        pub by: String,
        pub at: f64,
    }
}

dto! {
    pub struct ChecklistCheck {
        pub script: String,
        pub state: String,
        pub at: f64,
        pub head: String,
    }
}

dto! {
    pub struct ChecklistDone {
        pub ok: bool,
        pub items: Vec<ChecklistItem>,
        pub check: ChecklistCheck,
        pub head: String,
    }
}

reply!(
    CpStateResp(CpState),
    CpTakeResp(CpTaken),
    CpDiffResp(CpDiffDone),
    CpFileDiffResp(CpFileDiff),
    CpOkResp(GitOk),
    ChecklistResp(ChecklistDone),
);

pub fn register(desk: &mut Desk) {
    bind::<ChecklistReq, ChecklistResp>(desk, MODULE, "ccm:checklist");
    bind::<CpStateReq, CpStateResp>(desk, MODULE, "ccm:cp-state");
    bind::<CpSetReq, bool>(desk, MODULE, "ccm:cp-set");
    bind::<CpTakeReq, CpTakeResp>(desk, MODULE, "ccm:cp-take");
    bind::<CpDiffReq, CpDiffResp>(desk, MODULE, "ccm:cp-diff");
    bind::<CpFileDiffReq, CpFileDiffResp>(desk, MODULE, "ccm:cp-file-diff");
    bind::<CpRevertHunkReq, CpOkResp>(desk, MODULE, "ccm:cp-revert-hunk");
    bind::<CpRestoreReq, CpOkResp>(desk, MODULE, "ccm:cp-restore");
}
