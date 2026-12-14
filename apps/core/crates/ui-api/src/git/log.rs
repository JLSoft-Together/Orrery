use super::changes::{ChangesDiff, DiffOpts, HeadImage, MODULE};
use super::fwd::{bind, dto, json_req, text_req};
use super::reply::reply;
use core_desk::Desk;
use std::collections::BTreeMap;

pub const CHANNELS: &[&str] = &[
    "ccm:log-refs",
    "ccm:log-page",
    "ccm:log-commit",
    "ccm:log-contains",
    "ccm:log-diff",
    "ccm:log-image",
    "ccm:git-blame",
];

text_req!(LogRefsReq(dir), BlameReq(file));

dto! {
    #[derive(Default)]
    #[serde(default, rename_all = "camelCase")]
    pub struct LogQuery {
        pub branch: Option<String>,
        pub not_ref: Option<String>,
        pub author: Option<String>,
        #[cfg_attr(test, ts(type = "number | null"))]
        pub since: Option<i64>,
        #[cfg_attr(test, ts(type = "number | null"))]
        pub until: Option<i64>,
        pub text: Option<String>,
        pub regex: bool,
        pub match_case: bool,
        pub paths: Vec<String>,
        #[cfg_attr(test, ts(type = "number"))]
        pub skip: u64,
    }
}

dto! {
    #[derive(Default)]
    pub struct LogPageReq {
        pub root: String,
        pub query: LogQuery,
    }
}

dto! {
    #[derive(Default)]
    pub struct LogCommitReq {
        pub root: String,
        pub hash: String,
    }
}

dto! {
    #[derive(Default)]
    #[serde(rename_all = "camelCase")]
    #[cfg_attr(test, ts(optional_fields))]
    pub struct LogDiffReq {
        pub root: String,
        pub hash: String,
        pub path: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub opts: Option<DiffOpts>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub orig_path: Option<String>,
    }
}

dto! {
    #[derive(Default)]
    #[serde(rename_all = "camelCase")]
    #[cfg_attr(test, ts(optional_fields))]
    pub struct LogImageReq {
        pub root: String,
        pub hash: String,
        pub path: String,
        pub side: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub orig_path: Option<String>,
    }
}

json_req!(LogPageReq, LogCommitReq, LogDiffReq, LogImageReq);

dto! {
    pub struct LogRef {
        #[serde(rename = "ref")]
        pub ref_name: String,
        pub name: String,
        pub hash: String,
    }
}

dto! {
    pub struct LocalRef {
        #[serde(rename = "ref")]
        pub ref_name: String,
        pub name: String,
        pub hash: String,
        pub upstream: Option<String>,
        #[cfg_attr(test, ts(type = "number"))]
        pub ahead: i64,
        #[cfg_attr(test, ts(type = "number"))]
        pub behind: i64,
        pub gone: bool,
    }
}

dto! {
    pub struct RemoteGroup {
        pub name: String,
        pub refs: Vec<LogRef>,
    }
}

dto! {
    pub struct LogHead {
        pub branch: Option<String>,
        pub hash: Option<String>,
    }
}

dto! {
    pub struct LogRefs {
        pub ok: bool,
        pub root: String,
        pub head: LogHead,
        pub local: Vec<LocalRef>,
        pub remotes: Vec<RemoteGroup>,
        pub tags: Vec<LogRef>,
        pub me: Option<String>,
    }
}

dto! {
    pub struct LogCommit {
        pub hash: String,
        pub parents: Vec<String>,
        pub author: String,
        pub email: String,
        #[cfg_attr(test, ts(type = "number"))]
        pub time: i64,
        pub refs: String,
        pub subject: String,
    }
}

dto! {
    #[cfg_attr(test, ts(optional_fields))]
    pub struct LogPage {
        pub ok: bool,
        pub commits: Vec<LogCommit>,
        pub more: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(type = "number"))]
        pub injected: Option<u64>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    #[cfg_attr(test, ts(optional_fields))]
    pub struct CommitFile {
        pub path: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub orig_path: Option<String>,
        pub kind: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(type = "number"))]
        pub added: Option<i64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(type = "number"))]
        pub removed: Option<i64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub binary: Option<bool>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct CommitDetail {
        pub ok: bool,
        pub hash: String,
        pub parents: Vec<String>,
        pub author: String,
        pub email: String,
        #[cfg_attr(test, ts(type = "number"))]
        pub author_time: i64,
        pub committer: String,
        pub committer_email: String,
        #[cfg_attr(test, ts(type = "number"))]
        pub commit_time: i64,
        pub message: String,
        pub files: Vec<CommitFile>,
        pub truncated: bool,
    }
}

dto! {
    pub struct LogContains {
        pub ok: bool,
        pub branches: Vec<String>,
    }
}

dto! {
    pub struct BlameCommit {
        pub author: String,
        #[cfg_attr(test, ts(type = "number"))]
        pub time: i64,
        pub summary: String,
    }
}

dto! {
    pub struct Blame {
        pub ok: bool,
        pub root: String,
        pub commits: BTreeMap<String, BlameCommit>,
        pub lines: Vec<String>,
    }
}

reply!(
    LogRefsResp(LogRefs),
    LogPageResp(LogPage),
    LogCommitResp(CommitDetail),
    LogContainsResp(LogContains),
    LogDiffResp(ChangesDiff),
    LogImageResp(HeadImage),
    BlameResp(Blame),
);

pub fn register(desk: &mut Desk) {
    bind::<LogRefsReq, LogRefsResp>(desk, MODULE, "ccm:log-refs");
    bind::<LogPageReq, LogPageResp>(desk, MODULE, "ccm:log-page");
    bind::<LogCommitReq, LogCommitResp>(desk, MODULE, "ccm:log-commit");
    bind::<LogCommitReq, LogContainsResp>(desk, MODULE, "ccm:log-contains");
    bind::<LogDiffReq, LogDiffResp>(desk, MODULE, "ccm:log-diff");
    bind::<LogImageReq, LogImageResp>(desk, MODULE, "ccm:log-image");
    bind::<BlameReq, BlameResp>(desk, MODULE, "ccm:git-blame");
}
