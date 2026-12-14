use crate::git::changes::MODULE;
use crate::git::fwd::{bind, dto, json_req, text_req};
use crate::git::reply::{reply, GitFail};
use core_desk::Desk;

pub const CHANNELS: &[&str] = &["ccm:overlap-files", "ccm:overlap-dryrun", "ccm:wt-sweep"];

text_req!(OverlapFilesReq(dir));

dto! {
    #[derive(Default)]
    pub struct OverlapDryRunReq {
        pub dir: String,
        pub a: String,
        pub b: String,
    }
}

dto! {
    #[derive(Default)]
    pub struct SweepSession {
        pub cwd: String,
        pub at: f64,
    }
}

dto! {
    #[derive(Default)]
    #[cfg_attr(test, ts(optional_fields))]
    pub struct SweepReq {
        pub op: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub roots: Option<Vec<String>>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub paths: Option<Vec<String>>,
        pub sessions: Vec<SweepSession>,
        pub busy: Vec<String>,
    }
}

json_req!(OverlapDryRunReq, SweepReq);

dto! {
    pub struct OverlapFiles {
        pub ok: bool,
        pub root: String,
        pub common: Option<String>,
        pub branch: Option<String>,
        pub base: Option<String>,
        pub files: Vec<String>,
        pub truncated: bool,
    }
}

dto! {
    pub struct DryMerge {
        pub ok: bool,
        pub clean: bool,
        pub conflicts: Vec<String>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct SweepCommit {
        pub sha: String,
        pub at: f64,
        pub subject: String,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct SweepRow {
        pub root: String,
        pub path: String,
        pub branch: Option<String>,
        pub base: Option<String>,
        pub merged_into: Option<String>,
        pub clean: Option<bool>,
        pub last_commit: Option<SweepCommit>,
        pub last_session: Option<f64>,
        pub idle_days: Option<f64>,
        pub eligible: bool,
        pub reasons: Vec<String>,
    }
}

dto! {
    pub struct SweepRepo {
        pub root: String,
        pub base: Option<String>,
        pub worktrees: Vec<SweepRow>,
    }
}

dto! {
    #[serde(deny_unknown_fields, rename_all = "camelCase")]
    pub struct SweepScan {
        pub ok: bool,
        pub repos: Vec<SweepRepo>,
        pub idle_days: f64,
    }
}

dto! {
    pub struct SweepSkipped {
        pub path: String,
        pub reasons: Vec<String>,
    }
}

dto! {
    #[cfg_attr(test, ts(optional_fields))]
    pub struct SweepResultRow {
        pub path: String,
        pub removed: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub branch: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub error: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub detail: Option<String>,
    }
}

dto! {
    #[serde(deny_unknown_fields)]
    pub struct SweepRemoved {
        pub ok: bool,
        pub results: Vec<SweepResultRow>,
        pub skipped: Vec<SweepSkipped>,
    }
}

dto! {
    #[serde(deny_unknown_fields)]
    pub struct SweepNothing {
        pub ok: bool,
        pub error: String,
        pub skipped: Vec<SweepSkipped>,
    }
}

dto! {
    #[serde(untagged)]
    pub enum SweepResp {
        Nothing(SweepNothing),
        Failed(GitFail),
        Scan(SweepScan),
        Removed(SweepRemoved),
    }
}

reply!(OverlapFilesResp(OverlapFiles), DryMergeResp(DryMerge));

pub fn register(desk: &mut Desk) {
    bind::<OverlapFilesReq, OverlapFilesResp>(desk, MODULE, "ccm:overlap-files");
    bind::<OverlapDryRunReq, DryMergeResp>(desk, MODULE, "ccm:overlap-dryrun");
    bind::<SweepReq, SweepResp>(desk, MODULE, "ccm:wt-sweep");
}
