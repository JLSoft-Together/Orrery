use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{ButtonKind, SheetAct, SheetModel, SheetRow, Step};
use crate::vm::channels::{ChannelEvent, Reply, bool_of, num_of, str_of};
use gpui::{App, SharedString};
use serde_json::{Value, json};

#[derive(Default)]
pub struct PhonePairSheet {
    pub qr: Option<String>,
    pub exp: Option<i64>,
    pub via: String,
    pub failed: bool,
    pub paired: bool,
}

impl PhonePairSheet {
    pub fn minutes_left(&self, now_secs: i64) -> Option<i64> {
        self.exp.map(|e| ((e - now_secs).max(0) + 59) / 60)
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
        t(cx, "remote.qr.title")
    }
    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        self.qr.is_none().then(|| ("ccm:remote-pair-start", vec![json!({})]))
    }
    fn parse(&mut self, v: &Value) -> bool {
        self.qr = str_of(v, "qr").map(str::to_owned);
        self.exp = num_of(v, "exp").map(|e| e as i64);
        self.via = str_of(v, "via").unwrap_or("qr").to_owned();
        self.failed = self.qr.is_none();
        false
    }
    fn qr(&self) -> Option<String> {
        self.qr.clone().filter(|_| !self.paired)
    }
    fn events(&self) -> &'static [&'static str] {
        &["ccm:remote-changed"]
    }
    fn event(&mut self, ev: &ChannelEvent, cx: &App) -> Step {
        if bool_of(&ev.payload, "paired") || str_of(&ev.payload, "event") == Some("paired") {
            self.paired = true;
            return Step::Note(t(cx, "remote.qr.paired"));
        }
        Step::Nothing
    }
    fn hint(&self, cx: &App) -> Option<SharedString> {
        if self.failed {
            return Some(t(cx, "remote.qr.failed"));
        }
        let mins = self.minutes_left(jiff::Timestamp::now().as_second()).unwrap_or(10);
        Some(t_args(cx, "remote.qr.hint", &[("min", mins.to_string())]))
    }
    fn rows(&self, _: &App) -> Vec<SheetRow> {
        Vec::new()
    }
    fn foot(&self, _: &[String], _: &str, cx: &App) -> Vec<SheetAct> {
        vec![SheetAct::new("retry", t(cx, "remote.qr.new"), ButtonKind::Ghost).icon(Icon::Refresh), SheetAct::new("cancel", t(cx, "remote.qr.stop"), ButtonKind::Primary)]
    }
    fn act(&mut self, act: &str, _: Option<&str>, _: &[String], _: &str, _: &App) -> Step {
        let cancel = Step::Call { channel: "ccm:remote-pair-cancel", args: Vec::new() };
        match act {
            "retry" => {
                self.qr = None;
                self.paired = false;
                Step::Seq(vec![cancel, Step::Reload])
            }
            "cancel" => Step::Seq(vec![cancel, Step::Close]),
            _ => Step::Nothing,
        }
    }
    fn replied(&mut self, _: &str, _: &Reply, _: &App) -> Step {
        Step::Nothing
    }
    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        let body = if self.qr().is_some() { "remote.qr.waiting" } else { "remote.qr.emptyBody" };
        (t(cx, "remote.qr.title"), t(cx, body))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pair_reply_gives_qr_and_expiry() {
        let mut s = PhonePairSheet::default();
        assert_eq!(s.load().map(|l| l.0), Some("ccm:remote-pair-start"));
        s.parse(&json!({ "qr": "ORRERY1:abc", "exp": 1000, "relay": true, "lan": 4320, "via": "qr" }));
        assert_eq!(s.qr().as_deref(), Some("ORRERY1:abc"));
        assert_eq!(s.minutes_left(1000 - 590), Some(10));
        assert!(s.load().is_none());
        let mut bad = PhonePairSheet::default();
        bad.parse(&Value::Null);
        assert!(bad.failed && bad.qr().is_none());
    }
}
