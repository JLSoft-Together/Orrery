use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{ButtonKind, SheetAct, SheetModel, SheetRow, Step, confirm, note_of};
use crate::vm::channels::{ChannelEvent, Reply, bool_of, num_of, str_of};
use crate::vm::remote_share::{Account, accounts, install_links, install_op};
use crate::vm::status::Status;
use gpui::{App, ClipboardItem, SharedString};
use serde_json::{Value, json};

pub const ROLES: [(&str, &str, &str); 3] = [("view", "k1.role.view", "k1.role.viewHint"), ("chat", "k1.role.chat", "k1.role.chatHint"), ("full", "k1.role.full", "k1.role.fullHint")];
const STATUS: &str = "ccm:remote-status";
const START: &str = "ccm:remote-pair-start";
const CANCEL: &str = "ccm:remote-pair-cancel";
const ENABLE: &str = "ccm:remote-enable";
const INSTALL: &str = "ccm:remote-install";
const QUICK: &str = "ccm:remote-relay-quick";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Apk,
    Status,
    Pair,
    Idle,
}

pub struct PhonePairSheet {
    pub qr: Option<String>,
    pub exp: Option<i64>,
    pub via: String,
    pub failed: bool,
    pub paired: bool,
    pub enabled: Option<bool>,
    pub role: &'static str,
    pub relay: bool,
    pub tab: &'static str,
    pub apk: Option<String>,
    pub apk_failed: bool,
    pub accounts: Vec<Account>,
    pub deploying: bool,
}

impl Default for PhonePairSheet {
    fn default() -> PhonePairSheet {
        PhonePairSheet {
            qr: None,
            exp: None,
            via: String::new(),
            failed: false,
            paired: false,
            enabled: None,
            role: "full",
            relay: false,
            tab: "have",
            apk: None,
            apk_failed: false,
            accounts: Vec::new(),
            deploying: false,
        }
    }
}

impl PhonePairSheet {
    pub fn minutes_left(&self, now_secs: i64) -> Option<i64> {
        self.exp.map(|e| ((e - now_secs).max(0) + 59) / 60)
    }

    pub fn stage(&self) -> Stage {
        if self.tab == "noapp" && self.apk.is_none() && !self.apk_failed {
            Stage::Apk
        } else if self.tab == "noapp" {
            Stage::Idle
        } else if self.enabled.is_none() {
            Stage::Status
        } else if self.enabled == Some(true) && self.qr.is_none() && !self.failed {
            Stage::Pair
        } else {
            Stage::Idle
        }
    }

    pub fn needs_enable(&self) -> bool {
        self.tab == "have" && self.enabled == Some(false)
    }

    fn fresh_code(&mut self) -> Step {
        self.qr = None;
        self.failed = false;
        self.paired = false;
        Step::Seq(vec![Step::Call { channel: CANCEL, args: Vec::new() }, Step::Reload])
    }

    fn role_rows(&self, cx: &App) -> Vec<SheetRow> {
        ROLES
            .iter()
            .map(|(id, title, hint)| {
                let on = *id == self.role;
                SheetRow {
                    id: format!("role:{id}"),
                    title: t(cx, title).to_string(),
                    detail: Some(t(cx, hint).to_string()),
                    status: on.then(|| (Status::Done, t(cx, "k1.pair.picked"))),
                    group: Some(t(cx, "k1.pair.roleGroup").to_string()),
                    actions: if on { Vec::new() } else { vec![SheetAct::new("role", t(cx, "k1.pair.pick"), ButtonKind::Ghost)] },
                    wrap: true,
                    ..SheetRow::default()
                }
            })
            .collect()
    }

