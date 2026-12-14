use super::changes::MODULE;
use super::fwd::{bind, dto, json_req, text_req};
use super::reply::{reply, GitFail, GitOk, SecretBlock};
use core_desk::Desk;

pub const CHANNELS: &[&str] = &[
    "ccm:git-stage",
    "ccm:git-unstage",
    "ccm:git-can-amend",
    "ccm:git-commit",
    "ccm:git-commit-cancel",
    "ccm:git-stash",
    "ccm:git-undo-commit",
    "ccm:git-merge-state",
    "ccm:git-merge-abort",
];

text_req!(CanAmendReq(root), CommitCancelReq(root), MergeStateReq(root), MergeAbortReq(root));

dto! {
    #[serde(untagged)]
    pub enum PathsArg {
        One(String),
        Many(Vec<String>),
    }
}

impl Default for PathsArg {
    fn default() -> Self {
        PathsArg::Many(Vec::new())
    }
}

dto! {
    #[derive(Default)]
    #[cfg_attr(test, ts(optional_fields))]
    pub struct StageReq {
        pub root: String,
        pub paths: PathsArg,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub hunk: Option<String>,
    }
}

dto! {
    #[derive(Default)]
    pub struct UnstageReq {
        pub root: String,
        pub paths: PathsArg,
    }
}

dto! {
    #[derive(Default)]
    pub struct CommitReq {
        pub root: String,
        pub message: String,
        pub amend: bool,
        pub scan: bool,
    }
}

dto! {
    #[derive(Default)]
    #[cfg_attr(test, ts(optional_fields))]
    pub struct StashReq {
        pub root: String,
        pub op: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub name: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub untracked: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub hash: Option<String>,
    }
}

dto! {
    #[derive(Default)]
    pub struct UndoCommitReq {
        pub root: String,
        pub hash: String,
    }
}

json_req!(StageReq, UnstageReq, CommitReq, StashReq, UndoCommitReq);

dto! {
    pub struct CommitDone {
        pub ok: bool,
        pub hash: String,
        pub subject: String,
    }
}

dto! {
    #[serde(untagged)]
    pub enum CommitResp {
        Blocked(SecretBlock),
        Failed(GitFail),
        Done(CommitDone),
    }
}

dto! {
    pub struct StashEntry {
        pub hash: String,
        #[cfg_attr(test, ts(type = "number"))]
        pub index: i64,
        #[cfg_attr(test, ts(type = "number"))]
        pub time: i64,
        pub untracked: bool,
        pub branch: String,
        pub message: String,
    }
}

dto! {
    #[serde(deny_unknown_fields)]
    pub struct StashList {
        pub ok: bool,
        pub stashes: Vec<StashEntry>,
    }
}

dto! {
    #[serde(deny_unknown_fields)]
    #[cfg_attr(test, ts(optional_fields))]
    pub struct StashDone {
        pub ok: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub hash: Option<String>,
    }
}

dto! {
    #[serde(untagged)]
    pub enum StashResp {
        Failed(GitFail),
        List(StashList),
        Done(StashDone),
    }
}

dto! {
    pub struct UndoCommitDone {
        pub ok: bool,
        pub hash: String,
        pub message: String,
        pub subject: String,
    }
}

dto! {
    pub struct MergeState {
        pub ok: bool,
        pub kind: Option<String>,
    }
}

reply!(StageResp(GitOk), UnstageResp(GitOk), UndoCommitResp(UndoCommitDone), MergeStateResp(MergeState), MergeAbortResp(GitOk));

pub fn register(desk: &mut Desk) {
    bind::<StageReq, StageResp>(desk, MODULE, "ccm:git-stage");
    bind::<UnstageReq, UnstageResp>(desk, MODULE, "ccm:git-unstage");
    bind::<CanAmendReq, bool>(desk, MODULE, "ccm:git-can-amend");
    bind::<CommitReq, CommitResp>(desk, MODULE, "ccm:git-commit");
    bind::<CommitCancelReq, bool>(desk, MODULE, "ccm:git-commit-cancel");
    bind::<StashReq, StashResp>(desk, MODULE, "ccm:git-stash");
    bind::<UndoCommitReq, UndoCommitResp>(desk, MODULE, "ccm:git-undo-commit");
    bind::<MergeStateReq, MergeStateResp>(desk, MODULE, "ccm:git-merge-state");
    bind::<MergeAbortReq, MergeAbortResp>(desk, MODULE, "ccm:git-merge-abort");
}
