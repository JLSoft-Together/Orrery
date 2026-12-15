use serde_json::{json, Value};
use tauri::{AppHandle, Manager, Webview};

use host_core::appearance::{is_hex, next_zoom, zoom_percent};
use host_core::ipc::CallerPage;

use crate::guest;
use crate::shot;
use crate::state::{lock, Shell};
use crate::window::{set_background_all, set_zoom_all, window_action};

#[cfg(test)]
const LOCAL: [&str; 8] = ["ccm:window", "ccm:zoom", "ccm:window-bg", "shell:window", "shell:guest", "ccm:capture-guest", "ccm:capture-rect", "ccm:drop-paths"];

fn arg(args: &[Value], i: usize) -> &Value {
    args.get(i).unwrap_or(&Value::Null)
}

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(|e| e.to_string())
}

fn zoom(app: &AppHandle, action: &Value) -> Value {
    let shell = app.state::<Shell>();
    let mut look = lock(&shell.core.look);
    let Some(action) = action.as_str() else { return Value::Null };
    if action == "get" {
        return json!(zoom_percent(look.state.zoom));
    }
    let Some(level) = next_zoom(look.state.zoom, action) else { return Value::Null };
    if level != look.state.zoom {
        look.state.zoom = level;
        look.save();
    }
    drop(look);
    set_zoom_all(app, level);
    json!(zoom_percent(level))
}

fn window_bg(app: &AppHandle, color: &Value) -> Value {
    let Some(color) = color.as_str().filter(|c| is_hex(c)).map(str::to_ascii_lowercase) else { return json!(false) };
    {
        let shell = app.state::<Shell>();
        let mut look = lock(&shell.core.look);
        look.state.background = Some(color.clone());
        look.save();
    }
    set_background_all(app, &color);
    json!(true)
}

fn native_window(webview: &Webview, action: &Value) -> Value {
    if !cfg!(windows) {
        return Value::Null;
    }
    let window = webview.window();
    let action = match action.as_str() {
        Some("state") => return json!(window.is_maximized().unwrap_or(false)),
        Some("minimize") => "min",
        Some("toggle-maximize") => "max",
        Some("close") => "close",
        _ => return Value::Null,
    };
    window_action(&window, action);
    json!(true)
}

#[cfg(test)]
fn shell_handles(channel: &str) -> bool {
    LOCAL.contains(&channel) || crate::prefs::handles(channel)
}

pub async fn dispatch(app: AppHandle, webview: Webview, channel: &str, args: Vec<Value>) -> Result<Value, String> {
    match channel {
        "ccm:zoom" => Ok(zoom(&app, arg(&args, 0))),
        "ccm:window-bg" => Ok(window_bg(&app, arg(&args, 0))),
        "shell:window" => Ok(window_action(&webview.window(), arg(&args, 0).as_str().unwrap_or(""))),
        "ccm:window" => Ok(native_window(&webview, arg(&args, 0))),
        "shell:guest" => {
            let owner = webview.window().label().to_owned();
            let handle = app.clone();
            blocking(move || guest::op(&handle, &owner, &args)).await?
        }
        "ccm:capture-guest" => {
            let owner = webview.window().label().to_owned();
            let handle = app.clone();
            Ok(json!(blocking(move || shot::capture_guest(&handle, &owner, arg(&args, 0))).await?))
        }
        "ccm:capture-rect" => {
            let rect = arg(&args, 0).clone();
            Ok(blocking(move || shot::capture_rect(&webview, &rect).map_or(Value::Null, |png| json!(shot::base64(&png)))).await?)
        }
        "ccm:drop-paths" => {
            let names: Vec<String> = arg(&args, 0).as_array().map(|a| a.iter().map(|v| v.as_str().unwrap_or("").to_owned()).collect()).unwrap_or_default();
            let handle = app.clone();
            Ok(json!(blocking(move || crate::drop_paths::for_names(&handle, names)).await?))
        }
        c if crate::prefs::handles(c) => {
            let (handle, label, channel) = (app.clone(), webview.label().to_owned(), c.to_owned());
            blocking(move || crate::prefs::dispatch(&handle, &label, &channel, &args)).await?
        }
        c => {
            let (core, label, channel) = (app.state::<Shell>().core.clone(), webview.label().to_owned(), c.to_owned());
            blocking(move || host_core::ipc::dispatch(&core, CallerPage::of(&label), &channel, &args)).await?
        }
    }
}

#[tauri::command]
pub async fn ccm(app: AppHandle, webview: Webview, channel: String, args: Option<Vec<Value>>) -> Result<Value, String> {
    let trusted = webview.url().is_ok_and(|u| app.state::<Shell>().is_app_url(&u));
    if !trusted {
        return Err("denied".into());
    }
    dispatch(app, webview, &channel, args.unwrap_or_default()).await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shim_channels() -> Vec<String> {
        let shim = include_str!("shim.js");
        let mut out = Vec::new();
        for head in ["ipcRenderer.invoke(\"", "ipcRenderer.send(\"", "call(\""] {
            for part in shim.split(head).skip(1) {
                if let Some(end) = part.find('"') {
                    out.push(part[..end].to_owned());
                }
            }
        }
        out.sort();
        out.dedup();
        out
    }

    #[test]
    fn the_main_and_compact_labels_match_the_host_caller_pages() {
        assert_eq!(CallerPage::of(crate::state::MAIN), CallerPage::Main);
        assert_eq!(CallerPage::of(crate::window::COMPACT), CallerPage::Compact);
        assert!(!CallerPage::of(crate::window::COMPACT).answers_asks());
    }

    #[test]
    fn the_host_core_channels_exist_in_the_generated_shim() {
        let shim = include_str!("shim.js");
        let host = host_core::ipc::LOCAL.iter().chain(host_core::preview::ipc::CHANNELS.iter()).chain(host_core::ipc::files::CHANNELS.iter());
        for channel in host {
            assert!(shim.contains(&format!("\"{channel}\"")), "{channel}");
        }
    }

    #[test]
    fn the_disk_channels_and_events_exist_in_the_generated_shim() {
        let shim = include_str!("shim.js");
        for channel in host_core::disk::channels().chain(host_core::disk::EVENTS) {
            assert!(shim.contains(&format!("\"{channel}\"")), "{channel}");
        }
    }

    #[test]
    fn the_local_channels_exist_in_the_generated_shim() {
        let shim = include_str!("shim.js");
        for channel in LOCAL.iter().filter(|c| c.starts_with("ccm:")) {
            assert!(shim.contains(&format!("\"{channel}\"")), "{channel}");
        }
    }

    #[test]
    fn every_shim_channel_has_a_receiver() {
        let dir = std::env::temp_dir().join(format!("orrery-shell-ccm-shim-{}", std::process::id()));
        let desk = crate::desk::boot(&crate::desk::env_for(&dir, "1.0.0"));
        let desk_channels = desk.channels();
        let channels = shim_channels();
        assert!(channels.len() > 300, "{}", channels.len());
        let orphans: Vec<&String> = channels
            .iter()
            .filter(|c| !c.starts_with("ccm:deepseek-") && !shell_handles(c) && !host_core::ipc::handles(c) && !desk_channels.iter().any(|d| d == *c))
            .collect();
        let _ = std::fs::remove_dir_all(dir);
        assert!(orphans.is_empty(), "{orphans:?}");
    }
}
