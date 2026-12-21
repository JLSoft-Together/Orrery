use super::fwd::{bind, dto, json_req, text_req, NoArgs, ToArgs};
use super::reply::{reply, GitFail};
use crate::args::FromArgs;
use crate::error::UiError;
use core_desk::Desk;
use serde_json::Value;

pub const MODULE: &str = "github";
pub const CHANNELS: &[&str] = &[
    "ccm:gh-pr",
    "ccm:gh-ci",
    "ccm:gh-issues",
    "ccm:gh-accounts",
    "ccm:gh-account-add",
    "ccm:gh-account-remove",
    "ccm:gh-account-default",
];

text_req!(AccountAddReq(token), AccountRemoveReq(id), AccountDefaultReq(id));

dto! {
    #[serde(tag = "op", rename_all = "camelCase")]
    #[cfg_attr(test, ts(optional_fields))]
    pub enum GhPrReq {
        Find {
            root: String,
            #[serde(default, skip_serializing_if = "Option::is_none")]
            remote: Option<String>,
            head: String,
            #[serde(default, skip_serializing_if = "Option::is_none")]
            closed: Option<bool>,
        },
        Base {
            root: String,
            #[serde(default, skip_serializing_if = "Option::is_none")]
            remote: Option<String>,
        },
        Create {
            root: String,
            #[serde(default, skip_serializing_if = "Option::is_none")]
            remote: Option<String>,
            base: String,
            head: String,
            title: String,
            body: String,
        },
        #[serde(rename_all = "camelCase")]
        Merge {
            root: String,
            #[serde(default, skip_serializing_if = "Option::is_none")]
            remote: Option<String>,
            #[cfg_attr(test, ts(type = "number"))]
            number: u64,
            method: String,
            sha: String,
            #[serde(default, skip_serializing_if = "Option::is_none")]
            base: Option<String>,
            #[serde(default, skip_serializing_if = "Option::is_none")]
            head: Option<String>,
            #[serde(default, skip_serializing_if = "Option::is_none")]
            delete_branch: Option<bool>,
        },
        #[serde(rename = "deleteBranch")]
        DeleteBranch {
            root: String,
            #[serde(default, skip_serializing_if = "Option::is_none")]
            remote: Option<String>,
            branch: String,
        },
        Invalid,
    }
}

dto! {
    #[serde(tag = "op", rename_all = "camelCase")]
    #[cfg_attr(test, ts(optional_fields))]
    pub enum GhCiReq {
        Status {
            root: String,
            #[serde(default, skip_serializing_if = "Option::is_none")]
            remote: Option<String>,
            sha: String,
        },
        #[serde(rename_all = "camelCase")]
        Log {
            root: String,
            #[serde(default, skip_serializing_if = "Option::is_none")]
            remote: Option<String>,
            #[cfg_attr(test, ts(type = "number"))]
            job_id: u64,
            #[serde(default, skip_serializing_if = "Option::is_none")]
            #[cfg_attr(test, ts(type = "number"))]
            lines: Option<u64>,
        },
        Watch {
            root: String,
            #[serde(default, skip_serializing_if = "Option::is_none")]
            remote: Option<String>,
            branch: String,
            sha: String,
            #[serde(default, skip_serializing_if = "Option::is_none")]
            #[cfg_attr(test, ts(type = "number"))]
            pr: Option<u64>,
        },
        Unwatch {
            root: String,
            branch: String,
        },
        List,
        Invalid,
    }
}

dto! {
    #[derive(Default)]
    pub struct GhIssuesReq {
        pub op: String,
        pub root: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(type = "number", optional))]
        pub number: Option<u64>,
    }
}

json_req!(GhIssuesReq);

macro_rules! tagged_req {
    ($($t:ty),*) => {
        $(
            impl FromArgs for $t {
                fn from_args(a: &[Value]) -> Result<Self, UiError> {
                    Ok(serde_json::from_value(crate::args::nth(a, 0).clone()).unwrap_or(<$t>::Invalid))
                }
            }
            impl ToArgs for $t {
                fn to_args(&self) -> Vec<Value> {
                    vec![serde_json::to_value(self).unwrap_or(Value::Null)]
                }
            }
        )*
    };
}

tagged_req!(GhPrReq, GhCiReq);

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct GhPr {
        #[cfg_attr(test, ts(type = "number"))]
        pub number: u64,
        pub title: String,
        pub url: String,
        pub state: String,
        pub draft: bool,
        pub head: String,
        pub head_sha: String,
        pub base: String,
        pub mergeable: Option<bool>,
        pub mergeable_state: Option<String>,
    }
}

dto! {
    #[serde(deny_unknown_fields)]
    pub struct GhPrFind {
        pub ok: bool,
        pub pr: Option<GhPr>,
    }
}

dto! {
    #[serde(deny_unknown_fields)]
    pub struct GhPrBase {
        pub ok: bool,
        pub default: String,
        pub branches: Vec<String>,
    }
}

dto! {
    #[serde(deny_unknown_fields)]
    pub struct GhPrCreate {
        pub ok: bool,
        pub pr: GhPr,
        pub watch: Option<String>,
    }
}

