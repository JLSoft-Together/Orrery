use crate::vm::channels::{Reply, bool_of, num_of, str_of};
use serde_json::{Value, json};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ApkInfo {
    pub session_id: String,
    pub size: f64,
    pub application_id: String,
    pub variant: String,
    pub path: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ApkNote {
    Sent(u32),
    Refused(String),
    Failed(String),
}

pub fn parse_session_apk(payload: &Value) -> Option<Option<ApkInfo>> {
    if str_of(payload, "type") != Some("session") {
        return None;
    }
    let s = payload.get("session")?;
    let id = str_of(s, "id")?.to_owned();
    Some(s.get("apk").filter(|a| a.is_object() && str_of(a, "path").is_some_and(|p| !p.is_empty())).map(|a| ApkInfo {
        session_id: id,
        size: num_of(a, "size").unwrap_or(0.0),
        application_id: str_of(a, "applicationId").unwrap_or("").to_owned(),
        variant: str_of(a, "variant").unwrap_or("").to_owned(),
        path: str_of(a, "path").unwrap_or("").to_owned(),
    }))
}

pub fn offer_args(session_id: &str) -> Vec<Value> {
    vec![json!(session_id)]
}

pub fn parse_offer(reply: &Reply) -> ApkNote {
    match reply {
        Ok(v) if bool_of(v, "ok") => match num_of(v, "sent").unwrap_or(0.0) as u32 {
            0 => ApkNote::Refused("none".into()),
            n => ApkNote::Sent(n),
        },
        Ok(v) => ApkNote::Refused(str_of(v, "error").unwrap_or("other").to_owned()),
        Err(e) => ApkNote::Failed(e.detail()),
    }
}

pub fn refusal_key(code: &str) -> &'static str {
    match code {
        "off" => "run.apk.err.off",
        "invalid" => "run.apk.err.invalid",
        "none" => "run.apk.err.none",
        "offline" => "run.apk.err.offline",
        "notFound" => "run.apk.err.notFound",
        "limit" => "run.apk.err.limit",
        _ => "run.apk.err.other",
    }
}

pub fn size_label(bytes: f64) -> String {
    format!("{:.1} MB", bytes / 1_048_576.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::channels::ChannelError;

    #[test]
    fn session_events_carry_the_apk_only_when_it_has_a_path() {
        let with = json!({ "type": "session", "session": { "id": "s1", "apk": { "path": "/a/app.apk", "size": 2097152, "applicationId": "a.b", "variant": "debug" } } });
        let got = parse_session_apk(&with).unwrap().unwrap();
        assert_eq!((got.session_id.as_str(), got.application_id.as_str(), size_label(got.size).as_str()), ("s1", "a.b", "2.0 MB"));
        assert_eq!(parse_session_apk(&json!({ "type": "session", "session": { "id": "s1", "apk": { "path": "" } } })), Some(None));
        assert_eq!(parse_session_apk(&json!({ "type": "session", "session": { "id": "s1" } })), Some(None));
        assert_eq!(parse_session_apk(&json!({ "type": "log" })), None);
    }

    #[test]
    fn offer_replies_map_to_notes_and_refusal_keys() {
        assert_eq!(parse_offer(&Ok(json!({ "ok": true, "sent": 2 }))), ApkNote::Sent(2));
        assert_eq!(parse_offer(&Ok(json!({ "ok": true, "sent": 0 }))), ApkNote::Refused("none".into()));
        assert_eq!(parse_offer(&Ok(json!({ "ok": false, "error": "off" }))), ApkNote::Refused("off".into()));
        assert_eq!(parse_offer(&Err(ChannelError::Offline)), ApkNote::Failed(String::new()));
        assert_eq!((refusal_key("limit"), refusal_key("zzz")), ("run.apk.err.limit", "run.apk.err.other"));
        assert_eq!(offer_args("s1"), vec![json!("s1")]);
    }
}
