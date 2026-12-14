use super::changes::MODULE;
use super::fwd::{bind, dto, json_req, text_req};
use super::log::LogCommit;
use super::reply::{reply, GitFail, SecretBlock};
use core_desk::Desk;

pub const CHANNELS: &[&str] = &[
    "ccm:git-branch-create",
    "ccm:git-branch-delete",
    "ccm:git-branch-update",
    "ccm:git-fetch",
    "ccm:git-push-preview",
    "ccm:git-push",
    "ccm:gh-repo-account",
    "ccm:gh-repo-account-set",
];

text_req!(FetchReq(root));

dto! {
    #[derive(Default)]
    pub struct BranchCreateReq {
        pub root: String,
        pub name: String,
        pub base: String,
        pub checkout: bool,
    }
}

dto! {
    #[derive(Default)]
    pub struct BranchRefReq {
        pub root: String,
        #[serde(rename = "ref")]
        pub ref_name: String,
    }
}

dto! {
    #[derive(Default)]
    #[serde(rename_all = "camelCase")]
    #[cfg_attr(test, ts(optional_fields))]
    pub struct PushPreviewReq {
        pub root: String,
        #[serde(rename = "ref")]
        pub ref_name: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub remote: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub branch: Option<String>,
    }
}

dto! {
    #[derive(Default)]
    #[serde(rename_all = "camelCase")]
    pub struct PushReq {
        pub root: String,
        #[serde(rename = "ref")]
        pub ref_name: String,
        pub remote: String,
        pub branch: String,
        pub set_upstream: bool,
        pub scan: bool,
    }
}

dto! {
    #[derive(Default)]
    pub struct RepoAccountReq {
        pub root: String,
        pub remote: String,
    }
}

dto! {
    #[derive(Default)]
    pub struct RepoAccountSetReq {
        pub root: String,
        pub choice: String,
    }
}

json_req!(BranchCreateReq, BranchRefReq, PushPreviewReq, PushReq, RepoAccountReq, RepoAccountSetReq);

dto! {
    #[cfg_attr(test, ts(optional_fields))]
    pub struct BranchOk {
        pub ok: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        pub detail: Option<String>,
    }
}

dto! {
    pub struct PushPreview {
        pub ok: bool,
        pub local: String,
        pub remotes: Vec<String>,
        pub remote: String,
        pub branch: String,
        pub upstream: bool,
        #[serde(rename = "hasUpstream")]
        pub has_upstream: bool,
        pub exists: bool,
        pub commits: Vec<LogCommit>,
        pub more: bool,
    }
}

dto! {
    pub struct RepoAccountRef {
        pub id: String,
        pub login: Option<String>,
    }
}

dto! {
    pub struct GithubRepoAccount {
        pub github: bool,
        pub owner: String,
        pub repo: String,
        pub choice: String,
        pub account: Option<RepoAccountRef>,
        pub access: String,
    }
}

dto! {
    pub struct NoGithubRepo {
        pub github: bool,
    }
}

dto! {
    #[serde(untagged)]
    pub enum RepoAccountResp {
        Linked(GithubRepoAccount),
        Other(NoGithubRepo),
    }
}

dto! {
    #[serde(untagged)]
    pub enum PushResp {
        Blocked(SecretBlock),
        Failed(GitFail),
        Done(BranchOk),
    }
}

reply!(BranchResp(BranchOk), PushPreviewResp(PushPreview));

pub fn register(desk: &mut Desk) {
    bind::<BranchCreateReq, BranchResp>(desk, MODULE, "ccm:git-branch-create");
    bind::<BranchRefReq, BranchResp>(desk, MODULE, "ccm:git-branch-delete");
    bind::<BranchRefReq, BranchResp>(desk, MODULE, "ccm:git-branch-update");
    bind::<FetchReq, BranchResp>(desk, MODULE, "ccm:git-fetch");
    bind::<PushPreviewReq, PushPreviewResp>(desk, MODULE, "ccm:git-push-preview");
    bind::<PushReq, PushResp>(desk, MODULE, "ccm:git-push");
    bind::<RepoAccountReq, RepoAccountResp>(desk, MODULE, "ccm:gh-repo-account");
    bind::<RepoAccountSetReq, bool>(desk, MODULE, "ccm:gh-repo-account-set");
}
