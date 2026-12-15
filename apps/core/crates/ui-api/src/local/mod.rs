mod types;

use crate::args::FromArgs;
use crate::error::{ErrorCode, UiError};
use crate::git::fwd::NoArgs;
use crate::hostmap::typed;
use crate::pos_req;
use crate::wire::ToArgs;
use host_core::ipc::CallerPage;
use host_core::HostCore;
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;

pub use types::*;

pub const CHANNELS: &[&str] = &[
    "ccm:pty-endpoint",
    "ccm:editor-dirty",
    "ccm:editor-save-reply",
    "ccm:pick-folder",
    "ccm:open-external",
    "ccm:appearance",
    "ccm:locale",
    "ccm:login-item",
    "ccm:orrery-reply",
    "ccm:orrery-ready",
    "ccm:focus-reply",
    "ccm:menu-toast-sync",
    "ccm:badge",
    "ccm:tray-waiting",
    "ccm:clipboard-image",
    "ccm:clipboard-image-file",
];

pos_req!(EditorDirtyReq { 0 files: v, 1 auto_save: v });
pos_req!(EditorSaveReplyReq { 0 id: u, 1 saved: b });
pos_req!(PickFolderReq { 0 near: s });
pos_req!(OpenExternalReq { 0 url: s });
pos_req!(AppearanceReq { 0 look: v });
pos_req!(LocaleReq { 0 locale: s });
pos_req!(LoginItemReq { 0 set: b });
pos_req!(OrreryReplyReq { 0 id: s, 1 value: v });
pos_req!(FocusReplyReq { 0 ok: b });
pos_req!(MenuToastSyncReq { 0 payload: v });
pos_req!(BadgeReq { 0 count: u, 1 attention: b });
pos_req!(TrayWaitingReq { 0 waiting: v });
pos_req!(ClipboardImageReq { 0 data_url: s });
pos_req!(ClipboardImageFileReq { 0 file: s });

pub fn channels() -> Vec<&'static str> {
    CHANNELS.to_vec()
}

fn call<Req, Resp>(core: &HostCore, page: CallerPage<'_>, channel: &str, args: &[Value]) -> Result<Value, UiError>
where
    Req: FromArgs + ToArgs,
    Resp: DeserializeOwned + Serialize,
{
    let req = Req::from_args(args)?;
    let out = host_core::ipc::dispatch(core, page, channel, &req.to_args()).map_err(|e| UiError::with_detail(ErrorCode::NotFound, &e))?;
    let resp: Resp = typed(out, channel)?;
    serde_json::to_value(resp).map_err(|_| UiError::failed(channel))
}

pub fn dispatch(core: &HostCore, page: CallerPage<'_>, channel: &str, args: &[Value]) -> Result<Value, UiError> {
    match channel {
        "ccm:pty-endpoint" => call::<NoArgs, Option<PtyEndpoint>>(core, page, channel, args),
        "ccm:editor-dirty" => call::<EditorDirtyReq, ()>(core, page, channel, args),
        "ccm:editor-save-reply" => call::<EditorSaveReplyReq, ()>(core, page, channel, args),
        "ccm:pick-folder" => call::<PickFolderReq, Option<String>>(core, page, channel, args),
        "ccm:open-external" => call::<OpenExternalReq, bool>(core, page, channel, args),
        "ccm:appearance" => call::<AppearanceReq, bool>(core, page, channel, args),
        "ccm:locale" => call::<LocaleReq, bool>(core, page, channel, args),
        "ccm:login-item" => call::<LoginItemReq, Option<bool>>(core, page, channel, args),
        "ccm:orrery-reply" => call::<OrreryReplyReq, ()>(core, page, channel, args),
        "ccm:orrery-ready" => call::<NoArgs, ()>(core, page, channel, args),
        "ccm:focus-reply" => call::<FocusReplyReq, ()>(core, page, channel, args),
        "ccm:menu-toast-sync" => call::<MenuToastSyncReq, ()>(core, page, channel, args),
        "ccm:badge" => call::<BadgeReq, ()>(core, page, channel, args),
        "ccm:tray-waiting" => call::<TrayWaitingReq, ()>(core, page, channel, args),
        "ccm:clipboard-image" => call::<ClipboardImageReq, bool>(core, page, channel, args),
        "ccm:clipboard-image-file" => call::<ClipboardImageFileReq, bool>(core, page, channel, args),
        other => Err(UiError::with_detail(ErrorCode::NotFound, other)),
    }
}
