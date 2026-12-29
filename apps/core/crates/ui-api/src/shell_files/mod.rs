mod types;

use crate::args::FromArgs;
use crate::error::{ErrorCode, UiError};
use crate::git::fwd::NoArgs;
use crate::hostcall::call;
use crate::pos_req;
use crate::wire::StrArg;
use host_core::ipc::CallerPage;
use host_core::HostCore;
use serde_json::Value;

pub use types::*;

pub const FILES_CHANNELS: &[&str] = &["ccm:preview-url", "ccm:open-path", "ccm:reveal", "ccm:pick-file", "ccm:pick-files", "ccm:logs", "ccm:bug-report-preview", "ccm:bug-report-save"];

pub const PREVIEW_CHANNELS: &[&str] = &[
    "ccm:grant-folder",
    "ccm:request-access",
    "ccm:forget-grants",
    "ccm:full-access",
    "ccm:list-files",
    "ccm:watch",
    "ccm:unwatch",
    "ccm:changes-watch",
    "ccm:changes-unwatch",
    "ccm:project-root",
];

pub fn channels() -> Vec<&'static str> {
    FILES_CHANNELS.iter().chain(PREVIEW_CHANNELS).copied().collect()
}

pos_req!(PreviewUrlReq { 0 path: s, 1 root: s });
pos_req!(PickFileReq { 0 kind: s, 1 near: s });
pos_req!(LogsReq { 0 action: s, 1 page: v });
pos_req!(FullAccessReq { 0 on: v });
pos_req!(ProjectRootReq { 0 dir: v, 1 remembered: v });

#[derive(Debug, Clone, PartialEq, Default)]
pub struct BugReportSaveReq {
    pub page: Option<Value>,
    pub errors: Option<Value>,
    pub dumps: Option<Value>,
}

impl FromArgs for BugReportSaveReq {
    fn from_args(a: &[Value]) -> Result<Self, UiError> {
        let req = crate::args::nth(a, 0);
        Ok(BugReportSaveReq { page: crate::wire::opt_raw(req, "page"), errors: crate::wire::opt_raw(req, "errors"), dumps: crate::wire::opt_raw(req, "dumps") })
    }
}

impl crate::wire::ToArgs for BugReportSaveReq {
    fn to_args(&self) -> Vec<Value> {
        let mut map = serde_json::Map::new();
        crate::wire::put(&mut map, "page", self.page.clone());
        crate::wire::put(&mut map, "errors", self.errors.clone());
        crate::wire::put(&mut map, "dumps", self.dumps.clone());
        vec![Value::Object(map)]
    }
}

pub fn dispatch(core: &HostCore, page: CallerPage<'_>, channel: &str, args: &[Value]) -> Result<Value, UiError> {
    match channel {
        "ccm:preview-url" => call::<PreviewUrlReq, Option<PreviewTarget>>(core, page, channel, args),
        "ccm:open-path" => call::<StrArg, String>(core, page, channel, args),
        "ccm:reveal" => call::<StrArg, bool>(core, page, channel, args),
        "ccm:pick-file" => call::<PickFileReq, Option<String>>(core, page, channel, args),
        "ccm:pick-files" => call::<NoArgs, Vec<String>>(core, page, channel, args),
        "ccm:logs" => call::<LogsReq, Option<LogsOutcome>>(core, page, channel, args),
        "ccm:bug-report-preview" => call::<NoArgs, BugReportPreview>(core, page, channel, args),
        "ccm:bug-report-save" => call::<BugReportSaveReq, BugReportSaved>(core, page, channel, args),
        "ccm:grant-folder" => call::<NoArgs, Option<String>>(core, page, channel, args),
        "ccm:request-access" => call::<StrArg, bool>(core, page, channel, args),
        "ccm:forget-grants" => call::<NoArgs, bool>(core, page, channel, args),
        "ccm:full-access" => call::<FullAccessReq, bool>(core, page, channel, args),
        "ccm:list-files" => call::<StrArg, Option<PreviewFileList>>(core, page, channel, args),
        "ccm:watch" | "ccm:unwatch" | "ccm:changes-watch" | "ccm:changes-unwatch" => call::<StrArg, bool>(core, page, channel, args),
        "ccm:project-root" => call::<ProjectRootReq, Option<ProjectRootFacts>>(core, page, channel, args),
        other => Err(UiError::with_detail(ErrorCode::NotFound, other)),
    }
}
