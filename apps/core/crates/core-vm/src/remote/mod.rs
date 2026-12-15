pub mod connect_check;
pub mod connect_flow;
pub mod connect_usb;
pub mod guard;
pub mod install;
pub mod menu;
pub mod push;
mod url;

use serde::{Serialize, Serializer};
use serde_json::{Number, Value};

pub(crate) fn num_value(x: f64) -> Value {
    if x.is_finite() && x.fract() == 0.0 && x.abs() < 9.0e15 {
        Value::from(x as i64)
    } else {
        Number::from_f64(x).map_or(Value::Null, Value::Number)
    }
}

pub(crate) fn ser_num<S: Serializer>(x: &f64, s: S) -> Result<S::Ok, S::Error> {
    num_value(*x).serialize(s)
}

pub(crate) fn ser_opt_num<S: Serializer>(x: &Option<f64>, s: S) -> Result<S::Ok, S::Error> {
    match x {
        Some(v) => num_value(*v).serialize(s),
        None => s.serialize_none(),
    }
}

pub(crate) fn ser_num_map<S: Serializer>(m: &std::collections::BTreeMap<String, f64>, s: S) -> Result<S::Ok, S::Error> {
    let out: std::collections::BTreeMap<&String, Value> = m.iter().map(|(k, v)| (k, num_value(*v))).collect();
    out.serialize(s)
}

pub(crate) fn is_obj(v: &Value) -> bool {
    matches!(v, Value::Object(_) | Value::Array(_))
}

pub(crate) fn field<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    v.as_object().and_then(|o| o.get(key))
}

pub(crate) fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}
