use super::channels::{ChannelError, Load, Reply};
use serde_json::{Value, json};

pub const FULL_ACCESS: &str = "ccm:full-access";
pub const FORGET_GRANTS: &str = "ccm:forget-grants";
pub const FORGOTTEN_MS: u64 = 4000;

#[derive(Clone, Debug, PartialEq)]
pub enum Switch {
    Loading,
    On,
    Off,
    Locked(ChannelError),
}

pub fn read_args() -> Vec<Value> {
    vec![Value::Null]
}

pub fn set_args(on: bool) -> Vec<Value> {
    vec![json!(on)]
}

fn unexpected() -> ChannelError {
    ChannelError::Failed("unexpected reply".to_owned())
}

pub fn load_of(reply: Reply) -> Load<Value> {
    match reply {
        Ok(v @ Value::Bool(_)) => Load::Ready(v),
        Ok(_) => Load::Failed(unexpected()),
        Err(e) => Load::Failed(e),
    }
}

pub fn switch_of(load: &Load<Value>) -> Switch {
    match load {
        Load::Idle | Load::Loading => Switch::Loading,
        Load::Failed(e) => Switch::Locked(e.clone()),
        Load::Ready(Value::Bool(true)) => Switch::On,
        Load::Ready(Value::Bool(false)) => Switch::Off,
        Load::Ready(_) => Switch::Locked(unexpected()),
    }
}

pub fn forgotten(reply: Reply) -> Result<(), ChannelError> {
    match reply {
        Ok(Value::Bool(true)) => Ok(()),
        Ok(_) => Err(unexpected()),
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_boolean_reply_is_a_state() {
        assert_eq!(switch_of(&load_of(Ok(json!(true)))), Switch::On);
        assert_eq!(switch_of(&load_of(Ok(json!(false)))), Switch::Off);
        assert_eq!(switch_of(&load_of(Ok(Value::Null))), Switch::Locked(unexpected()));
        assert_eq!(switch_of(&load_of(Ok(json!("first")))), Switch::Locked(unexpected()));
        assert_eq!(switch_of(&load_of(Err(ChannelError::Offline))), Switch::Locked(ChannelError::Offline));
        assert_eq!(switch_of(&Load::Ready(json!(1))), Switch::Locked(unexpected()));
        assert_eq!(switch_of(&Load::Idle), Switch::Loading);
        assert_eq!(switch_of(&Load::Loading), Switch::Loading);
    }

    #[test]
    fn forget_needs_a_true_reply() {
        assert_eq!(forgotten(Ok(json!(true))), Ok(()));
        assert_eq!(forgotten(Ok(json!(false))), Err(unexpected()));
        assert_eq!(forgotten(Err(ChannelError::Offline)), Err(ChannelError::Offline));
    }

    #[test]
    fn requests_carry_the_wanted_state() {
        assert_eq!(read_args(), vec![Value::Null]);
        assert_eq!(set_args(true), vec![json!(true)]);
        assert_eq!(set_args(false), vec![json!(false)]);
        assert_eq!(FORGOTTEN_MS, 4000);
    }
}
