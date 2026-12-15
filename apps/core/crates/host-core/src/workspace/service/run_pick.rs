use serde_json::Value;

use super::run::{dir_key, RunCache};

pub const SELECTED_KEY: &str = "ccm.run.selected";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Selection {
    pub config: Option<String>,
    pub device: Option<String>,
}

pub fn selection(raw: Option<&str>, root: &str) -> Selection {
    let Some(Value::Object(map)) = raw.and_then(|r| serde_json::from_str::<Value>(r).ok()) else { return Selection::default() };
    let Some(v) = map.get(&dir_key(root)).filter(|v| v.is_object()) else { return Selection::default() };
    let s = |k: &str| v.get(k).and_then(Value::as_str).map(str::to_owned);
    Selection { config: s("config"), device: s("device") }
}

pub fn str_of<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}

pub fn selected_config<'a>(configs: &'a [Value], sel: &Selection) -> Option<&'a Value> {
    configs.iter().find(|c| sel.config.as_deref() == Some(str_of(c, "id"))).or_else(|| configs.first())
}

const PLATFORMS: [(&str, &str); 7] = [("android", "android"), ("ios", "ios"), ("web", "web"), ("windows", "windows"), ("darwin", "macos"), ("macos", "macos"), ("linux", "linux")];

pub fn fits_platforms(device: &Value, platforms: &[Value]) -> bool {
    if platforms.is_empty() {
        return true;
    }
    let p = str_of(device, "platform");
    match PLATFORMS.iter().find(|(pre, _)| p.starts_with(pre)) {
        None => true,
        Some((_, name)) => platforms.iter().any(|x| x.as_str() == Some(name)),
    }
}

pub fn devices_for(cache: &RunCache, devices: &[Value], cfg: Option<&Value>) -> Vec<Value> {
    let Some(cfg) = cfg else { return Vec::new() };
    match str_of(cfg, "type") {
        "custom" => Vec::new(),
        "android" => {
            let list: Vec<&Value> = devices.iter().filter(|d| str_of(d, "platform").starts_with("android")).collect();
            let adb: Vec<&str> = list.iter().filter(|d| str_of(d, "source") == "adb").map(|d| str_of(d, "id")).collect();
            list.into_iter().filter(|d| str_of(d, "source") == "adb" || !adb.contains(&str_of(d, "id"))).cloned().collect()
        }
        kind => {
            let flutter: Vec<&Value> = devices.iter().filter(|d| str_of(d, "source") == "flutter").collect();
            let list: Vec<&Value> = if flutter.is_empty() { devices.iter().collect() } else { flutter };
            let project = if kind == "flutter" { cache.project_at(str_of(cfg, "cwd")) } else { None };
            match project.filter(|p| str_of(p, "kind") == "flutter") {
                Some(p) => {
                    let platforms = p.get("platforms").and_then(Value::as_array).cloned().unwrap_or_default();
                    list.into_iter().filter(|d| fits_platforms(d, &platforms)).cloned().collect()
                }
                None => list.into_iter().cloned().collect(),
            }
        }
    }
}

pub fn selected_device(list: &[Value], sel: &Selection) -> Option<Value> {
    let saved = list.iter().find(|d| sel.device.as_deref() == Some(str_of(d, "id")));
    if let Some(s) = saved.filter(|d| str_of(d, "state") == "ready") {
        return Some(s.clone());
    }
    list.iter().find(|d| str_of(d, "state") == "ready").or(saved).cloned()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DevicePick {
    None,
    Id(String),
    Refused,
}

impl DevicePick {
    pub fn id(&self) -> Option<&str> {
        match self {
            DevicePick::Id(s) => Some(s),
            _ => None,
        }
    }
}

pub fn device_for(list: &[Value], cfg: &Value, asked: Option<&str>, sel: &Selection) -> DevicePick {
    if str_of(cfg, "type") == "custom" {
        return DevicePick::None;
    }
    let pinned = cfg.get("device").and_then(Value::as_str);
    if pinned != Some("selected") {
        if asked.is_some() && asked != pinned {
            return DevicePick::Refused;
        }
        return pinned.map_or(DevicePick::None, |p| DevicePick::Id(p.to_owned()));
    }
    if let Some(a) = asked {
        return if list.iter().any(|d| str_of(d, "id") == a) { DevicePick::Id(a.to_owned()) } else { DevicePick::Refused };
    }
    selected_device(list, sel).map_or(DevicePick::None, |d| DevicePick::Id(str_of(&d, "id").to_owned()))
}
