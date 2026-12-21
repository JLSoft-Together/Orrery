use crate::args::FromArgs;
use crate::error::{ErrorCode, UiError};
use crate::hostmap::typed;
use crate::wire::ToArgs;
use host_core::ipc::CallerPage;
use host_core::HostCore;
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;

pub fn call<Req, Resp>(core: &HostCore, page: CallerPage<'_>, channel: &str, args: &[Value]) -> Result<Value, UiError>
where
    Req: FromArgs + ToArgs,
    Resp: DeserializeOwned + Serialize,
{
    let req = Req::from_args(args)?;
    let out = host_core::ipc::dispatch(core, page, channel, &req.to_args()).map_err(|e| host_error(&e))?;
    typed::<Resp>(out.clone(), channel)?;
    Ok(out)
}

pub fn host_error(e: &str) -> UiError {
    if e.starts_with("not ported") || e.starts_with("unknown channel") {
        UiError::with_detail(ErrorCode::NotFound, e)
    } else {
        UiError::with_detail(ErrorCode::Failed, e)
    }
}
