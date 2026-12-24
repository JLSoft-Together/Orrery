# win-window: cửa sổ main + compact (WP-05.4)

Ghi chú theo SPEC-05 mục 3. Chạy được trên mac (test thuần + `#[gpui::test]`); phần `cfg(windows)` chưa chạy, xem `.planning/native-ui/wp/WP-05.4-report.md`.

| File | Việc |
|---|---|
| `window/bounds.rs` | Thuần: `PhysRect` (vật lý) <-> `Logical` theo scale của màn chứa góc trái trên; `on_screen` (lệch trên max 8 px, port từ vỏ Tauri cũ); `place(saved, monitors, default)` -> `Placement` (không khớp màn nào = giữa màn chính 1360x860, clamp vào màn nhỏ); `merge_save` (maximize không ghi đè size thường); `Debounce` 500 ms |
| `window/look.rs` | `LookStore`: bounds / zoom / `hidden_notice` trong `shell-appearance.json` chung với Tauri qua `host_core::appearance`. Core sống thì khoá `core.look` (một người ghi), chưa có core thì mở file. `rem_px(level)` = 16 x 1.2^level. `look_stub.rs` thay khi tắt feature `host` |
| `window/frame.rs` | `MainFrame { look, slot, notifier, hide_on_close }`; `monitors(cx)`; `main_options`; `install_main`: should_close, bounds debounce + lưu lúc thoát, rem, ghi lại caption khi OS đổi appearance; `zoom_action` / `apply_zoom` (defer, an toàn khi gọi trong update của cửa sổ); `hidden_notice` (chuỗi `host_core::strings`) |
| `window/close.rs` | `decide(quitting, first_hide)` -> `Allow` / `Hide { notice }`, cờ `quitting` |
| `window/visibility.rs` | `hide` / `reveal` (Windows: `ShowWindow`; mac dev: minimize), báo `VmHandle::set_visible` |
| `window/compact.rs` | Cửa sổ compact 440x720 min 320x360, cùng `VmModel`, `Root::set_compact(true)`; mở 1 cái, đóng = đóng thật; bounds compact chưa lưu (host-core `Appearance` chưa có field) |
| `window/monitors_win.rs` | cfg windows: `EnumDisplayMonitors` -> rect vật lý + primary theo HMONITOR; scale = vật lý / logical width của gpui display cùng id |
| `os/dwm.rs` | `plan(build, dark, caption, text)` thuần (Win11 build >= 22000 mới có caption / text color), `apply`, `apply_to_window` |
| `window/deliver.rs::Door` | Giao việc cho cửa sổ từ task nền: app đang bận thì thử lại, chỉ dừng khi cửa sổ đã đóng |

Bất biến: pump dài (tray, host, wake) đi qua `Door::deliver`, không `break` khi `update_in` lỗi (lỗi đó gồm cả "app đang bận"). `WM_CLOSE` của main bị `os/win/tray.rs::close_guard` chặn trước GPUI rồi vào `close::request`. Cửa sổ tray là top-level ẩn để nhận `TaskbarCreated`. Hiện cửa sổ qua `visibility::present` (kéo về màn chính nếu nằm ngoài). Lúc thoát: `mark_quitting`, `begin_close`, ẩn cửa sổ, rồi core mới dừng.

Bất biến: đóng main chỉ ẩn khi nguồn `Core` (dev / fixture vẫn thoát khi đóng cửa sổ cuối); file `shell-appearance.json` giữ đơn vị vật lý, không đổi tên key; zoom `[-3, 3]` bước 0,5 dùng `host_core::appearance`.

Orca OP3: titlebar tự vẽ cao 36, nút cửa sổ 46x36, màu DWM: `app/titlebar.rs`, `window/chrome.rs::titlebar`, `os/dwm.rs`; khung ngoài và app rail: `win-shell.md`. Test `window_titlebar.rs`.

Exe (G2b): `apps/win/src/main.rs` có `windows_subsystem = "windows"` khi không `debug_assertions` (release mở từ Start Menu / autostart không hiện console; debug vẫn console). `apps/win/build.rs` nhúng icon + VERSIONINFO chỉ khi host + target là Windows; FileVersion / ProductVersion lấy `version` + `winFile` của `apps/core/version.json` (dist-native ghi trước khi build) qua `apps/win/build_version.rs::from_json`, thiếu thì `from_cargo` (CARGO_PKG_VERSION). Bất biến: mọi `Command::new` chạy được trên Windows phải có `CREATE_NO_WINDOW` (`creation_flags(0x0800_0000)` hoặc helper `hide` / `hidden` của crate), app GUI mà quên là nháy cửa sổ console; cửa sổ cố ý hiện (terminal ngoài `core-monitor/src/native/launch.rs`) nằm trong allowlist. Test `apps/win/tests/console_spawn.rs` quét `apps/win/src` + `apps/core/crates/*/src` (trừ ffi-swift, layer-rules, core-pty).

Zoom (5.0.1): `window/zoom.rs`. UI dùng `px` nên `set_rem_size` không có tác dụng; zoom gửi `WM_DPICHANGED` (DPI màn hình x mức zoom) cho chính cửa sổ, trả lại khung cũ rồi gửi `WM_SIZE`. Chạy trong `cx.spawn` để không gọi lại App đang mượn. `sync` áp lại khi sang màn hình DPI khác.
