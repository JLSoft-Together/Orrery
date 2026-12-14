pub struct Strings {
    pub app_name: &'static str,
    pub tray_open: &'static str,
    pub tray_compact: &'static str,
    pub tray_login: &'static str,
    pub tray_logs: &'static str,
    pub tray_quit: &'static str,
    pub tray_waiting: &'static str,
    pub tray_tooltip: &'static str,
    pub tray_tip_running: &'static str,
    pub tray_tip_error: &'static str,
    pub hidden_notice: &'static str,
    pub link_bad_folder: &'static str,
    pub link_failed: &'static str,
    pub link_live: &'static str,
    pub port_in_use: &'static str,
    pub start_failed: &'static str,
    pub tokens_lost: &'static str,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub menu_edit: &'static str,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub menu_window: &'static str,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub menu_close: &'static str,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub move_title: &'static str,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub move_detail: &'static str,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub move_confirm: &'static str,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub move_later: &'static str,
}

const EN: Strings = Strings {
    app_name: "Orrery",
    tray_open: "Open dashboard",
    tray_compact: "Compact window",
    tray_login: if cfg!(target_os = "macos") { "Open at login" } else { "Start with Windows" },
    tray_logs: "Open log folder",
    tray_quit: "Quit",
    tray_waiting: "Waiting for you ({n})",
    tray_tooltip: "{n} waiting for you",
    tray_tip_running: "{n} running",
    tray_tip_error: "{n} error",
    hidden_notice: "Still running in the tray. Quit from the tray menu.",
    link_bad_folder: "Orrery cannot open this folder",
    link_failed: "Orrery could not open the terminal. Open the Workspace and try again.",
    link_live: "This session is still running in another terminal. Close it there first, then open the link again.",
    port_in_use: "Port {port} is taken: an older Orrery (.bat / npm start) or another app (4317 is also the OpenTelemetry collector default). Close it or set CCM_PORT.",
    start_failed: "Orrery could not start its monitor: {reason}",
    tokens_lost: "Orrery could not read a token saved by the previous version. Add the GitHub account / Telegram token again in Settings.",
    menu_edit: "Edit",
    menu_window: "Window",
    menu_close: "Close Window",
    move_title: "Move to the Applications folder?",
    move_detail: "Claude Code's status line runs through this app, so it should not run from the disk image or Downloads.",
    move_confirm: "Move to Applications",
    move_later: "Not now",
};

const VI: Strings = Strings {
    app_name: "Orrery",
    tray_open: "Mở dashboard",
    tray_compact: "Cửa sổ gọn",
    tray_login: if cfg!(target_os = "macos") { "Mở khi đăng nhập" } else { "Chạy cùng Windows" },
    tray_logs: "Mở thư mục log",
    tray_quit: "Thoát",
    tray_waiting: "Chờ chủ nhân ({n})",
    tray_tooltip: "{n} session chờ chủ nhân",
    tray_tip_running: "{n} đang chạy",
    tray_tip_error: "{n} lỗi",
    hidden_notice: "Monitor vẫn chạy dưới khay hệ thống. Thoát từ menu khay.",
    link_bad_folder: "Orrery không mở được thư mục này",
    link_failed: "Orrery không mở được terminal. Hãy mở Workspace rồi thử lại.",
    link_live: "Session này vẫn đang chạy ở một terminal khác. Hãy đóng nó ở đó trước rồi mở lại liên kết.",
    port_in_use: "Cổng {port} đang bị chiếm: Orrery bản cũ (.bat / npm start) hoặc app khác (4317 cũng là cổng mặc định của OpenTelemetry collector). Hãy tắt nó hoặc đặt CCM_PORT.",
    start_failed: "Orrery không khởi động được phần monitor: {reason}",
    tokens_lost: "Orrery không đọc được token bản cũ đã lưu. Hãy thêm lại tài khoản GitHub / token Telegram trong Settings.",
    menu_edit: "Sửa",
    menu_window: "Cửa sổ",
    menu_close: "Đóng cửa sổ",
    move_title: "Chuyển vào thư mục Applications?",
    move_detail: "Status line của Claude Code chạy qua app này, nên đừng chạy app từ ổ đĩa DMG hay thư mục Downloads.",
    move_confirm: "Chuyển vào Applications",
    move_later: "Để sau",
};

pub fn strings(locale: &str) -> &'static Strings {
    if locale == "en" {
        &EN
    } else {
        &VI
    }
}