    fn relay_rows(&self, cx: &App) -> Vec<SheetRow> {
        let group = Some(t(cx, "k1.pair.awayGroup").to_string());
        let (status, actions) = if self.relay {
            ((Status::Done, t(cx, "k1.pair.awayOn")), Vec::new())
        } else if self.deploying {
            ((Status::Waiting, t(cx, "k1.pair.awayBusy")), Vec::new())
        } else {
            ((Status::Idle, t(cx, "k1.pair.awayOff")), vec![SheetAct::new("relay", t(cx, "k1.pair.awayTurnOn"), ButtonKind::Secondary)])
        };
        let mut rows = vec![SheetRow { id: "relay".into(), title: t(cx, "k1.away").to_string(), detail: Some(t(cx, "k1.pair.awayHint").to_string()), status: Some(status), group: group.clone(), actions, wrap: true, ..SheetRow::default() }];
        rows.extend(self.accounts.iter().map(|a| SheetRow {
            id: format!("acct:{}", a.id),
            title: if a.name.is_empty() { a.id.clone() } else { a.name.clone() },
            group: group.clone(),
            actions: vec![SheetAct::new("acct", t(cx, "k1.pair.pick"), ButtonKind::Secondary)],
            ..SheetRow::default()
        }));
        rows
    }
}

