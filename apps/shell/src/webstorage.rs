use std::path::Path;

use serde_json::Value;

pub use host_core::webstorage::*;

pub fn with_import(data_dir: &Path, origin: &str, script: String) -> String {
    match find(data_dir, host_core::legacy::electron_user_data().as_deref(), origin) {
        Some(entries) => format!("{}{script}", prelude(origin, &entries)),
        None => script,
    }
}

pub fn loaded(webview: &tauri::WebviewWindow, data_dir: &Path) {
    if data_dir.join(MARKER_FILE).exists() {
        return;
    }
    let webview = webview.clone();
    let data_dir = data_dir.to_path_buf();
    std::thread::spawn(move || {
        let ok = crate::hosts::eval_value(webview.as_ref(), &confirm_script(), std::time::Duration::from_secs(5));
        if ok == Some(Value::Bool(true)) {
            mark_done(&data_dir);
        }
    });
}
