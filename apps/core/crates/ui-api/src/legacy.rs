use crate::args::FromArgs;
use crate::error::UiError;
use core_desk::{Ctx, Desk, DeskError};
use serde::Serialize;
use serde_json::{json, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LegacyShape {
    Plain,
    OkError,
}

pub struct Legacy<'a> {
    desk: &'a mut Desk,
    module: &'static str,
}

impl<'a> Legacy<'a> {
    pub fn new(desk: &'a mut Desk, module: &'static str) -> Self {
        Legacy { desk, module }
    }

    pub fn on<Req, Resp, F>(&mut self, channel: &'static str, shape: LegacyShape, f: F)
    where
        Req: FromArgs + 'static,
        Resp: Serialize + 'static,
        F: Fn(&Ctx, Req) -> Result<Resp, UiError> + Send + Sync + 'static,
    {
        self.desk.on(self.module, channel, move |ctx, args| adapt(shape, Req::from_args(args).and_then(|req| f(ctx, req))));
    }
}

pub fn adapt<Resp: Serialize>(shape: LegacyShape, out: Result<Resp, UiError>) -> Result<Value, DeskError> {
    match (out, shape) {
        (Ok(resp), _) => serde_json::to_value(resp).map_err(|_| DeskError::Failed(crate::ErrorCode::Failed.as_str().to_string())),
        (Err(e), LegacyShape::Plain) => Err(e.into()),
        (Err(e), LegacyShape::OkError) => Ok(json!({"ok": false, "error": e.code.as_str()})),
    }
}

#[cfg(test)]
mod tests;
