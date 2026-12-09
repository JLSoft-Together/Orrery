use serde_json::Value;

pub mod read {
    use super::Value;

    pub fn s(v: &Value) -> Option<String> {
        v.as_str().map(str::to_owned)
    }

    pub fn b(v: &Value) -> Option<bool> {
        v.as_bool()
    }

    pub fn u(v: &Value) -> Option<u64> {
        v.as_u64()
    }

    pub fn v(v: &Value) -> Option<Value> {
        (!v.is_null()).then(|| v.clone())
    }
}

pub mod write {
    use super::Value;

    pub fn s(v: &Option<String>) -> Value {
        v.clone().map(Value::from).unwrap_or(Value::Null)
    }

    pub fn b(v: &Option<bool>) -> Value {
        v.map(Value::from).unwrap_or(Value::Null)
    }

    pub fn u(v: &Option<u64>) -> Value {
        v.map(Value::from).unwrap_or(Value::Null)
    }

    pub fn v(v: &Option<Value>) -> Value {
        v.clone().unwrap_or(Value::Null)
    }
}

#[macro_export]
macro_rules! pos_req {
    ($name:ident { $($idx:literal $field:ident : $kind:ident),+ $(,)? }) => {
        #[derive(Debug, Clone, PartialEq, Default)]
        pub struct $name {
            $(pub $field: $crate::pos_req!(@ty $kind),)+
        }

        impl $crate::args::FromArgs for $name {
            fn from_args(a: &[serde_json::Value]) -> Result<Self, $crate::error::UiError> {
                Ok($name { $($field: $crate::pos::read::$kind($crate::args::nth(a, $idx)),)+ })
            }
        }

        impl $crate::wire::ToArgs for $name {
            fn to_args(&self) -> Vec<serde_json::Value> {
                vec![$($crate::pos::write::$kind(&self.$field)),+]
            }
        }
    };
    (@ty s) => { Option<String> };
    (@ty b) => { Option<bool> };
    (@ty u) => { Option<u64> };
    (@ty v) => { Option<serde_json::Value> };
}
