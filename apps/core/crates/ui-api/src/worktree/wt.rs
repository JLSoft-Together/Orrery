use crate::git::changes::MODULE;
use crate::git::fwd::{bind, dto, json_req};
use crate::git::reply::{reply, GitOk};
use core_desk::Desk;

pub const CHANNELS: &[&str] = &[
    "ccm:wt-compare",
    "ccm:wt-diff",
    "ccm:wt-file-diff",
    "ccm:wt-take",
    "ccm:wt-take-undo",
    "ccm:wt-merge",
    "ccm:wt-config",
    "ccm:wt-approve",
    "ccm:wt-suggest",
    "ccm:wt-cleanup",
];

dto! {
    #[derive(Default)]
    pub struct WtCompareReq {
        pub dir: String,
        pub branch: String,
    }
}

dto! {
    #[derive(Default)]
    pub struct WtDiffReq {
        pub dir: String,
        pub a: String,
        pub b: String,
    }
}

dto! {
    #[derive(Default)]
    pub struct WtFileDiffReq {
        pub dir: String,
        pub a: String,
        pub b: String,
        pub path: String,
    }
}

pub const WT_TAKE_SKIP_WORKTREE: &str = "skip-worktree";
pub const WT_TAKE_ASSUME_UNCHANGED: &str = "assume-unchanged";
pub const WT_UNDO_CHANGED: &str = "changed";
pub const WT_UNDO_EXPIRED: &str = "expired";

dto! {
    #[derive(Default)]
    #[cfg_attr(test, ts(optional_fields))]
    pub struct WtTakeReq {
        pub dir: String,
        pub from: String,
        pub path: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub delete: Option<bool>,
    }
}

dto! {
    #[derive(Default)]
    pub struct WtTakeUndoReq {
        pub dir: String,
        pub token: String,
    }
}

dto! {
    #[derive(Default)]
    #[cfg_attr(test, ts(optional_fields))]
    pub struct WtMergeReq {
        pub dir: String,
        pub branch: String,
        pub mode: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub keep: Option<bool>,
    }
}

dto! {
    #[derive(Default)]
    pub struct WtDirReq {
        pub dir: String,
    }
}

dto! {
    #[derive(Default)]
    pub struct WtApproveReq {
        pub dir: String,
        pub kind: String,
    }
}

dto! {
    #[derive(Default)]
    pub struct WtCleanupReq {
        pub dir: String,
        pub branch: String,
        pub phase: String,
    }
}

json_req!(WtCompareReq, WtDiffReq, WtFileDiffReq, WtTakeReq, WtTakeUndoReq, WtMergeReq, WtDirReq, WtApproveReq, WtCleanupReq);

dto! {
    pub struct WtCompare {
        pub ok: bool,
        pub base: String,
        pub branch: String,
        #[cfg_attr(test, ts(type = "number | null"))]
        pub ahead: Option<i64>,
        #[cfg_attr(test, ts(type = "number | null"))]
        pub behind: Option<i64>,
        #[cfg_attr(test, ts(type = "number"))]
        pub files: i64,
        #[cfg_attr(test, ts(type = "number"))]
        pub added: i64,
        #[cfg_attr(test, ts(type = "number"))]
        pub removed: i64,
        pub merged: bool,
    }
}

dto! {
    pub struct WtBetweenFile {
        pub path: String,
        pub status: String,
        #[cfg_attr(test, ts(type = "number"))]
        pub added: i64,
        #[cfg_attr(test, ts(type = "number"))]
        pub removed: i64,
        pub binary: bool,
    }
}

dto! {
    pub struct WtBetween {
        pub ok: bool,
        pub a: String,
        pub b: String,
        pub files: Vec<WtBetweenFile>,
        pub truncated: bool,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct WtFileDiff {
        pub ok: bool,
        pub text: String,
        pub too_large: bool,
    }
}

dto! {
    #[cfg_attr(test, ts(optional_fields))]
    #[serde(rename_all = "camelCase")]
    pub struct WtTaken {
        pub ok: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub undo: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub undo_deletes: Option<bool>,
    }
}

dto! {
    pub struct WtMergeDone {
        pub ok: bool,
        pub mode: String,
        pub hash: String,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct WtConfig {
        pub ok: bool,
        pub exists: bool,
        pub path: String,
        pub copy: Option<Vec<String>>,
        pub setup: Vec<String>,
        pub cleanup: Vec<String>,
        pub errors: Vec<String>,
        pub setup_approved: bool,
        pub cleanup_approved: bool,
        pub suggest: Vec<String>,
    }
}

dto! {
    pub struct WtApproved {
        pub ok: bool,
        pub commands: Vec<String>,
    }
}

dto! {
    pub struct WtSuggested {
        pub ok: bool,
        pub path: String,
        pub existed: bool,
    }
}

dto! {
    #[cfg_attr(test, ts(optional_fields))]
    pub struct WtCleanupDone {
        pub ok: bool,
        pub path: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub cleanup: Option<Vec<String>>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(type = "number"))]
        pub ran: Option<u64>,
    }
}

reply!(
    WtCompareResp(WtCompare),
    WtDiffResp(WtBetween),
    WtFileDiffResp(WtFileDiff),
    WtTakeResp(WtTaken),
    WtTakeUndoResp(GitOk),
    WtMergeResp(WtMergeDone),
    WtConfigResp(WtConfig),
    WtApproveResp(WtApproved),
    WtSuggestResp(WtSuggested),
    WtCleanupResp(WtCleanupDone),
);

pub fn register(desk: &mut Desk) {
    bind::<WtCompareReq, WtCompareResp>(desk, MODULE, "ccm:wt-compare");
    bind::<WtDiffReq, WtDiffResp>(desk, MODULE, "ccm:wt-diff");
    bind::<WtFileDiffReq, WtFileDiffResp>(desk, MODULE, "ccm:wt-file-diff");
    bind::<WtTakeReq, WtTakeResp>(desk, MODULE, "ccm:wt-take");
    bind::<WtTakeUndoReq, WtTakeUndoResp>(desk, MODULE, "ccm:wt-take-undo");
    bind::<WtMergeReq, WtMergeResp>(desk, MODULE, "ccm:wt-merge");
    bind::<WtDirReq, WtConfigResp>(desk, MODULE, "ccm:wt-config");
    bind::<WtApproveReq, WtApproveResp>(desk, MODULE, "ccm:wt-approve");
    bind::<WtDirReq, WtSuggestResp>(desk, MODULE, "ccm:wt-suggest");
    bind::<WtCleanupReq, WtCleanupResp>(desk, MODULE, "ccm:wt-cleanup");
}
