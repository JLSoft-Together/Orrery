use std::time::Duration;

use serde_json::{json, Value};

use super::{field, strings, text};
use crate::core::HostCore;
use crate::workspace::page::MAIN_LABEL;

const RUN_USE_GAP: Duration = Duration::from_secs(30);
const KIT_HOST: &str = "dl.google.com";

pub fn owner_key(label: &str, key: &str) -> String {
    format!("{label}:{key}")
}

#[derive(Debug, PartialEq)]
pub struct Dialog {
    pub message: String,
    pub detail: String,
    pub ok: &'static str,
    pub cancel: &'static str,
}

fn cancel(vi: bool) -> &'static str {
    if vi {
        "Huỷ"
    } else {
        "Cancel"
    }
}

fn trust_detail(vi: bool, cwd: &str, command: &str, before: &[String], env_keys: &[String]) -> String {
    let command = if command.is_empty() { "-" } else { command };
    let mut lines = Vec::new();
    if vi {
        lines.push("Cấu hình này đến từ repository (dùng chung hoặc được import). Chỉ chạy khi bạn tin người viết nó.".to_owned());
        lines.push(format!("Thư mục: {cwd}"));
        lines.push(format!("Lệnh: {command}"));
    } else {
        lines.push("This configuration comes from the repository (shared or imported). Run it only if you trust its author.".to_owned());
        lines.push(format!("Folder: {cwd}"));
        lines.push(format!("Command: {command}"));
    }
    if !before.is_empty() {
        lines.push((if vi { "Trước khi chạy:" } else { "Before launch:" }).to_owned());
        lines.extend(before.iter().map(|l| format!("  {l}")));
    }
    if !env_keys.is_empty() {
        lines.push(format!("{}: {}", if vi { "Biến môi trường" } else { "Environment variables" }, env_keys.join(", ")));
    }
    lines.push((if vi { "Mỗi khi cấu hình thay đổi, app sẽ hỏi lại." } else { "You are asked again whenever the configuration changes." }).to_owned());
    lines.join("\n")
}

pub fn run_confirm_spec(vi: bool, code: &str, detail: Option<&str>) -> Option<Dialog> {
    match code {
        "reinstall" => {
            let pkg = detail.unwrap_or("");
            Some(if vi {
                Dialog { message: "Gỡ bản cũ và cài lại?".into(), detail: format!("{pkg} trên máy được ký bằng key khác. Cài lại sẽ xoá dữ liệu của app trên thiết bị."), ok: "Gỡ và cài lại", cancel: cancel(vi) }
            } else {
                Dialog { message: "Uninstall the old build and reinstall?".into(), detail: format!("The installed {pkg} was signed with a different key. Reinstalling deletes its data on the device."), ok: "Uninstall and reinstall", cancel: cancel(vi) }
            })
        }
        "trust-config" => {
            let plan: Value = serde_json::from_str(detail?).ok()?;
            let (name, cwd, command) = (plan.get("name")?.as_str()?, plan.get("cwd")?.as_str()?, plan.get("command")?.as_str()?);
            let detail = trust_detail(vi, cwd, command, &strings(field(&plan, "beforeLaunch")), &strings(field(&plan, "envKeys")));
            Some(if vi {
                Dialog { message: format!("Chạy \"{name}\" từ file của project?"), detail, ok: "Tin và chạy", cancel: cancel(vi) }
            } else {
                Dialog { message: format!("Run \"{name}\" from the project files?"), detail, ok: "Trust and run", cancel: cancel(vi) }
            })
        }
        _ => None,
    }
}

pub fn layout_confirm_spec(vi: bool, bytes: f64, host: &str) -> Dialog {
    let mb = if bytes.is_finite() { (bytes / 1_000_000.0).round() as i64 } else { 0 };
    let host = if host.is_empty() { KIT_HOST } else { host };
    if vi {
        Dialog {
            message: "Tải bộ dựng layout Android?".into(),
            detail: format!("Xem trước layout XML cần layoutlib của Google và render daemon (khoảng {mb} MB) từ {host}. Tải một lần qua HTTPS, kiểm tra theo SHA-256 cố định và lưu trong thư mục dữ liệu của app."),
            ok: "Tải về",
            cancel: cancel(vi),
        }
    } else {
        Dialog {
            message: "Download the Android layout renderer?".into(),
            detail: format!("The XML layout preview needs Google's layoutlib and the render daemon (about {mb} MB) from {host}. It is downloaded once over HTTPS, checked against pinned SHA-256 hashes and stored in the app data folder."),
            ok: "Download",
            cancel: cancel(vi),
        }
    }
}

fn is_vi(core: &HostCore) -> bool {
    core.locale().to_lowercase().starts_with("vi")
}

fn ask(core: &HostCore, d: &Dialog) -> bool {
    core.ask_ok(&d.message, &d.detail, d.ok, d.cancel)
}

fn run_confirm(core: &HostCore, p: &Value) -> bool {
    let Some(code) = field(p, "code").as_str() else { return false };
    let Some(d) = run_confirm_spec(is_vi(core), code, field(p, "detail").as_str()) else { return false };
    match field(p, "origin").as_str().filter(|o| !o.is_empty()) {
        Some(owner) => crate::remote::host::ask_device(core, owner, &json!({ "title": d.message, "detail": d.detail, "ok": d.ok, "cancel": d.cancel })),
        None => ask(core, &d),
    }
}

fn layout_confirm(core: &HostCore, p: &Value) -> bool {
    let bytes = field(p, "bytes").as_f64().unwrap_or(0.0);
    ask(core, &layout_confirm_spec(is_vi(core), bytes, &text(p, "host")))
}

pub fn call(core: &HostCore, caller: Option<&str>, method: &str, p: &Value) -> Option<Result<Value, String>> {
    Some(Ok(match method {
        "run.owner" => json!(owner_key(caller.unwrap_or(MAIN_LABEL), &text(p, "key"))),
        "run.confirm" => json!(run_confirm(core, p)),
        "run.adbUse" => {
            if let Some(serial) = field(p, "serial").as_str().filter(|s| !s.is_empty()) {
                super::devices::device_used(core, serial, RUN_USE_GAP);
            }
            json!(true)
        }
        "layout.confirm" => json!(caller.is_some() && layout_confirm(core, p)),
        _ => return None,
    }))
}
