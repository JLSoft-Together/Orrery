use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeSet, HashSet};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AdbDevice {
    pub id: String,
    pub state: String,
    pub transport: String,
    pub model: Option<String>,
    pub product: Option<String>,
    pub device: Option<String>,
    pub transport_id: Option<String>,
    pub alias: Option<String>,
    pub name: String,
    pub online: bool,
    pub last_seen: Option<f64>,
    pub screen_off: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AvdInfo {
    pub name: String,
    pub display_name: String,
    pub api: Option<i32>,
    pub abi: Option<String>,
    pub device: Option<String>,
    pub tag: Option<String>,
    pub serial: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RemoteDevice {
    pub device_id: String,
    pub name: String,
    pub state: String,
    pub model: Option<String>,
    pub os: Option<String>,
    pub adb_serial_hash: Option<String>,
    pub revoking: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DevSnapshot {
    pub adb: Option<String>,
    pub devices: Vec<AdbDevice>,
    pub auto_connect: bool,
    pub agent_input: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DevResult {
    pub ok: bool,
    pub detail: Option<String>,
    pub error: Option<String>,
    pub reason: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AvdMode {
    Normal,
    Cold,
    Wipe,
}

impl AvdMode {
    pub fn as_str(self) -> &'static str {
        match self {
            AvdMode::Normal => "normal",
            AvdMode::Cold => "cold",
            AvdMode::Wipe => "wipe",
        }
    }
}

fn parse<T: Default + for<'de> Deserialize<'de>>(v: &Value) -> T {
    serde_json::from_value(v.clone()).unwrap_or_default()
}

pub fn parse_snapshot(v: &Value) -> DevSnapshot {
    let devices = v.get("devices").and_then(Value::as_array).map(|a| a.iter().filter(|d| d.is_object()).map(parse).collect()).unwrap_or_default();
    DevSnapshot { adb: v.get("adb").and_then(Value::as_str).map(str::to_owned), devices, auto_connect: v.get("autoConnect") == Some(&Value::Bool(true)), agent_input: v.get("agentInput").and_then(Value::as_bool) }
}

pub fn parse_dev_event(v: &Value) -> Option<Vec<AdbDevice>> {
    (v.get("type")?.as_str()? == "devices").then(|| parse_snapshot(v).devices)
}

pub fn parse_avd_list(v: &Value) -> Result<Vec<AvdInfo>, String> {
    if v.get("ok") != Some(&Value::Bool(true)) {
        return Err(v.get("error").and_then(Value::as_str).unwrap_or("failed").to_owned());
    }
    Ok(v.get("avds").and_then(Value::as_array).map(|a| a.iter().filter(|x| x.get("name").is_some_and(Value::is_string)).map(parse).collect()).unwrap_or_default())
}

pub fn parse_dev_result(v: &Value) -> DevResult {
    parse(v)
}

pub fn avd_start_args(name: &str, mode: AvdMode) -> Value {
    json!([name, mode.as_str()])
}

pub fn avd_stop_args(name: &str) -> Value {
    json!([name])
}

pub fn dev_connect_args(address: &str) -> Value {
    json!([address])
}

pub fn dev_pair_args(address: &str, code: &str) -> Value {
    json!([address, code])
}

pub fn dev_ids_args(ids: &[String]) -> Value {
    json!([ids])
}

pub fn dev_alias_args(id: &str, alias: &str) -> Value {
    json!([id, alias])
}

pub fn valid_pair_code(code: &str) -> bool {
    code.len() == 6 && code.bytes().all(|b| b.is_ascii_digit())
}

pub fn emulator_key(devices: &[AdbDevice]) -> String {
    let mut ids: Vec<&str> = devices.iter().filter(|d| d.online && d.transport == "emulator").map(|d| d.id.as_str()).collect();
    ids.sort_unstable();
    ids.join(",")
}

pub fn avd_details(a: &AvdInfo, api_label: impl Fn(i32) -> String) -> String {
    let parts = [a.api.map(api_label), a.abi.clone(), a.device.clone()];
    parts.into_iter().flatten().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AvdRowState {
    Running,
    Starting,
    Stopped,
}

pub fn avd_state(a: &AvdInfo, starting: &HashSet<String>) -> AvdRowState {
    if a.serial.is_some() {
        AvdRowState::Running
    } else if starting.contains(&a.name) {
        AvdRowState::Starting
    } else {
        AvdRowState::Stopped
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MergeChoices {
    pub merged: Vec<String>,
    pub split: Vec<String>,
}

pub fn pair_key(remote_id: &str, adb_id: &str) -> String {
    format!("{remote_id}|{adb_id}")
}

pub fn choose(c: &MergeChoices, key: &str, merge: bool) -> MergeChoices {
    let (same_src, other_src) = if merge { (&c.merged, &c.split) } else { (&c.split, &c.merged) };
    let other: Vec<String> = other_src.iter().filter(|k| *k != key).cloned().collect();
    let mut same: Vec<String> = same_src.iter().filter(|k| *k != key).cloned().collect();
    same.push(key.to_owned());
    let skip = same.len().saturating_sub(200);
    let same = same.split_off(skip);
    if merge { MergeChoices { merged: same, split: other } } else { MergeChoices { merged: other, split: same } }
}

pub fn forget_choice(c: &MergeChoices, key: &str) -> MergeChoices {
    MergeChoices { merged: c.merged.iter().filter(|k| *k != key).cloned().collect(), split: c.split.iter().filter(|k| *k != key).cloned().collect() }
}

pub fn parse_choices(raw: &str) -> MergeChoices {
    let v: Value = serde_json::from_str(raw).unwrap_or_default();
    let list =
        |k: &str| -> Vec<String> { v.get(k).and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).take(200).map(str::to_owned).collect()).unwrap_or_default() };
    MergeChoices { merged: list("merged"), split: list("split") }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Selection(pub BTreeSet<String>);

impl Selection {
    pub fn select_all<'a>(&mut self, keys: impl IntoIterator<Item = &'a str>) {
        self.0 = keys.into_iter().map(str::to_owned).collect();
    }

    pub fn select_none(&mut self) {
        self.0.clear();
    }

    pub fn toggle(&mut self, key: &str) {
        if !self.0.remove(key) {
            self.0.insert(key.to_owned());
        }
    }

    pub fn contains(&self, key: &str) -> bool {
        self.0.contains(key)
    }

    pub fn retain_live<'a>(&mut self, keys: impl IntoIterator<Item = &'a str>) {
        let live: HashSet<&str> = keys.into_iter().collect();
        self.0.retain(|k| live.contains(k.as_str()));
    }

    pub fn all_selected(&self, total: usize) -> bool {
        total > 0 && self.0.len() == total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dev(id: &str, transport: &str, online: bool) -> AdbDevice {
        AdbDevice { id: id.into(), state: "ready".into(), transport: transport.into(), name: id.into(), online, ..Default::default() }
    }

    fn avd(serial: Option<&str>) -> AvdInfo {
        AvdInfo {
            name: "P".into(),
            display_name: "P".into(),
            api: Some(34),
            abi: Some("x86_64".into()),
            device: Some("pixel_7".into()),
            serial: serial.map(str::to_owned),
            ..Default::default()
        }
    }

    #[test]
    fn keys_only_online_emulators_order_independent() {
        let list = [dev("emulator-5556", "emulator", true), dev("R5CT", "usb", true), dev("emulator-5554", "emulator", true), dev("emulator-5558", "emulator", false)];
        assert_eq!(emulator_key(&list), "emulator-5554,emulator-5556");
        assert_eq!(emulator_key(&[]), "");
    }

    #[test]
    fn joins_known_details_and_derives_state() {
        assert_eq!(avd_details(&avd(None), |n| format!("API {n}")), "API 34, x86_64, pixel_7");
        let a = AvdInfo { api: None, device: None, ..avd(None) };
        assert_eq!(avd_details(&a, |n| format!("API {n}")), "x86_64");
        let starting = HashSet::from(["P".to_owned()]);
        assert_eq!(avd_state(&avd(Some("emulator-5554")), &starting), AvdRowState::Running);
        assert_eq!(avd_state(&avd(None), &starting), AvdRowState::Starting);
        assert_eq!(avd_state(&avd(None), &HashSet::new()), AvdRowState::Stopped);
    }

    #[test]
    fn parses_snapshot_tolerantly() {
        let s = parse_snapshot(
            &json!({ "adb": "/sdk/adb", "autoConnect": true, "devices": [{ "id": "R58M", "state": "ready", "transport": "usb", "model": "SM_A336E", "name": "SM_A336E", "online": true, "lastSeen": null, "future": 1 }, 5] }),
        );
        assert_eq!((s.adb.as_deref(), s.auto_connect, s.devices.len()), (Some("/sdk/adb"), true, 1));
        assert_eq!(s.devices[0].model.as_deref(), Some("SM_A336E"));
        assert_eq!(parse_snapshot(&json!(null)), DevSnapshot::default());
        assert_eq!(parse_dev_event(&json!({ "type": "devices", "devices": [{ "id": "a" }] })).unwrap().len(), 1);
        assert!(parse_dev_event(&json!({ "type": "other" })).is_none());
    }

    #[test]
    fn parses_avd_list_and_results() {
        let ok = parse_avd_list(&json!({ "ok": true, "avds": [{ "name": "P", "displayName": "Pixel", "api": 34, "serial": null }, { "x": 1 }] })).unwrap();
        assert_eq!((ok.len(), ok[0].api, ok[0].display_name.as_str()), (1, Some(34), "Pixel"));
        assert_eq!(parse_avd_list(&json!({ "ok": false, "error": "no-sdk" })), Err("no-sdk".into()));
        assert_eq!(parse_avd_list(&json!(null)), Err("failed".into()));
        let r = parse_dev_result(&json!({ "ok": false, "error": "boom", "reason": "invalid" }));
        assert_eq!((r.ok, r.error.as_deref(), r.reason.as_deref()), (false, Some("boom"), Some("invalid")));
    }

    #[test]
    fn builds_args() {
        assert_eq!(avd_start_args("Pixel_7", AvdMode::Cold), json!(["Pixel_7", "cold"]));
        assert_eq!(avd_start_args("Pixel_7", AvdMode::Wipe), json!(["Pixel_7", "wipe"]));
        assert_eq!(avd_start_args("Pixel_7", AvdMode::Normal), json!(["Pixel_7", "normal"]));
        assert_eq!(avd_stop_args("Pixel_7"), json!(["Pixel_7"]));
        assert_eq!(dev_pair_args("192.168.1.5:37000", "123456"), json!(["192.168.1.5:37000", "123456"]));
        assert_eq!(dev_connect_args("192.168.1.5:5555"), json!(["192.168.1.5:5555"]));
        assert_eq!(dev_ids_args(&["a".into(), "b".into()]), json!([["a", "b"]]));
        assert!(valid_pair_code("012345"));
        assert!(!valid_pair_code("12345a"));
        assert!(!valid_pair_code("1234567"));
    }

    #[test]
    fn selection_helpers() {
        let mut s = Selection::default();
        s.select_all(["a", "b", "c"]);
        assert!(s.all_selected(3));
        s.toggle("b");
        assert!(!s.contains("b"));
        s.toggle("b");
        assert!(s.contains("b"));
        s.retain_live(["a", "z"]);
        assert_eq!(s.0.len(), 1);
        s.select_none();
        assert!(s.0.is_empty() && !s.all_selected(0));
    }
}
