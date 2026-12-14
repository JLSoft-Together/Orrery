use super::*;
use crate::error::ErrorCode;

struct Echo(String);

impl FromArgs for Echo {
    fn from_args(args: &[Value]) -> Result<Self, UiError> {
        match args.first().and_then(Value::as_str) {
            Some(s) => Ok(Echo(s.to_string())),
            None => Err(UiError::invalid("arg 0")),
        }
    }
}

fn desk(shape: LegacyShape) -> Desk {
    let mut desk = Desk::new();
    let mut l = Legacy::new(&mut desk, "t");
    l.on("ccm:t-echo", shape, |_, req: Echo| if req.0 == "deny" { Err(UiError::new(ErrorCode::Denied)) } else { Ok(json!({"v": req.0})) });
    desk
}

#[test]
fn ok_passes_through_and_registers_the_channel() {
    let d = desk(LegacyShape::Plain);
    assert_eq!(d.dispatch("ccm:t-echo", json!(["a"])).unwrap(), json!({"v": "a"}));
    assert_eq!(d.channels(), vec!["ccm:t-echo".to_string()]);
}

#[test]
fn plain_shape_turns_errors_into_desk_failures() {
    let d = desk(LegacyShape::Plain);
    assert_eq!(d.dispatch("ccm:t-echo", json!(["deny"])), Err(DeskError::Failed("denied".into())));
    assert_eq!(d.dispatch("ccm:t-echo", json!([1])), Err(DeskError::Failed("invalid".into())));
}

#[test]
fn ok_error_shape_keeps_the_old_json() {
    let d = desk(LegacyShape::OkError);
    assert_eq!(d.dispatch("ccm:t-echo", json!(["deny"])).unwrap(), json!({"ok": false, "error": "denied"}));
}

#[test]
fn registering_twice_does_not_duplicate_the_channel() {
    let mut d = desk(LegacyShape::Plain);
    Legacy::new(&mut d, "t").on("ccm:t-echo", LegacyShape::Plain, |_, _: Echo| Ok(json!(1)));
    assert_eq!(d.channels().len(), 1);
    assert_eq!(d.dispatch("ccm:t-echo", json!(["a"])).unwrap(), json!(1));
}
