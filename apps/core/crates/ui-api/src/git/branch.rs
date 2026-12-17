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
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub head: Option<String>,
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
        #[serde(default, skip_serializing_if = "String::is_empty")]
        pub head: String,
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{from_value, json, to_value};

    #[test]
    fn a_push_without_a_head_keeps_its_old_shape() {
        let old = json!({"root": "/r", "ref": "refs/heads/a", "remote": "o", "branch": "a", "setUpstream": true, "scan": true});
        let req: PushReq = from_value(old.clone()).unwrap();
        assert_eq!(req.head, None);
        assert_eq!(to_value(&req).unwrap(), old);
        let pinned = to_value(PushReq { head: Some("abc".into()), ..req }).unwrap();
        assert_eq!(pinned["head"], "abc");
    }

    #[test]
    fn a_preview_from_an_older_core_reads_with_an_empty_head() {
        let old = json!({"ok": true, "local": "a", "remotes": ["o"], "remote": "o", "branch": "a", "upstream": false, "hasUpstream": false, "exists": false, "commits": [], "more": false});
        assert!(matches!(from_value(old), Ok(PushPreviewResp::Done(PushPreview { head, .. })) if head.is_empty()));
    }

    #[test]
    fn a_push_held_for_a_partial_scan_keeps_how_many_commits_were_scanned() {
        let wire = json!({"ok": false, "error": "secrets", "hits": [], "skipped": [], "truncated": true, "scanError": "partial", "scanned": 200});
        let out: PushResp = from_value(wire.clone()).unwrap();
        assert!(matches!(&out, PushResp::Blocked(b) if b.scanned == Some(200) && b.scan_error.as_deref() == Some("partial")));
        assert_eq!(to_value(out).unwrap(), wire);
    }

    #[test]
    fn a_stale_push_keeps_its_own_error() {
        let wire = json!({"ok": false, "error": "stale"});
        let out: PushResp = from_value(wire.clone()).unwrap();
        assert!(matches!(&out, PushResp::Failed(f) if f.error == "stale"));
        assert_eq!(to_value(out).unwrap(), wire);
    }
}