impl SheetModel for PhonePairSheet {
    fn id(&self) -> &'static str {
        "pairqr"
    }
    fn icon(&self) -> Icon {
        Icon::Phone
    }
    fn title(&self, cx: &App) -> SharedString {
        t(cx, "k1.pair.title")
    }
    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        match self.stage() {
            Stage::Apk => Some((INSTALL, install_op("start"))),
            Stage::Status => Some((STATUS, Vec::new())),
            Stage::Pair => Some((START, vec![json!({ "role": self.role })])),
            Stage::Idle => None,
        }
    }
    fn parse(&mut self, v: &Value) -> bool {
        match self.stage() {
            Stage::Apk => {
                self.apk = install_links(v).into_iter().next();
                self.apk_failed = self.apk.is_none();
                false
            }
            Stage::Status => {
                self.enabled = Some(bool_of(v, "enabled"));
                self.enabled == Some(true)
            }
            Stage::Pair => {
                self.qr = str_of(v, "qr").map(str::to_owned);
                self.exp = num_of(v, "exp").map(|e| e as i64);
                self.via = str_of(v, "via").unwrap_or("qr").to_owned();
                self.relay = bool_of(v, "relay");
                self.failed = self.qr.is_none();
                false
            }
            Stage::Idle => false,
        }
    }
    fn tabs(&self, cx: &App) -> Vec<(&'static str, SharedString)> {
        vec![("have", t(cx, "k1.pair.tabHave")), ("noapp", t(cx, "k1.pair.tabNoApp"))]
    }
    fn tab(&self) -> &'static str {
        self.tab
    }
    fn set_tab(&mut self, tab: &'static str) {
        self.tab = tab;
    }
    fn qr(&self) -> Option<String> {
        if self.tab == "noapp" {
            return self.apk.clone();
        }
        self.qr.clone().filter(|_| !self.paired && self.enabled == Some(true))
    }
    fn events(&self) -> &'static [&'static str] {
        &["ccm:remote-changed"]
    }
    fn event(&mut self, ev: &ChannelEvent, _: &App) -> Step {
        if self.qr.is_some() && !self.paired && str_of(&ev.payload, "pairEnded") == Some("paired") {
            self.paired = true;
        }
        Step::Nothing
    }
    fn hint(&self, cx: &App) -> Option<SharedString> {
        if self.tab == "noapp" {
            return Some(t(cx, if self.apk_failed { "k1.pair.apkNone" } else { "k1.pair.apkHint" }));
        }
        if self.needs_enable() {
            return Some(t(cx, "k1.pair.enableHint"));
        }
        if self.failed {
            return Some(t(cx, "remote.qr.failed"));
        }
        if self.paired {
            return None;
        }
        let mins = self.minutes_left(jiff::Timestamp::now().as_second()).unwrap_or(10);
        Some(t_args(cx, "k1.pair.hint", &[("min", mins.to_string())]))
    }
    fn rows(&self, cx: &App) -> Vec<SheetRow> {
        if self.tab == "noapp" || self.needs_enable() || self.enabled.is_none() || self.paired {
            return Vec::new();
        }
        let mut rows = self.role_rows(cx);
        rows.extend(self.relay_rows(cx));
        rows
    }
    fn foot(&self, _: &[String], _: &str, cx: &App) -> Vec<SheetAct> {
        if self.tab == "noapp" {
            return vec![SheetAct::new("close", t(cx, "k1.done"), ButtonKind::Primary)];
        }
        if self.needs_enable() {
            return vec![SheetAct::new("close", t(cx, "w9.cancel"), ButtonKind::Secondary), SheetAct::new("enable", t(cx, "k1.pair.enable"), ButtonKind::Primary)];
        }
        vec![
            SheetAct::new("copy", t(cx, "k1.pair.copy"), ButtonKind::Ghost).icon(Icon::Copy).enabled(self.qr().is_some()),
            SheetAct::new("retry", t(cx, "remote.qr.new"), ButtonKind::Ghost).icon(Icon::Refresh),
            SheetAct::new("cancel", t(cx, if self.paired { "k1.done" } else { "remote.qr.stop" }), ButtonKind::Primary),
        ]
    }
    fn act(&mut self, act: &str, row: Option<&str>, _: &[String], _: &str, cx: &App) -> Step {
        let cancel = Step::Call { channel: CANCEL, args: Vec::new() };
        match act {
            "enable" => Step::Call { channel: ENABLE, args: vec![json!(true)] },
            "role" => match row.and_then(|r| r.strip_prefix("role:")).and_then(|r| ROLES.iter().find(|(id, _, _)| *id == r)) {
                Some((id, _, _)) => {
                    self.role = id;
                    self.fresh_code()
                }
                None => Step::Nothing,
            },
            "copy" => match self.qr() {
                Some(code) => {
                    cx.write_to_clipboard(ClipboardItem::new_string(code));
                    Step::Note(t(cx, "k1.pair.copied"))
                }
                None => Step::Nothing,
            },
            "relay" => confirm(t(cx, "k1.pair.awayAskTitle"), t(cx, "k1.pair.awayAskBody"), t(cx, "k1.pair.awayTurnOn"), t(cx, "w9.cancel"), Step::Call { channel: QUICK, args: vec![Value::Null] }),
            "acct" => match row.and_then(|r| r.strip_prefix("acct:")) {
                Some(id) => {
                    self.accounts.clear();
                    self.deploying = true;
                    Step::Call { channel: QUICK, args: vec![json!(id)] }
                }
                None => Step::Nothing,
            },
            "retry" => self.fresh_code(),
            "cancel" => Step::Seq(vec![cancel, Step::Close]),
            "close" if self.tab == "noapp" && self.apk.is_some() => Step::Seq(vec![Step::Call { channel: INSTALL, args: install_op("stop") }, Step::Close]),
            "close" => Step::Close,
            _ => Step::Nothing,
        }
    }
    fn replied(&mut self, act: &str, r: &Reply, cx: &App) -> Step {
        match act {
            "enable" if r.is_ok() => {
                self.enabled = None;
                Step::Reload
            }
            "relay" if r.is_ok() && !self.deploying => {
                let list = r.as_ref().map(accounts).unwrap_or_default();
                match list.as_slice() {
                    [one] => {
                        self.deploying = true;
                        Step::Call { channel: QUICK, args: vec![json!(one.id)] }
                    }
                    [] => self.fresh_code(),
                    _ => {
                        self.accounts = list;
                        Step::Nothing
                    }
                }
            }
            "relay" | "acct" if r.is_ok() => {
                self.deploying = false;
                let next = self.fresh_code();
                Step::Seq(vec![Step::Note(t(cx, "k1.pair.awayDone")), next])
            }
            "enable" | "relay" | "acct" => {
                self.deploying = false;
                Step::Note(note_of(r, SharedString::default(), cx))
            }
            _ => Step::Nothing,
        }
    }
    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        if self.needs_enable() {
            return (t(cx, "k1.pair.enableTitle"), t(cx, "k1.pair.enableBody"));
        }
        if self.paired && self.tab == "have" {
            return (t(cx, "remote.qr.paired"), t(cx, "k1.pair.pairedHint"));
        }
        let body = if self.tab == "noapp" { "k1.pair.apkHint" } else if self.qr().is_some() { "remote.qr.waiting" } else { "remote.qr.emptyBody" };
        (t(cx, "k1.pair.title"), t(cx, body))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sheet_reads_status_first_then_asks_for_a_code_with_the_role() {
        let mut s = PhonePairSheet::default();
        assert_eq!(s.role, "full");
        assert_eq!(s.load().map(|l| l.0), Some(STATUS));
        assert!(s.parse(&json!({ "enabled": true })));
        let (ch, args) = s.load().unwrap();
        assert_eq!((ch, args), (START, vec![json!({ "role": "full" })]));
        s.parse(&json!({ "qr": "ORRERY1:abc", "exp": 1000, "relay": true, "lan": 4320, "via": "qr" }));
        assert_eq!(s.qr().as_deref(), Some("ORRERY1:abc"));
        assert!(s.relay);
        assert_eq!(s.minutes_left(1000 - 590), Some(10));
        assert!(s.load().is_none());
        assert!(!s.parse(&Value::Null));
        assert_eq!(s.qr().as_deref(), Some("ORRERY1:abc"));
        let mut bad = PhonePairSheet { enabled: Some(true), ..PhonePairSheet::default() };
        bad.parse(&json!({}));
        assert!(bad.failed && bad.qr().is_none());
    }

    #[gpui::test]
    fn the_core_status_after_pairing_ends_the_wait(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            crate::ui::i18n::set_locale(ui_base::i18n::Locale::En, cx);
            let ev = |ended: Value| ChannelEvent { name: "ccm:remote-changed".into(), payload: json!({ "enabled": true, "pairing": null, "pairEnded": ended, "devices": [] }) };
            let mut s = PhonePairSheet { enabled: Some(true), ..PhonePairSheet::default() };
            assert!(matches!(s.event(&ev(json!("paired")), cx), Step::Nothing), "the result of an older code");
            s.parse(&json!({ "qr": "ORRERY1:abc", "exp": 1000 }));
            assert!(matches!(s.event(&ev(Value::Null), cx), Step::Nothing));
            s.event(&ev(json!("paired")), cx);
            assert!(s.hint(cx).is_none(), "the empty state already says it");
            assert!(s.paired && s.qr().is_none() && s.rows(cx).is_empty());
            assert_eq!(s.empty(cx).0.as_ref(), "Phone paired");
            s.act("retry", None, &[], "", cx);
            assert!(!s.paired);
        });
    }

    #[gpui::test]
    fn remote_off_waits_for_one_click_inside_the_sheet(cx: &mut gpui::TestAppContext) {
        let mut s = PhonePairSheet::default();
        assert!(!s.parse(&json!({ "enabled": false })));
        assert!(s.needs_enable() && s.load().is_none() && s.qr().is_none());
        assert_eq!(cx.update(|cx| s.replied("enable", &Ok(json!({ "enabled": true })), cx)), Step::Reload);
        assert_eq!(s.load().map(|l| l.0), Some(STATUS));
    }

    #[test]
    fn the_no_app_tab_shows_the_download_link_as_the_code() {
        let mut s = PhonePairSheet { enabled: Some(true), qr: Some("ORRERY1:x".into()), ..PhonePairSheet::default() };
        s.set_tab("noapp");
        assert_eq!(s.load(), Some((INSTALL, install_op("start"))));
        s.parse(&json!({ "page": "/apk", "port": 4321, "addresses": ["192.168.1.5"] }));
        assert_eq!(s.qr().as_deref(), Some("http://192.168.1.5:4321/apk"));
        s.set_tab("have");
        assert_eq!(s.qr().as_deref(), Some("ORRERY1:x"));
        let mut none = PhonePairSheet::default();
        none.set_tab("noapp");
        none.parse(&json!({}));
        assert!(none.apk_failed && none.load().is_none());
    }

    #[gpui::test]
    fn picking_a_role_asks_for_a_new_code_with_that_role(cx: &mut gpui::TestAppContext) {
        let mut s = PhonePairSheet { enabled: Some(true), qr: Some("ORRERY1:x".into()), ..PhonePairSheet::default() };
        cx.update(|cx| s.act("role", Some("role:chat"), &[], "", cx));
        assert_eq!(s.role, "chat");
        assert_eq!(s.load(), Some((START, vec![json!({ "role": "chat" })])));
        cx.update(|cx| s.act("role", Some("role:root"), &[], "", cx));
        assert_eq!(s.role, "chat");
    }
}
