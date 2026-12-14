use super::fwd::{bind, dto, json_req, text_req};
use super::reply::{reply, GitOk};
use core_desk::Desk;

pub const MODULE: &str = "previewGit";
pub const CHANNELS: &[&str] = &["ccm:changes-status", "ccm:changes-diff", "ccm:changes-file", "ccm:changes-discard", "ccm:git-show-image"];

text_req!(ChangesStatusReq(dir), ChangesFileReq(path));

dto! {
    #[serde(untagged)]
    pub enum DiffContext {
        Lines(#[cfg_attr(test, ts(type = "number"))] u32),
        Mode(String),
    }
}

dto! {
    #[derive(Default)]
    #[cfg_attr(test, ts(optional_fields))]
    pub struct DiffOpts {
        #[serde(skip_serializing_if = "Option::is_none")]
        pub context: Option<DiffContext>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub whitespace: Option<String>,
    }
}

dto! {
    #[derive(Default)]
    #[cfg_attr(test, ts(optional_fields))]
    pub struct ChangesDiffReq {
        pub root: String,
        pub path: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub opts: Option<DiffOpts>,
    }
}

dto! {
    #[derive(Default)]
    #[cfg_attr(test, ts(optional_fields))]
    pub struct ChangesDiscardReq {
        pub root: String,
        pub path: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub hunk: Option<String>,
    }
}

dto! {
    #[derive(Default)]
    pub struct ShowImageReq {
        pub root: String,
        pub path: String,
    }
}

json_req!(ChangesDiffReq, ChangesDiscardReq, ShowImageReq);

dto! {
    #[serde(rename_all = "camelCase")]
    #[cfg_attr(test, ts(optional_fields))]
    pub struct ChangeEntry {
        pub path: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub orig_path: Option<String>,
        pub x: String,
        pub y: String,
        pub kind: String,
        pub staged: bool,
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
    pub struct ChangesStatus {
        pub ok: bool,
        pub root: String,
        pub branch: Option<String>,
        pub upstream: Option<String>,
        #[cfg_attr(test, ts(type = "number"))]
        pub ahead: i64,
        #[cfg_attr(test, ts(type = "number"))]
        pub behind: i64,
        pub entries: Vec<ChangeEntry>,
        pub truncated: bool,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    #[cfg_attr(test, ts(optional_fields))]
    pub struct ChangesDiff {
        pub ok: bool,
        pub path: String,
        pub text: String,
        pub binary: bool,
        pub too_large: bool,
        pub untracked: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub partial: Option<bool>,
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct ChangesFile {
        pub ok: bool,
        pub root: String,
        pub rel: String,
        pub kind: Option<String>,
        pub staged: bool,
        pub text: String,
        pub binary: bool,
        pub too_large: bool,
        pub untracked: bool,
    }
}

dto! {
    pub struct HeadImage {
        pub ok: bool,
        #[serde(rename = "dataUrl")]
        pub data_url: String,
        #[cfg_attr(test, ts(type = "number"))]
        pub size: u64,
    }
}

reply!(ChangesStatusResp(ChangesStatus), ChangesDiffResp(ChangesDiff), ChangesFileResp(ChangesFile), ChangesDiscardResp(GitOk), ShowImageResp(HeadImage));

pub fn register(desk: &mut Desk) {
    bind::<ChangesStatusReq, ChangesStatusResp>(desk, MODULE, "ccm:changes-status");
    bind::<ChangesDiffReq, ChangesDiffResp>(desk, MODULE, "ccm:changes-diff");
    bind::<ChangesFileReq, ChangesFileResp>(desk, MODULE, "ccm:changes-file");
    bind::<ChangesDiscardReq, ChangesDiscardResp>(desk, MODULE, "ccm:changes-discard");
    bind::<ShowImageReq, ShowImageResp>(desk, MODULE, "ccm:git-show-image");
}
