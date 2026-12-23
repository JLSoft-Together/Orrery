use crate::ui::i18n::t;
use crate::ui::kit::{InputEvent, TextInput};
use crate::vm::channels::{self, ChannelEvent, Load};
use crate::vm::devices::{self as dv, AvdInfo, AvdMode, DevSnapshot, Selection};
use crate::vm::devices_merge::{DeviceRow, MergeInput, merge_devices};
use gpui::{AppContext, Context, Entity, Subscription};
use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceTool {
    Capture,
    UiTest,
    Perf,
    Files,
    AppData,
    Qr,
}

impl DeviceTool {
    pub const ROW: [DeviceTool; 5] = [DeviceTool::Capture, DeviceTool::UiTest, DeviceTool::Perf, DeviceTool::Files, DeviceTool::AppData];

    pub fn key(self) -> &'static str {
        match self {
            DeviceTool::Capture => "devices.capture.button",
            DeviceTool::UiTest => "devices.uitest.button",
            DeviceTool::Perf => "devices.perf.button",
            DeviceTool::Files => "devices.files.button",
            DeviceTool::AppData => "devices.appdata.button",
            DeviceTool::Qr => "devices.qr.button",
        }
    }

    pub fn icon(self) -> crate::ui::icons::Icon {
        match self {
            DeviceTool::Capture => crate::ui::icons::Icon::Device,
            DeviceTool::UiTest => crate::ui::icons::Icon::Theme,
            DeviceTool::Perf => crate::ui::icons::Icon::Chart,
            DeviceTool::Files => crate::ui::icons::Icon::Folder,
            DeviceTool::AppData => crate::ui::icons::Icon::FileData,
            DeviceTool::Qr => crate::ui::icons::Icon::Link,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum DevicesEvent {
    Open(DeviceTool, String, String),
}

impl gpui::EventEmitter<DevicesEvent> for DevicesView {}

pub struct DevicesView {
    pub(super) snap: Load<DevSnapshot>,
    pub(super) avds: Load<Result<Vec<AvdInfo>, String>>,
    pub(super) selection: Selection,
    pub(super) connect_open: bool,
    pub(super) address: Entity<TextInput>,
    pub(super) code: Entity<TextInput>,
    pub(super) note: Option<String>,
    pub(super) busy: Option<String>,
    pub(super) install: Option<super::install::InstallFlow>,
    pub(super) conn: super::connect::ConnectState,
    pub(super) rename: Entity<TextInput>,
    _subs: Vec<Subscription>,
}

fn arr(v: Value) -> Vec<Value> {
    v.as_array().cloned().unwrap_or_default()
}

impl DevicesView {
    pub fn new(cx: &mut Context<Self>) -> DevicesView {
        let address = cx.new(|cx| TextInput::new(t(cx, "devices.address"), None, cx).named("dev-address"));
        let code = cx.new(|cx| TextInput::new(t(cx, "devices.code"), None, cx).named("dev-code"));
        let rename = cx.new(|cx| TextInput::new(t(cx, "devices.conn.aliasField"), None, cx).named("dev-alias"));
        let mut subs = vec![cx.subscribe(&address, |_, _, _: &InputEvent, cx| cx.notify()), cx.subscribe(&code, |_, _, _: &InputEvent, cx| cx.notify())];
        subs.push(cx.subscribe(&rename, |_, _, _: &InputEvent, cx| cx.notify()));
        subs.push(cx.on_release(|this, cx| this.release(cx)));
        if let Some(bus) = channels::bus(cx) {
            subs.push(cx.subscribe(&bus, |this, _, ev: &ChannelEvent, cx| this.on_event(ev, cx)));
        }
        let mut v = DevicesView { snap: Load::Idle, avds: Load::Idle, selection: Selection::default(), connect_open: false, address, code, note: None, busy: None, install: None, conn: Default::default(), rename, _subs: subs };
        v.set_shown(true, cx);
        v.reload(cx);
        v
    }

    pub fn rows(&self) -> Vec<DeviceRow> {
        let snap = self.snap.ready().cloned().unwrap_or_default();
        let avds = self.avds.ready().and_then(|r| r.as_ref().ok()).cloned().unwrap_or_default();
        merge_devices(&MergeInput { adb: snap.devices, avds, ..Default::default() }).rows
    }

    pub fn reload(&mut self, cx: &mut Context<Self>) {
        if !matches!(self.snap, Load::Ready(_)) {
            self.snap = Load::Loading;
        }
        channels::request(cx, "ccm:dev-snapshot", Vec::new(), |this, r, cx| {
            this.snap = Load::from_reply(r, dv::parse_snapshot);
            cx.notify();
        });
        channels::request(cx, "ccm:avd-list", Vec::new(), |this, r, cx| {
            this.avds = Load::from_reply(r, dv::parse_avd_list);
            cx.notify();
        });
        cx.notify();
    }

    pub fn toggle(&mut self, key: &str, cx: &mut Context<Self>) {
        self.selection.toggle(key);
        cx.notify();
    }

    pub fn select_all(&mut self, cx: &mut Context<Self>) {
        let keys: Vec<String> = self.rows().into_iter().map(|r| r.key).collect();
        if self.selection.all_selected(keys.len()) {
            self.selection.select_none();
        } else {
            self.selection.select_all(keys.iter().map(String::as_str));
        }
        cx.notify();
    }

    fn run(&mut self, channel: &'static str, args: Vec<Value>, label: String, cx: &mut Context<Self>) {
        self.busy = Some(label);
        self.note = None;
        channels::request(cx, channel, args, |this, r, cx| {
            this.busy = None;
            this.note = Some(match r {
                Ok(v) => {
                    let res = dv::parse_dev_result(&v);
                    if res.ok { t(cx, "devices.ok").to_string() } else { super::connect::conn_message(&res, cx) }
                }
                Err(e) => e.detail(),
            });
            this.reload(cx);
        });
        cx.notify();
    }

    pub fn screen_on(&mut self, serial: &str, cx: &mut Context<Self>) {
        self.busy = Some(serial.to_owned());
        self.note = None;
        channels::request(cx, "ccm:dev-screen", vec![Value::from(serial), Value::from(true)], |this, r, cx| {
            this.busy = None;
            let ok = r.is_ok_and(|v| dv::parse_dev_result(&v).ok);
            this.note = (!ok).then(|| t(cx, "devices.screenOnFailed").to_string());
            this.reload(cx);
        });
        cx.notify();
    }

    pub fn start_avd(&mut self, name: &str, mode: AvdMode, cx: &mut Context<Self>) {
        if self.busy.is_some() {
            return;
        }
        self.run("ccm:avd-start", arr(dv::avd_start_args(name, mode)), name.to_owned(), cx);
    }

    pub fn stop_avd(&mut self, name: &str, cx: &mut Context<Self>) {
        self.run("ccm:avd-stop", arr(dv::avd_stop_args(name)), name.to_owned(), cx);
    }

    pub fn can_pair(&self, cx: &gpui::App) -> bool {
        !self.address.read(cx).text().trim().is_empty() && dv::valid_pair_code(self.code.read(cx).text().trim())
    }

    pub fn pair(&mut self, cx: &mut Context<Self>) {
        let addr = self.address.read(cx).text().trim().to_owned();
        let code = self.code.read(cx).text().trim().to_owned();
        if addr.is_empty() {
            return;
        }
        if code.is_empty() {
            self.run("ccm:dev-connect", arr(dv::dev_connect_args(&addr)), addr.clone(), cx);
        } else if dv::valid_pair_code(&code) {
            self.run("ccm:dev-pair", arr(dv::dev_pair_args(&addr, &code)), addr.clone(), cx);
        } else {
            self.note = Some(t(cx, "devices.badCode").to_string());
            cx.notify();
        }
    }

    fn on_event(&mut self, ev: &ChannelEvent, cx: &mut Context<Self>) {
        if ev.name != "ccm:dev-event" {
            return;
        }
        if let (Some(list), Load::Ready(s)) = (dv::parse_dev_event(&ev.payload), &mut self.snap) {
            s.devices = list;
            let live: Vec<String> = self.rows().into_iter().map(|r| r.key).collect();
            self.selection.retain_live(live.iter().map(String::as_str));
            cx.notify();
        }
    }
}
