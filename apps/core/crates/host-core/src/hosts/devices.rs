use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use core_desk::capture::files::{is_inside, join, CAPTURE_FILE, REC_SUB};
use core_desk::capture::folder::Folder;
use serde_json::{json, Value};

use super::{e2e, path_value, pick, pick_one, str_param};
use crate::core::HostCore;
use crate::sync::lock;
use crate::text::devices::devices_text;
use crate::ui::{Notice, Pick, SaveAs, UserDir};
use crate::workspace::page::MAIN_LABEL;

pub const USE_GAP: Duration = Duration::from_secs(15);
const TEMP_REC_DIR: &str = "orrery-rec";
const ANDROID_EXT: [&str; 2] = ["apk", "aab"];
const INSTALL_EXT: [&str; 5] = ["apk", "aab", "xapk", "apks", "apkm"];
pub const PROGRESS_EVENT: &str = "ccm:devfs-progress";

pub fn valid_serial(s: &str) -> bool {
    (1..=64).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b':' | b'-'))
}

pub fn should_report(last: &mut HashMap<String, Instant>, serial: &str, now: Instant, gap: Duration) -> bool {
    if !valid_serial(serial) {
        return false;
    }
    if last.get(serial).is_some_and(|t| now.duration_since(*t) < gap) {
        return false;
    }
    last.insert(serial.to_owned(), now);
    true
}

pub fn device_used(core: &HostCore, serial: &str, gap: Duration) {
    if !should_report(&mut lock(&core.hosts.device_last), serial, Instant::now(), gap) {
        return;
    }
    let at = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_millis() as f64);
    core.post_to_serve(&json!({"type": "device.used", "serial": serial, "at": at}));
}

pub fn owner_key(label: &str, key: &str) -> String {
    format!("{label}:{key}")
}

pub fn rec_dir(active: Option<&str>) -> PathBuf {
    active.map_or_else(|| std::env::temp_dir().join(TEMP_REC_DIR), |d| PathBuf::from(join(d, REC_SUB)))
}

pub fn keeps(dir: Option<&str>, file: &str) -> bool {
    dir.is_some_and(|d| is_inside(&join(d, REC_SUB), file))
}

fn folder(core: &HostCore) -> Folder {
    Folder::new(core.data_dir.join(CAPTURE_FILE))
}

fn save_dir(core: &HostCore) -> PathBuf {
    let videos = || core.ui().user_dir(UserDir::Video).unwrap_or_else(std::env::temp_dir);
    match folder(core).status().active {
        Some(dir) => {
            let rec = PathBuf::from(join(&dir, REC_SUB));
            if std::fs::create_dir_all(&rec).is_ok() {
                rec
            } else {
                videos()
            }
        }
        None => videos(),
    }
}

fn exts(list: &[&str]) -> Vec<String> {
    list.iter().map(|e| (*e).to_owned()).collect()
}

fn pick_android(core: &HostCore, title: Option<&str>, near: Option<&str>) -> Value {
    let req = Pick { start: near.map(PathBuf::from), filters: vec![("Android".to_owned(), exts(&ANDROID_EXT))], ..pick(title.map(str::to_owned), false) };
    pick_one(core, &req)
}

fn pick_install(core: &HostCore, near: Option<&str>) -> Value {
    let req = Pick { start: near.map(PathBuf::from), filters: vec![("Android".to_owned(), exts(&INSTALL_EXT))], ..pick(None, false) };
    pick_one(core, &req)
}

fn rec_save(core: &HostCore, p: &Value) -> Value {
    if let Some(f) = e2e("CCM_E2E_RECORD_FILE") {
        return json!(f);
    }
    let t = devices_text(&core.locale());
    let req = SaveAs {
        title: Some(t.rec_save_title.to_owned()),
        start: Some(save_dir(core)),
        name: Some(str_param(p, "defaultName").unwrap_or("screen.mp4").to_owned()),
        filters: vec![(t.rec_filter.to_owned(), exts(&["mp4"]))],
    };
    path_value(core.ui().save_as(&req))
}

