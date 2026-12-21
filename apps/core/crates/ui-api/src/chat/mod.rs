mod types;

use crate::error::{ErrorCode, UiError};
use crate::hostcall::call;
use crate::obj_req;
use host_core::ipc::CallerPage;
use host_core::HostCore;
use serde_json::Value;

pub use types::*;

pub const CHANNELS: &[&str] = &["ccm:chat"];

obj_req!(ChatReq {
    op => "op": s,
    key => "key": s,
    agent => "agent": s,
    session => "session": s,
    cwd => "cwd": s,
    gen => "gen": s,
    before => "before": v,
    limit => "limit": v,
    form => "form": s,
    branch => "branch": s,
    project => "project": s,
    turn => "turn": v,
    dest => "dest": s,
    root => "root": s,
    commits => "commits": v,
});

pub fn channels() -> Vec<&'static str> {
    CHANNELS.to_vec()
}

pub fn dispatch(core: &HostCore, page: CallerPage<'_>, channel: &str, args: &[Value]) -> Result<Value, UiError> {
    match channel {
        "ccm:chat" => call::<ChatReq, ChatReply>(core, page, channel, args),
        other => Err(UiError::with_detail(ErrorCode::NotFound, other)),
    }
}
