pub enum Ext {
    AnyExcept(&'static [&'static str]),
    Only(&'static [&'static str]),
}

pub struct Rule {
    pub name: &'static str,
    pub internal: &'static [&'static str],
    pub ext: Ext,
}

pub const UI_FORBIDDEN: &[&str] = &["tauri*", "gpui*", "uniffi*", "wry", "objc2-app-kit", "webview2-com"];
const SER: &[&str] = &["serde", "serde_json"];

const fn rule(name: &'static str, internal: &'static [&'static str], ext: Ext) -> Rule {
    Rule { name, internal, ext }
}

const fn today(name: &'static str, internal: &'static [&'static str]) -> Rule {
    rule(name, internal, Ext::AnyExcept(UI_FORBIDDEN))
}

pub const RULES: &[Rule] = &[
    today("core-bin", &["core-desk", "core-disk", "core-procs", "core-pty", "core-serve", "core-transcript"]),
    today("core-bridge", &[]),
    today("core-desk", &["core-adb", "core-bridge", "core-procs", "core-sources", "core-store", "core-transcript"]),
    today("core-disk", &[]),
    today("core-http", &["core-store"]),
    today("core-monitor", &["core-bridge", "core-procs", "core-store", "core-transcript", "core-http"]),
    today("core-procs", &[]),
    today("core-pty", &["core-procs", "term-proto"]),
    today("core-remote-proto", &[]),
    today("core-remote-wasm", &["core-remote-proto"]),
    today("core-serve", &["core-http", "core-monitor", "core-procs", "core-sources", "core-store", "core-toast", "core-transcript"]),
    today("core-sources", &["core-procs", "core-store", "core-transcript"]),
    today("core-store", &[]),
    today("core-toast", &["core-store"]),
    today("core-transcript", &["core-procs"]),
    rule("core-adb", &[], Ext::Only(&["serde", "serde_json", "tokio", "thiserror", "getrandom"])),
    rule("ui-base", &[], Ext::Only(&["serde", "serde_json", "unicode-normalization"])),
    rule("core-prefs", &[], Ext::Only(SER)),
    rule("core-instance", &[], Ext::Only(&["serde", "serde_json", "windows-sys", "libc"])),
    rule("term-proto", &[], Ext::Only(SER)),
    rule("e2e-proto", &[], Ext::Only(SER)),
    rule("perf-probe", &[], Ext::Only(&["libc", "windows-sys"])),
    rule("e2e-host", &["e2e-proto", "core-http"], Ext::Only(&["serde_json", "subtle", "tokio", "tokio-tungstenite", "futures-util"])),
    rule("core-vm", &["ui-base", "core-store", "core-syntax"], Ext::Only(&["serde", "serde_json", "qrcode", "serde_norway"])),
    rule("core-syntax", &["ui-base"], Ext::Only(&["tree-sitter*", "streaming-iterator"])),
    rule("term-core", &["term-proto", "ui-base"], Ext::Only(&["tokio", "tokio-tungstenite", "futures-util", "serde_json", "alacritty_terminal", "memchr", "regex"])),
    rule(
        "host-core",
        &[
            "core-desk",
            "core-serve",
            "core-store",
            "core-procs",
            "core-monitor",
            "core-transcript",
            "core-remote-proto",
            "core-http",
            "core-prefs",
            "core-instance",
            "ui-base",
            "core-vm",
            "term-core",
        ],
        Ext::AnyExcept(UI_FORBIDDEN),
    ),
    rule("ui-api", &["host-core", "core-vm", "core-desk", "core-store", "core-prefs", "ui-base"], Ext::AnyExcept(UI_FORBIDDEN)),
    rule(
        "ffi-swift",
        &["host-core", "ui-api", "core-vm", "core-desk", "core-store", "ui-base", "term-core", "core-syntax", "e2e-host", "e2e-proto"],
        Ext::AnyExcept(&["tauri*", "gpui*", "wry", "objc2-app-kit", "webview2-com"]),
    ),
    rule("ffi-remote", &["core-remote-proto"], Ext::Only(&["uniffi", "base64", "chacha20poly1305", "hkdf", "sha2", "zeroize", "serde_json"])),
    rule("layer-rules", &[], Ext::Only(&[])),
    rule(
        "apps/win",
        &["ui-api", "core-vm", "ui-base", "term-core", "core-syntax", "core-instance", "host-core", "e2e-host", "e2e-proto"],
        Ext::AnyExcept(&["tauri*", "uniffi*"]),
    ),
];

pub const FFI_LEAVES: &[&str] = &["ffi-swift", "ffi-remote"];
pub const UI_TOKENS: &[&str] = &["tauri::", "gpui::", "uniffi::", "objc2_app_kit::", "wry::"];
pub const PURE: &[&str] = &["core-vm", "ui-base", "core-syntax", "term-proto", "e2e-proto"];
pub const PURE_TOKENS: &[&str] = &["thread::spawn", "tokio::", "std::fs::", "std::net::"];
pub const INSTANCE_FILES: &[&str] = &["\"instance.lock\"", "\"ctl.sock\"", "\"instance.json\""];

pub const FACADE: &[&str] = &[
    "prepare",
    "prepare_secured",
    "attach",
    "install_preview_ipc",
    "boot",
    "boot_with",
    "config_from",
    "monitor_attach",
    "monitor_send",
    "shutdown",
    "confirm_quit",
    "apply_layout_env",
    "mac_adopt_login_shell_path",
    "appearance_bounds",
    "set_appearance_bounds",
    "instance_acquire",
    "vm",
    "term_hub",
    "pane_tap",
    "web_boot",
    "web_nav",
    "ipc_dispatch",
    "tray_state",
    "appearance_zoom",
    "set_appearance_zoom",
    "api_failure",
    "set_look_bounds",
    "look_bounds",
    "flush_prefs",
    "handle_link",
    "notice_reply",
    "notice_action",
    "inbox_send_text",
    "toast_dismiss",
    "toast_hold",
    "toast_act",
    "login_item_get",
    "login_item_set",
    "log_line",
    "install_panic_hook",
    "e2e_attach",
    "ws_wake",
    "ws_save_panes",
    "ws_take_requests",
    "ws_sync",
    "ws_panes",
    "mcp_pane_facts",
    "notify_levels_get",
    "notify_levels_set",
    "app_flags_set",
    "shell_notice_title",
    "first_backup",
    "legacy_imported",
    "legacy_values",
    "import_legacy",
    "migrate_bridges",
    "port_free",
];

pub fn rule_for(name: &str) -> Option<&'static Rule> {
    RULES.iter().find(|r| r.name == name)
}

pub fn matches(pattern: &str, name: &str) -> bool {
    match pattern.strip_suffix('*') {
        Some(prefix) => name.starts_with(prefix),
        None => pattern == name,
    }
}