dto! {
    #[serde(deny_unknown_fields, rename_all = "camelCase")]
    pub struct GhPrMerge {
        pub ok: bool,
        pub merged: bool,
        pub sha: Option<String>,
        pub branch_deleted: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub delete_error: Option<GitFail>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        pub watch: Option<String>,
    }
}

dto! {
    #[serde(deny_unknown_fields, rename_all = "camelCase")]
    pub struct GhPrBranchDeleted {
        pub ok: bool,
        pub branch_deleted: bool,
    }
}

dto! {
    #[serde(untagged)]
    pub enum GhPrResp {
        Failed(GitFail),
        Find(GhPrFind),
        Base(GhPrBase),
        Create(GhPrCreate),
        Merge(GhPrMerge),
        Deleted(GhPrBranchDeleted),
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct GhCiRun {
        pub name: Option<String>,
        pub state: String,
        pub url: Option<String>,
        #[cfg_attr(test, ts(type = "number | null"))]
        pub job_id: Option<u64>,
        pub started_at: Option<String>,
        pub completed_at: Option<String>,
    }
}

dto! {
    pub struct GhCiWatch {
        pub root: String,
        pub branch: String,
        pub sha: String,
        #[cfg_attr(test, ts(type = "number | null"))]
        pub pr: Option<u64>,
        pub since: f64,
    }
}

dto! {
    #[serde(deny_unknown_fields)]
    pub struct GhCiStatus {
        pub ok: bool,
        pub state: String,
        pub runs: Vec<GhCiRun>,
        pub sha: String,
    }
}

dto! {
    #[serde(deny_unknown_fields)]
    pub struct GhCiLog {
        pub ok: bool,
        pub lines: Vec<String>,
        pub cut: bool,
    }
}

dto! {
    #[serde(deny_unknown_fields)]
    pub struct GhCiWatchAdded {
        pub ok: bool,
        pub watch: String,
    }
}

dto! {
    #[serde(deny_unknown_fields)]
    pub struct GhCiUnwatched {
        pub ok: bool,
        pub removed: bool,
    }
}

dto! {
    #[serde(deny_unknown_fields)]
    pub struct GhCiList {
        pub ok: bool,
        pub watches: Vec<GhCiWatch>,
    }
}

dto! {
    #[serde(untagged)]
    pub enum GhCiResp {
        Failed(GitFail),
        Status(GhCiStatus),
        Log(GhCiLog),
        Added(GhCiWatchAdded),
        Unwatched(GhCiUnwatched),
        List(GhCiList),
    }
}

dto! {
    pub struct GhIssueRow {
        #[cfg_attr(test, ts(type = "number"))]
        pub number: u64,
        pub title: String,
        pub labels: Vec<String>,
        #[serde(rename = "updatedAt")]
        pub updated_at: Option<String>,
        pub author: Option<String>,
        pub url: Option<String>,
    }
}

dto! {
    pub struct GhIssue {
        #[cfg_attr(test, ts(type = "number"))]
        pub number: u64,
        pub title: String,
        pub body: String,
        pub cut: bool,
        pub labels: Vec<String>,
        pub state: Option<String>,
        pub url: Option<String>,
    }
}

dto! {
    #[serde(deny_unknown_fields)]
    pub struct GhIssueList {
        pub ok: bool,
        pub issues: Vec<GhIssueRow>,
    }
}

dto! {
    #[serde(deny_unknown_fields)]
    pub struct GhIssueView {
        pub ok: bool,
        pub issue: GhIssue,
    }
}

dto! {
    #[serde(untagged)]
    pub enum GhIssuesResp {
        Failed(GitFail),
        List(GhIssueList),
        View(GhIssueView),
    }
}

dto! {
    #[serde(rename_all = "camelCase")]
    pub struct GhAccount {
        pub id: String,
        pub login: String,
        pub name: Option<String>,
        pub scopes: Option<Vec<String>>,
        #[cfg_attr(test, ts(type = "number"))]
        pub added_at: i64,
        pub is_default: bool,
    }
}

dto! {
    pub struct GhAccounts {
        pub ok: bool,
        pub accounts: Vec<GhAccount>,
    }
}

reply!(GhAccountsResp(GhAccounts));

pub fn register(desk: &mut Desk) {
    bind::<GhPrReq, GhPrResp>(desk, MODULE, "ccm:gh-pr");
    bind::<GhCiReq, GhCiResp>(desk, MODULE, "ccm:gh-ci");
    bind::<GhIssuesReq, GhIssuesResp>(desk, MODULE, "ccm:gh-issues");
    bind::<NoArgs, GhAccountsResp>(desk, MODULE, "ccm:gh-accounts");
    bind::<AccountAddReq, GhAccountsResp>(desk, MODULE, "ccm:gh-account-add");
    bind::<AccountRemoveReq, GhAccountsResp>(desk, MODULE, "ccm:gh-account-remove");
    bind::<AccountDefaultReq, GhAccountsResp>(desk, MODULE, "ccm:gh-account-default");
}
