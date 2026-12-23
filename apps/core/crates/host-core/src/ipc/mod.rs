pub mod chat;
pub mod files;
pub mod search;

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use crate::appearance::parse_look;
use crate::core::HostCore;
use crate::sync::lock;
use crate::ui::Pick;

pub const MAIN_PAGE: &str = "main";
pub const COMPACT_PAGE: &str = "compact";

pub const LOCAL: [&str; 16] = [
    "ccm:pty-endpoint",
    "ccm:editor-dirty",
    "ccm:editor-save-reply",
    "ccm:pick-folder",
    "ccm:open-external",
    "ccm:appearance",
    "ccm:locale",
    "ccm:login-item",
    "ccm:orrery-reply",
    "ccm:orrery-ready",
    "ccm:focus-reply",
    "ccm:menu-toast-sync",
    "ccm:badge",
    "ccm:tray-waiting",
    "ccm:clipboard-image",
    "ccm:clipboard-image-file",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallerPage<'a> {
    Main,
    Compact,
    Other(&'a str),
}

impl<'a> CallerPage<'a> {
    pub fn of(label: &'a str) -> CallerPage<'a> {
        match label {
            MAIN_PAGE => CallerPage::Main,
            COMPACT_PAGE => CallerPage::Compact,
            other => CallerPage::Other(other),
        }
    }

    pub fn label(&self) -> &'a str {
        match self {
            CallerPage::Main => MAIN_PAGE,
            CallerPage::Compact => COMPACT_PAGE,
            CallerPage::Other(label) => label,
        }
    }

    pub fn answers_asks(&self) -> bool {
        matches!(self, CallerPage::Main)
    }
}

fn arg(args: &[Value], i: usize) -> &Value {
    args.get(i).unwrap_or(&Value::Null)
}

pub fn start_dir(near: &Value) -> Option<PathBuf> {
    let p = PathBuf::from(near.as_str()?);
    (p.is_absolute() && p.is_dir()).then_some(p)
}

pub fn endpoint_reply(ep: Result<crate::pty::Endpoint, String>) -> Value {
    match ep {
        Ok(ep) => json!({ "url": ep.url, "protocol": ep.protocol }),
        Err(e) => {
            eprintln!("[host] pty endpoint: {e}");
            Value::Null
        }
    }
}

pub fn is_web_url(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    lower.starts_with("https://") || lower.starts_with("http://")
}

pub fn handles(channel: &str) -> bool {
    LOCAL.contains(&channel)
        || files::handles(channel)
        || chat::handles(channel)
        || crate::remote::handles(channel)
        || crate::disk::handles(channel)
        || crate::preview::ipc::handles(channel)
        || crate::adopt::handles(channel)
}

fn pick_folder(core: &HostCore, near: &Value) -> Value {
    let req = Pick { title: None, folder: true, multiple: false, start: start_dir(near), filters: Vec::new(), create_dirs: false };
    let folder = core.ui().pick(&req).and_then(|p| p.into_iter().next()).map(|p| p.to_string_lossy().into_owned());
    if let (Some(f), Some(p)) = (folder.as_deref(), core.preview()) {
        p.gate.grants.add(f);
    }
    folder.map_or(Value::Null, |f| json!(f))
}

fn appearance(core: &HostCore, raw: &Value) -> Value {
    let Some(look) = parse_look(raw) else { return json!(false) };
    let mut store = lock(&core.look);
    if store.state.look.as_ref() != Some(&look) {
        let canvas = look.get("canvas").and_then(Value::as_str).unwrap_or("#ececee").to_owned();
        store.state.look = Some(look);
        store.state.background = Some(canvas.clone());
        store.save();
        drop(store);
        core.ui().window_background(&canvas);
    }
    json!(true)
}

fn locale(core: &HostCore, raw: &Value) -> Value {
    let Some(locale) = raw.as_str().filter(|l| *l == "en" || *l == "vi") else { return json!(false) };
    {
        let mut look = lock(&core.look);
        look.state.locale = Some(locale.to_owned());
        look.save();
    }
    core.ui().tray_refresh();
    json!(true)
}

fn clipboard_file(raw: &Value) -> Option<Vec<u8>> {
    let file = Path::new(raw.as_str()?);
    if !crate::capture::image_file_ok(file) {
        return None;
    }
    std::fs::read(file).ok()
}

fn local(core: &HostCore, page: CallerPage<'_>, channel: &str, args: &[Value]) -> Value {
    let main = page.answers_asks();
    match channel {
        "ccm:pty-endpoint" => endpoint_reply(core.pty.endpoint()),
        "ccm:editor-dirty" => {
            core.editor_dirty(page.label(), arg(args, 0), arg(args, 1));
            Value::Null
        }
        "ccm:editor-save-reply" => {
            if let Some(id) = arg(args, 0).as_u64() {
                core.asks().reply(&crate::workspace::page::save_reply_key(page.label(), id), json!(arg(args, 1) == &Value::Bool(true)));
            }
            Value::Null
        }
        "ccm:pick-folder" => pick_folder(core, arg(args, 0)),
        "ccm:open-external" => {
            if let Some(url) = arg(args, 0).as_str().filter(|u| is_web_url(u)) {
                core.ui().open_url(url);
            }
            json!(true)
        }
        "ccm:appearance" => appearance(core, arg(args, 0)),
        "ccm:locale" => locale(core, arg(args, 0)),
        "ccm:login-item" => {
            let set = arg(args, 0).as_bool();
            core.ui().login_item(set).map_or(Value::Null, |on| json!(on))
        }
        "ccm:orrery-reply" => {
            if let (true, Some(id)) = (main, arg(args, 0).as_str()) {
                core.asks().reply(id, arg(args, 1).clone());
            }
            Value::Null
        }
        "ccm:orrery-ready" => {
            if let (true, Some(page)) = (main, core.page()) {
                page.set_ready(true);
            }
            Value::Null
        }
        "ccm:focus-reply" => {
            if main {
                core.asks().reply("focus", json!(arg(args, 0) == &Value::Bool(true)));
            }
            Value::Null
        }
        "ccm:menu-toast-sync" => {
            if let (true, Some(core)) = (main, core.arc()) {
                crate::menu_toast::sync(&core, arg(args, 0));
            }
            Value::Null
        }
        "ccm:badge" => {
            if main {
                let count = arg(args, 0).as_u64().unwrap_or(0).min(999) as u32;
                core.ui().badge(count, arg(args, 1) == &Value::Bool(true));
            }
            Value::Null
        }
        "ccm:tray-waiting" => {
            if main && core.tray_waiting.set(arg(args, 0)) {
                core.ui().tray_refresh();
            }
            Value::Null
        }
        "ccm:clipboard-image" => json!(crate::capture::parse_png_data_url(arg(args, 0)).is_some_and(|png| core.ui().set_clipboard_image(&png))),
        "ccm:clipboard-image-file" => json!(clipboard_file(arg(args, 0)).is_some_and(|bytes| core.ui().set_clipboard_image(&bytes))),
        _ => Value::Null,
    }
}

pub fn dispatch(core: &HostCore, page: CallerPage<'_>, channel: &str, args: &[Value]) -> Result<Value, String> {
    if LOCAL.contains(&channel) {
        return Ok(local(core, page, channel, args));
    }
    if files::handles(channel) {
        return files::dispatch(core, channel, args);
    }
    if channel == search::CHANNEL {
        return search::dispatch(args);
    }
    if crate::remote::handles(channel) {
        let progress = |step: &str| core.emit(crate::remote::RELAY_PROGRESS, json!({ "step": step }));
        return crate::remote::dispatch_with(core, channel, args, &progress);
    }
    if crate::disk::handles(channel) {
        return crate::disk::dispatch(core, channel, args);
    }
    if chat::handles(channel) {
        return chat::dispatch(core, args);
    }
    if crate::preview::ipc::handles(channel) {
        return crate::preview::ipc::dispatch(core, page.label(), channel, args);
    }
    if crate::adopt::handles(channel) {
        return Ok(crate::adopt::dispatch(core, crate::adopt::plan::Origin::Desktop, args));
    }
    if !crate::desk_wire::is_page_channel(channel) {
        return Err(format!("not ported: {channel}"));
    }
    core.call_desk(Some(page.label()), channel, Value::Array(args.to_vec()))
}

#[cfg(test)]
mod tests;
