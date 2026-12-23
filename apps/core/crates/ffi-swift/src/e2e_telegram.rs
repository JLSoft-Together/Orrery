use e2e_proto::{loopback_url, ErrorBody, TelegramSeed};
use serde_json::{json, Value};

pub const URL_ENV: &str = "CCM_TELEGRAM_URL_OVERRIDE";

pub type Call<'a> = dyn Fn(&str, Value) -> Result<Value, String> + 'a;

fn same_base(a: &str, b: &str) -> bool {
    a.trim_end_matches('/').eq_ignore_ascii_case(b.trim_end_matches('/'))
}

fn step(call: &Call, channel: &str, args: Value) -> Result<Value, ErrorBody> {
    let out = call(channel, args).map_err(|e| ErrorBody::unsupported(format!("seed telegram: {channel} failed: {e}")))?;
    if out.get("ok") == Some(&Value::Bool(false)) {
        let why = out.get("error").and_then(Value::as_str).unwrap_or("failed");
        return Err(ErrorBody::bad_args(format!("seed telegram: {channel} refused: {why}")));
    }
    Ok(out)
}

pub fn seed(call: &Call, base: Option<&str>, seed: &TelegramSeed) -> Result<Value, ErrorBody> {
    if !base.is_some_and(|b| loopback_url(b, &["http://"]) && same_base(b, &seed.api)) {
        return Err(ErrorBody::unsupported(format!("seed telegram: the app must be launched with {URL_ENV} set to the loopback api")));
    }
    let state = step(call, "ccm:telegram-state", Value::Null)?;
    if state.get("owner").is_some_and(Value::is_object) {
        step(call, "ccm:telegram-set", json!({ "receiving": true }))?;
        return Ok(json!({ "paired": true }));
    }
    step(call, "ccm:telegram-set", json!({ "token": seed.token }))?;
    step(call, "ccm:telegram-pair", json!(true))?;
    let state = step(call, "ccm:telegram-state", Value::Null)?;
    let code = state.get("pairCode").and_then(Value::as_str).ok_or_else(|| ErrorBody::unsupported("seed telegram: no pairing code, the token was not accepted"))?;
    Ok(json!({ "paired": false, "pairCode": code }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use e2e_proto::ErrorCode;
    use std::sync::Mutex;

    const BASE: &str = "http://127.0.0.1:4000";

    fn wanted() -> TelegramSeed {
        TelegramSeed { api: BASE.into(), token: "900900:x".into(), paired_chat_id: json!(1) }
    }

    fn run(base: Option<&str>, replies: impl Fn(&str, &Value) -> Result<Value, String>) -> (Result<Value, ErrorBody>, Vec<String>) {
        let seen = Mutex::new(Vec::new());
        let call = |channel: &str, args: Value| {
            seen.lock().unwrap().push(format!("{channel} {args}"));
            replies(channel, &args)
        };
        let out = seed(&call, base, &wanted());
        (out, seen.into_inner().unwrap())
    }

    #[test]
    fn a_missing_or_foreign_base_never_reaches_the_app() {
        for base in [None, Some("https://api.telegram.org"), Some("http://127.0.0.1:4001")] {
            let (out, seen) = run(base, |_, _| Ok(json!({})));
            assert_eq!(out.unwrap_err().code, ErrorCode::Unsupported);
            assert!(seen.is_empty());
        }
    }

    #[test]
    fn first_call_saves_the_token_and_returns_the_pairing_code() {
        let (out, seen) = run(Some("http://127.0.0.1:4000/"), |channel, _| match channel {
            "ccm:telegram-state" => Ok(json!({ "owner": null, "pairCode": "123456" })),
            _ => Ok(json!({ "ok": true })),
        });
        assert_eq!(out.unwrap(), json!({ "paired": false, "pairCode": "123456" }));
        assert!(seen[1].starts_with("ccm:telegram-set") && seen[1].contains("900900:x"));
        assert!(seen[2].starts_with("ccm:telegram-pair"));
    }

    #[test]
    fn a_paired_app_only_turns_receiving_on() {
        let (out, seen) = run(Some(BASE), |_, _| Ok(json!({ "owner": { "name": "o" } })));
        assert_eq!(out.unwrap(), json!({ "paired": true }));
        assert_eq!(seen.len(), 2);
        assert!(seen[1].contains("receiving"));
    }

    #[test]
    fn refusals_and_missing_codes_are_errors() {
        let (out, _) = run(Some(BASE), |channel, _| match channel {
            "ccm:telegram-set" => Ok(json!({ "ok": false, "error": "invalid-token" })),
            _ => Ok(json!({})),
        });
        assert_eq!(out.unwrap_err().code, ErrorCode::BadArgs);
        let (out, _) = run(Some(BASE), |_, _| Ok(json!({})));
        assert_eq!(out.unwrap_err().code, ErrorCode::Unsupported);
        let (out, _) = run(Some(BASE), |_, _| Err("desk off".into()));
        assert_eq!(out.unwrap_err().code, ErrorCode::Unsupported);
    }
}
