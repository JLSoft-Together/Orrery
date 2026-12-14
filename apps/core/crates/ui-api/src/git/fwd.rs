use crate::args::{self, FromArgs};
use crate::error::{ErrorCode, UiError};
use crate::hostmap::{from_desk, typed};
use crate::legacy::{Legacy, LegacyShape};
use core_desk::{Ctx, Desk};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;

pub use crate::wire::ToArgs;

pub fn lenient<T: DeserializeOwned + Default>(a: &[Value], i: usize) -> T {
    serde_json::from_value(args::nth(a, i).clone()).unwrap_or_default()
}

pub fn bind<Req, Resp>(desk: &mut Desk, module: &'static str, channel: &'static str)
where
    Req: FromArgs + ToArgs + 'static,
    Resp: DeserializeOwned + Serialize + 'static,
{
    let old = desk.caller().handler(channel);
    Legacy::new(desk, module).on(channel, LegacyShape::Plain, move |ctx: &Ctx, req: Req| {
        let Some(handler) = old.as_ref() else { return Err(UiError::with_detail(ErrorCode::NotFound, channel)) };
        let out = (**handler)(ctx, &req.to_args()).map_err(from_desk)?;
        typed::<Resp>(out, channel)
    });
}

macro_rules! dto {
    ($($item:item)*) => {
        $(
            #[cfg_attr(test, derive(ts_rs::TS), ts(export))]
            #[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
            $item
        )*
    };
}

macro_rules! json_req {
    ($($t:ty),* $(,)?) => {
        $(
            impl $crate::args::FromArgs for $t {
                fn from_args(a: &[serde_json::Value]) -> Result<Self, $crate::error::UiError> {
                    Ok($crate::git::fwd::lenient(a, 0))
                }
            }
            impl $crate::wire::ToArgs for $t {
                fn to_args(&self) -> Vec<serde_json::Value> {
                    vec![serde_json::to_value(self).unwrap_or(serde_json::Value::Null)]
                }
            }
        )*
    };
}

macro_rules! text_req {
    ($($t:ident($f:ident)),* $(,)?) => {
        $(
            $crate::git::fwd::dto! {
                #[derive(Default)]
                pub struct $t {
                    pub $f: String,
                }
            }
            impl $crate::args::FromArgs for $t {
                fn from_args(a: &[serde_json::Value]) -> Result<Self, $crate::error::UiError> {
                    Ok($t { $f: $crate::args::text(a, 0) })
                }
            }
            impl $crate::wire::ToArgs for $t {
                fn to_args(&self) -> Vec<serde_json::Value> {
                    vec![serde_json::Value::String(self.$f.clone())]
                }
            }
        )*
    };
}

pub(crate) use {dto, json_req, text_req};

#[derive(Debug, Clone, Copy, Default)]
pub struct NoArgs;

impl FromArgs for NoArgs {
    fn from_args(_: &[Value]) -> Result<Self, UiError> {
        Ok(NoArgs)
    }
}

impl ToArgs for NoArgs {
    fn to_args(&self) -> Vec<Value> {
        Vec::new()
    }
}
