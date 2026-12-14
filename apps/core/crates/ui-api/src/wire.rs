use crate::args::{self, FromArgs};
use crate::error::UiError;
use crate::hostmap::{from_desk, typed};
use crate::legacy::{Legacy, LegacyShape};
use core_desk::{Caller, Ctx};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::sync::Arc;

pub trait ToArgs {
    fn to_args(&self) -> Vec<Value>;
}

pub fn opt_str(v: &Value, key: &str) -> Option<String> {
    v.get(key).and_then(Value::as_str).map(str::to_owned)
}

pub fn opt_num(v: &Value, key: &str) -> Option<f64> {
    v.get(key).and_then(Value::as_f64)
}

pub fn opt_raw(v: &Value, key: &str) -> Option<Value> {
    v.get(key).cloned()
}

pub fn put<T: Into<Value>>(map: &mut Map<String, Value>, key: &str, value: Option<T>) {
    if let Some(v) = value {
        map.insert(key.to_string(), v.into());
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct StrArg {
    pub value: Option<String>,
}

impl FromArgs for StrArg {
    fn from_args(a: &[Value]) -> Result<Self, UiError> {
        Ok(StrArg { value: args::nth(a, 0).as_str().map(str::to_owned) })
    }
}

impl ToArgs for StrArg {
    fn to_args(&self) -> Vec<Value> {
        vec![self.value.clone().map(Value::from).unwrap_or(Value::Null)]
    }
}

#[macro_export]
macro_rules! obj_req {
    ($name:ident { $($field:ident => $key:literal : $kind:ident),+ $(,)? }) => {
        #[derive(Debug, Clone, PartialEq, Default)]
        pub struct $name {
            $(pub $field: $crate::obj_req!(@ty $kind),)+
        }

        impl $crate::args::FromArgs for $name {
            fn from_args(a: &[serde_json::Value]) -> Result<Self, $crate::error::UiError> {
                let req = $crate::args::nth(a, 0);
                Ok($name { $($field: $crate::obj_req!(@read $kind, req, $key),)+ })
            }
        }

        impl $crate::wire::ToArgs for $name {
            fn to_args(&self) -> Vec<serde_json::Value> {
                let mut map = serde_json::Map::new();
                $($crate::wire::put(&mut map, $key, self.$field.clone());)+
                vec![serde_json::Value::Object(map)]
            }
        }
    };
    (@ty s) => { Option<String> };
    (@ty f) => { Option<f64> };
    (@ty v) => { Option<serde_json::Value> };
    (@read s, $req:ident, $key:literal) => { $crate::wire::opt_str($req, $key) };
    (@read f, $req:ident, $key:literal) => { $crate::wire::opt_num($req, $key) };
    (@read v, $req:ident, $key:literal) => { $crate::wire::opt_raw($req, $key) };
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PreviewFailure {
    pub ok: bool,
    pub error: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub detail: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub tool: Option<String>,
}

#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PreviewOutcome<T> {
    Failed(PreviewFailure),
    Done(T),
}

#[derive(Clone)]
pub struct Inner {
    caller: Caller,
}

impl Inner {
    pub fn new(caller: Caller) -> Arc<Self> {
        Arc::new(Inner { caller })
    }

    pub fn run<R: DeserializeOwned>(&self, ctx: &Ctx, channel: &str, args: Vec<Value>) -> Result<R, UiError> {
        let out = self.caller.call(ctx, channel, Value::Array(args)).map_err(from_desk)?;
        typed(out, channel)
    }
}

pub fn bind<Req, Resp>(l: &mut Legacy, inner: &Arc<Inner>, channel: &'static str)
where
    Req: FromArgs + ToArgs + 'static,
    Resp: DeserializeOwned + Serialize + 'static,
{
    let inner = inner.clone();
    l.on(channel, LegacyShape::Plain, move |ctx, req: Req| inner.run::<Resp>(ctx, channel, req.to_args()));
}
