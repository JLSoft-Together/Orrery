mod resp;

use crate::legacy::Legacy;
use crate::obj_req;
use crate::wire::{bind, Inner, StrArg};
use core_desk::preview::history::LocalHistory;
use core_desk::preview::ipc_tools;
use core_desk::{Desk, DeskEnv};
use std::sync::Arc;

pub use resp::*;

pub const MODULE: &str = "previewTools";
pub const CHANNELS: &[&str] = &[
    "ccm:env-check",
    "ccm:env-reveal",
    "ccm:i18n-scan",
    "ccm:scripts",
    "ccm:format",
    "ccm:check-run",
    "ccm:check-cancel",
    "ccm:perm-read",
    "ccm:ctx-sources",
    "ccm:memory-doctor",
    "ccm:perm-allow",
    "ccm:sensitive-deny",
    "ccm:replace-files",
    "ccm:http-send",
    "ccm:http-cancel",
];

obj_req!(EnvRevealReq { root => "root": s, file => "file": v, key => "key": v });
obj_req!(FormatReq { text => "text": s, path => "path": s });
obj_req!(CheckRunReq { dir => "dir": s, check => "check": v });
obj_req!(PermAllowReq { root => "root": s, rules => "rules": v });
obj_req!(SensitiveDenyReq { project => "project": s, rule => "rule": v, tool => "tool": v, scope => "scope": v });
obj_req!(ReplaceFilesReq { dir => "dir": s, query => "query": v, replacement => "replacement": v, files => "files": v });
obj_req!(HttpSendReq { method => "method": v, url => "url": v, headers => "headers": v, body => "body": v, id => "id": v });

pub fn register(desk: &mut Desk, env: &DeskEnv) {
    let history = Arc::new(LocalHistory::new(env.data_dir.clone()));
    let mut old = Desk::new();
    ipc_tools::register(&mut old, env, history);
    let inner = Inner::new(old.caller());
    let mut l = Legacy::new(desk, MODULE);
    bind::<StrArg, EnvCheckResp>(&mut l, &inner, "ccm:env-check");
    bind::<EnvRevealReq, EnvValueResp>(&mut l, &inner, "ccm:env-reveal");
    bind::<StrArg, I18nScanResp>(&mut l, &inner, "ccm:i18n-scan");
    bind::<StrArg, Option<ToolsScripts>>(&mut l, &inner, "ccm:scripts");
    bind::<FormatReq, FormatResp>(&mut l, &inner, "ccm:format");
    bind::<CheckRunReq, CheckRunResp>(&mut l, &inner, "ccm:check-run");
    bind::<StrArg, bool>(&mut l, &inner, "ccm:check-cancel");
    bind::<StrArg, PermReadResp>(&mut l, &inner, "ccm:perm-read");
    bind::<StrArg, CtxSourcesResp>(&mut l, &inner, "ccm:ctx-sources");
    bind::<StrArg, MemoryDoctorResp>(&mut l, &inner, "ccm:memory-doctor");
    bind::<PermAllowReq, RulesAddedResp>(&mut l, &inner, "ccm:perm-allow");
    bind::<SensitiveDenyReq, RulesAddedResp>(&mut l, &inner, "ccm:sensitive-deny");
    bind::<ReplaceFilesReq, ReplaceResp>(&mut l, &inner, "ccm:replace-files");
    bind::<HttpSendReq, HttpSendResp>(&mut l, &inner, "ccm:http-send");
    bind::<StrArg, bool>(&mut l, &inner, "ccm:http-cancel");
}