fn pick_pull_dir(core: &HostCore) -> Value {
    if let Some(d) = e2e("CCM_E2E_PULL_DIR") {
        return json!(d);
    }
    let ui = core.ui();
    let req = Pick { start: ui.user_dir(UserDir::Download), create_dirs: true, ..pick(Some(devices_text(&core.locale()).pull_title.to_owned()), true) };
    path_value(ui.pick(&req).and_then(|v| v.into_iter().next()))
}

fn pick_push_files(core: &HostCore) -> Value {
    if let Some(f) = e2e("CCM_E2E_PUSH_FILE") {
        return json!([f]);
    }
    let req = Pick { multiple: true, ..pick(Some(devices_text(&core.locale()).push_title.to_owned()), false) };
    let files: Vec<String> = core.ui().pick(&req).unwrap_or_default().iter().map(|p| p.to_string_lossy().into_owned()).collect();
    if files.is_empty() {
        Value::Null
    } else {
        json!(files)
    }
}

fn open_local(core: &HostCore, p: &Value) -> bool {
    let Some(local) = str_param(p, "local") else { return false };
    match p.get("mode").and_then(Value::as_str) {
        Some("reveal") => {
            core.ui().reveal(local.as_ref());
            true
        }
        Some("open") => core.ui().open_path(local.as_ref()),
        _ => false,
    }
}

fn capture_pick(core: &HostCore, p: &Value) -> Value {
    if let Some(d) = e2e("CCM_E2E_CAPTURE_DIR") {
        return json!(d);
    }
    let ui = core.ui();
    let start = str_param(p, "near").map(PathBuf::from).or_else(|| ui.user_dir(UserDir::Picture));
    let req = Pick { start, create_dirs: true, ..pick(Some(devices_text(&core.locale()).capture_pick_title.to_owned()), true) };
    path_value(ui.pick(&req).and_then(|v| v.into_iter().next()))
}

fn capture_missing(core: &HostCore, p: &Value) {
    let t = devices_text(&core.locale());
    let dir = str_param(p, "dir").unwrap_or_default();
    core.ui().notify(&Notice::plain(t.capture_missing_title, &t.capture_missing_body(dir)));
}

fn devices_confirm(core: &HostCore, p: &Value) -> bool {
    let t = devices_text(&core.locale());
    match t.ask(p) {
        Some(a) => core.ask_ok(&a.message, &a.detail, &a.ok, t.cancel),
        None => false,
    }
}

pub fn call(core: &HostCore, caller: Option<&str>, method: &str, p: &Value) -> Option<Result<Value, String>> {
    let v = match method {
        "devices.confirm" => json!(devices_confirm(core, p)),
        "devices.owner" => json!(owner_key(caller.unwrap_or(MAIN_LABEL), p.get("key").and_then(Value::as_str).unwrap_or(""))),
        "devices.use" => {
            if let Some(serial) = str_param(p, "serial") {
                device_used(core, serial, USE_GAP);
            }
            json!(true)
        }
        "devices.recDir" => json!(rec_dir(folder(core).status().active.as_deref()).to_string_lossy()),
        "devices.recKeeps" => json!(str_param(p, "file").is_some_and(|f| keeps(folder(core).dir().as_deref(), f))),
        "devices.recSave" => rec_save(core, p),
        "devfs.pickFolder" => pick_pull_dir(core),
        "devfs.pickFiles" => pick_push_files(core),
        "devfs.progress" => {
            core.emit(PROGRESS_EVENT, p.clone());
            json!(true)
        }
        "devfs.open" => json!(open_local(core, p)),
        "apk.pick" => match str_param(p, "kind") {
            Some("install") => pick_install(core, str_param(p, "defaultPath")),
            _ => pick_android(core, None, str_param(p, "defaultPath")),
        },
        "release.pick" => match e2e("CCM_E2E_RELEASE_ARTIFACT") {
            Some(f) => json!(f),
            None => pick_android(core, Some(devices_text(&core.locale()).release_pick_title), str_param(p, "near")),
        },
        "capture.pick" => capture_pick(core, p),
        "capture.open" => json!(str_param(p, "dir").is_some_and(|d| core.ui().open_path(d.as_ref()))),
        "capture.missing" => {
            capture_missing(core, p);
            Value::Null
        }
        "capture.held" => json!([]),
        _ => return None,
    };
    Some(Ok(v))
}

#[cfg(test)]
mod tests;
