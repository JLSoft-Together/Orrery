use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;

#[derive(Clone, PartialEq)]
pub struct Lenient<T> {
    pub typed: Option<T>,
    raw: Value,
}

impl<T: DeserializeOwned + Serialize> Lenient<T> {
    pub fn from_value(v: &Value) -> Self {
        Lenient { typed: serde_json::from_value(v.clone()).ok(), raw: v.clone() }
    }

    pub fn new(t: T) -> Self {
        let raw = serde_json::to_value(&t).unwrap_or(Value::Null);
        Lenient { typed: Some(t), raw }
    }

    pub fn to_value(&self) -> Value {
        match &self.typed {
            Some(t) => serde_json::to_value(t).unwrap_or_else(|_| self.raw.clone()),
            None => self.raw.clone(),
        }
    }
}

impl<T> std::fmt::Debug for Lenient<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Lenient(..)")
    }
}

impl<T: DeserializeOwned + Serialize> Default for Lenient<T> {
    fn default() -> Self {
        Lenient { typed: None, raw: Value::Null }
    }
}

#[macro_export]
macro_rules! lenient_req {
    ($name:ident($ty:ty)) => {
        #[derive(Debug, Clone, PartialEq, Default)]
        pub struct $name {
            pub input: $crate::lenient::Lenient<$ty>,
        }

        impl $crate::args::FromArgs for $name {
            fn from_args(a: &[serde_json::Value]) -> Result<Self, $crate::error::UiError> {
                Ok($name { input: $crate::lenient::Lenient::from_value($crate::args::nth(a, 0)) })
            }
        }

        impl $crate::wire::ToArgs for $name {
            fn to_args(&self) -> Vec<serde_json::Value> {
                vec![self.input.to_value()]
            }
        }
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Nullable<T> {
    #[default]
    Absent,
    Null,
    Set(T),
}

impl<T> Nullable<T> {
    pub fn is_absent(&self) -> bool {
        matches!(self, Nullable::Absent)
    }
}

impl<T: Serialize> Serialize for Nullable<T> {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Nullable::Set(v) => v.serialize(s),
            _ => s.serialize_none(),
        }
    }
}

impl<'de, T: serde::Deserialize<'de>> serde::Deserialize<'de> for Nullable<T> {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(match Option::<T>::deserialize(d)? {
            Some(v) => Nullable::Set(v),
            None => Nullable::Null,
        })
    }
}

#[cfg(test)]
impl<T> ts_rs::IsOption for Nullable<T> {}
