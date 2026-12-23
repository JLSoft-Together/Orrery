use crate::vm::status::Status;
use serde_json::Value;

pub const CHANNELS: [&str; 4] = ["ccm:remote-status", "ccm:telegram-state", "ccm:dev-snapshot", "ccm:gh-accounts"];
pub const CHECK_TOKEN: &str = "ccm:telegram-check-token";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Card {
    Phone,
    Telegram,
    Devices,
    GitHub,
}

impl Card {
    pub const ALL: [Card; 4] = [Card::Phone, Card::Telegram, Card::Devices, Card::GitHub];

    pub fn id(self) -> &'static str {
        match self {
            Card::Phone => "phone",
            Card::Telegram => "telegram",
            Card::Devices => "devices",
            Card::GitHub => "github",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardState {
    pub card: Card,
    pub status: Status,
    pub key: &'static str,
    pub arg: String,
    pub action: &'static str,
    pub primary: bool,
}

fn list_len(v: Option<&Value>, key: &str) -> usize {
    v.and_then(|v| v.get(key)).and_then(Value::as_array).map_or(0, Vec::len)
}

pub fn phone(v: Option<&Value>) -> CardState {
    let devices = v.and_then(|v| v.get("devices")).and_then(Value::as_array).cloned().unwrap_or_default();
    let live = devices.iter().filter(|d| d.get("state").and_then(Value::as_str) == Some("connected")).count();
    if devices.is_empty() {
        return CardState { card: Card::Phone, status: Status::Idle, key: "k1.card.phone.none", arg: String::new(), action: "k1.card.phone.pair", primary: true };
    }
    let (status, key) = if live > 0 { (Status::Done, "k1.card.phone.live") } else { (Status::Idle, "k1.card.phone.paired") };
    CardState { card: Card::Phone, status, key, arg: devices.len().to_string(), action: "k1.card.manage", primary: false }
}

pub fn telegram(v: Option<&Value>) -> CardState {
    let t = v.map(super::setup_telegram::parse).unwrap_or_default();
    if t.configured && t.owner.is_some() {
        let bot = t.bot_label().unwrap_or_default();
        let (status, key) = if t.last_error.is_some() { (Status::Error, "k1.card.tele.error") } else { (Status::Done, "k1.card.tele.on") };
        return CardState { card: Card::Telegram, status, key, arg: bot, action: "k1.card.manage", primary: false };
    }
    let key = if t.configured { "k1.card.tele.half" } else { "k1.card.tele.none" };
    CardState { card: Card::Telegram, status: if t.configured { Status::Waiting } else { Status::Idle }, key, arg: String::new(), action: "k1.card.tele.connect", primary: true }
}

pub fn devices(v: Option<&Value>) -> CardState {
    let n = list_len(v, "devices");
    let (status, key) = if n > 0 { (Status::Done, "k1.card.dev.some") } else { (Status::Idle, "k1.card.dev.none") };
    CardState { card: Card::Devices, status, key, arg: n.to_string(), action: "k1.card.dev.pair", primary: false }
}

pub fn github(v: Option<&Value>) -> CardState {
    let rows = v.map(super::setup_github::rows).unwrap_or_default();
    match rows.iter().find(|r| r.default).or(rows.first()) {
        Some(r) => CardState { card: Card::GitHub, status: Status::Done, key: "k1.card.gh.on", arg: r.login.clone(), action: "k1.card.manage", primary: false },
        None => CardState { card: Card::GitHub, status: Status::Idle, key: "k1.card.gh.none", arg: String::new(), action: "k1.card.gh.add", primary: false },
    }
}

pub fn token_shape(raw: &str) -> Option<&str> {
    let s = raw.trim();
    let (id, secret) = s.split_once(':')?;
    let id_ok = (5..=15).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_digit());
    let secret_ok = (30..=64).contains(&secret.len()) && secret.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    (id_ok && secret_ok).then_some(s)
}

pub fn mask_token(token: &str) -> String {
    let id = token.split(':').next().unwrap_or("");
    let head: String = id.chars().take(4).collect();
    format!("{head}\u{2026}:\u{2022}\u{2022}\u{2022}\u{2022}")
}

#[derive(Clone, Default, PartialEq, Eq)]
pub struct Found {
    pub token: String,
    pub bot: Option<String>,
    pub bad: bool,
}

impl Found {
    pub fn masked(&self) -> String {
        mask_token(&self.token)
    }
}

impl std::fmt::Display for Found {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.masked())
    }
}

