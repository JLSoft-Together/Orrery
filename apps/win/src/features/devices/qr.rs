use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{ButtonKind, SheetAct, SheetModel, SheetRow, Step};
use crate::vm::channels::{ChannelEvent, Reply, bool_of, str_of};
use gpui::{App, SharedString};
use serde_json::{Value, json};

#[derive(Default)]
pub struct DevQrSheet {
    pub id: Option<String>,
    pub payload: Option<String>,
    pub error: Option<String>,
    pub paired: bool,
}

impl SheetModel for DevQrSheet {
    fn id(&self) -> &'static str {
        "devqr"
    }
    fn icon(&self) -> Icon {
        Icon::Device
    }
    fn title(&self, cx: &App) -> SharedString {
        t(cx, "devices.qr.title")
    }
    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        self.payload.is_none().then(|| ("ccm:dev-qr-start", Vec::new()))
    }
    fn parse(&mut self, v: &Value) -> bool {
        self.id = str_of(v, "id").map(str::to_owned);
        self.payload = str_of(v, "payload").map(str::to_owned);
        self.error = self.payload.is_none().then(|| str_of(v, "error").unwrap_or("failed").to_owned());
        false
    }
    fn qr(&self) -> Option<String> {
        self.payload.clone().filter(|_| !self.paired)
    }
    fn events(&self) -> &'static [&'static str] {
        &["ccm:dev-event"]
    }
    fn event(&mut self, ev: &ChannelEvent, cx: &App) -> Step {
        let kind = str_of(&ev.payload, "type").or(str_of(&ev.payload, "kind")).unwrap_or("");
        if kind.contains("qr") && (bool_of(&ev.payload, "ok") || str_of(&ev.payload, "state") == Some("paired")) {
            self.paired = true;
            return Step::Note(t(cx, "devices.qr.paired"));
        }
        Step::Nothing
    }
    fn hint(&self, cx: &App) -> Option<SharedString> {
        Some(match &self.error {
            Some(e) => t_args(cx, "devices.toolFailed", &[("error", e.clone())]),
            None => t(cx, "devices.qr.hint"),
        })
    }
    fn rows(&self, _: &App) -> Vec<SheetRow> {
        Vec::new()
    }
    fn foot(&self, _: &[String], _: &str, cx: &App) -> Vec<SheetAct> {
        vec![SheetAct::new("retry", t(cx, "devices.qr.retry"), ButtonKind::Ghost), SheetAct::new("cancel", t(cx, "set.cancel"), ButtonKind::Primary)]
    }
    fn act(&mut self, act: &str, _: Option<&str>, _: &[String], _: &str, _: &App) -> Step {
        let cancel = self.id.clone().map(|id| Step::Call { channel: "ccm:dev-qr-cancel", args: vec![json!(id)] });
        match act {
            "retry" => {
                self.payload = None;
                self.paired = false;
                Step::Seq(cancel.into_iter().chain([Step::Reload]).collect())
            }
            "cancel" => Step::Seq(cancel.into_iter().chain([Step::Close]).collect()),
            _ => Step::Nothing,
        }
    }
    fn replied(&mut self, _: &str, _: &Reply, _: &App) -> Step {
        Step::Nothing
    }
    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        (t(cx, "devices.qr.title"), t(cx, "devices.qr.hint"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qr_sheet_reads_payload() {
        let mut q = DevQrSheet::default();
        assert_eq!(q.load().map(|l| l.0), Some("ccm:dev-qr-start"));
        q.parse(&json!({ "id": "q1", "payload": "WIFI:T:ADB;S:x;P:y;;" }));
        assert_eq!(q.qr().as_deref(), Some("WIFI:T:ADB;S:x;P:y;;"));
        assert!(q.load().is_none());
    }
}