impl std::fmt::Debug for Found {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Found").field("token", &self.masked()).field("bot", &self.bot).field("bad", &self.bad).finish()
    }
}

pub fn found_of(clip: Option<&str>, last: Option<&Found>) -> Option<Found> {
    let token = token_shape(clip?)?;
    if last.is_some_and(|f| f.token == token) {
        return None;
    }
    Some(Found { token: token.to_owned(), bot: None, bad: false })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TeleStep {
    Token,
    Start,
    Done,
}

impl TeleStep {
    pub const ALL: [TeleStep; 3] = [TeleStep::Token, TeleStep::Start, TeleStep::Done];

    pub fn key(self) -> &'static str {
        match self {
            TeleStep::Token => "k1.tele.step.token",
            TeleStep::Start => "k1.tele.step.start",
            TeleStep::Done => "k1.tele.step.done",
        }
    }
}

pub fn tele_step(configured: bool, owner: bool, editing: bool) -> TeleStep {
    if !configured || editing {
        TeleStep::Token
    } else if !owner {
        TeleStep::Start
    } else {
        TeleStep::Done
    }
}

pub fn auto_after_paired(before_owner: bool, after_owner: bool, armed: bool, receiving: bool) -> Option<bool> {
    (armed && !before_owner && after_owner).then_some(!receiving)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn cards_have_one_status_line_and_one_button() {
        let p = phone(Some(&json!({ "devices": [] })));
        assert_eq!((p.key, p.action, p.primary, p.status), ("k1.card.phone.none", "k1.card.phone.pair", true, Status::Idle));
        let p = phone(Some(&json!({ "devices": [{ "deviceId": "a", "state": "connected" }, { "deviceId": "b" }] })));
        assert_eq!((p.key, p.arg.as_str(), p.action, p.status), ("k1.card.phone.live", "2", "k1.card.manage", Status::Done));
        let t = telegram(Some(&json!({ "configured": true, "bot": "jin_bot", "owner": { "name": "Jin" } })));
        assert_eq!((t.key, t.status, t.action), ("k1.card.tele.on", Status::Done, "k1.card.manage"));
        assert!(t.arg.contains("jin_bot"));
        assert_eq!(telegram(Some(&json!({ "configured": true }))).key, "k1.card.tele.half");
        assert_eq!(telegram(None).action, "k1.card.tele.connect");
        assert_eq!(devices(Some(&json!({ "devices": [{ "id": "x" }] }))).arg, "1");
        assert_eq!(github(Some(&json!({ "accounts": [{ "id": "1", "login": "jin", "isDefault": true }] }))).arg, "jin");
        assert_eq!(github(None).key, "k1.card.gh.none");
    }

    #[test]
    fn only_a_bot_token_shape_is_taken_and_it_is_never_shown_whole() {
        let token = "1234567890:AAEhBP0av28kz0f8TJZr3W7qK2abcdEFGHij";
        assert_eq!(token_shape(&format!("  {token}\n")), Some(token));
        for bad in ["hello", "12:abc", "abcdefgh:AAEhBP0av28kz0f8TJZr3W7qK2abcdEFGHij", "1234567890:short", "1234567890:AAEhBP0av28kz0f8TJZr3W7qK2abcd EFGHij"] {
            assert_eq!(token_shape(bad), None, "{bad}");
        }
        let masked = mask_token(token);
        assert!(!masked.contains("AAEh") && !masked.contains("567890") && masked.starts_with("1234"));
        let f = found_of(Some(token), None).unwrap();
        assert_eq!(format!("{f}"), masked);
        assert!(!format!("{f:?}").contains("AAEh"));
        assert!(found_of(Some(token), Some(&f)).is_none());
        assert!(found_of(Some("note"), None).is_none());
        assert!(found_of(None, None).is_none());
    }

    #[test]
    fn the_sheet_walks_three_steps_and_finishes_once_after_pairing() {
        assert_eq!(tele_step(false, false, false), TeleStep::Token);
        assert_eq!(tele_step(true, false, false), TeleStep::Start);
        assert_eq!(tele_step(true, true, false), TeleStep::Done);
        assert_eq!(tele_step(true, true, true), TeleStep::Token);
        assert_eq!(auto_after_paired(false, true, true, false), Some(true));
        assert_eq!(auto_after_paired(false, true, true, true), Some(false));
        assert_eq!(auto_after_paired(true, true, true, false), None);
        assert_eq!(auto_after_paired(false, true, false, false), None);
    }
}
