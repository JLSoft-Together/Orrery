# win-tray: tray native Windows (WP-05.6)

Test thuần + `#[gpui::test]` chạy trên mac; phần `cfg(windows)` chưa chạy, xem `.planning/native-ui/wp/WP-05.6-report.md`.

| File | Việc |
|---|---|
| `os/tray_menu.rs` | Thuần, không host-core (cross-check Windows `--no-default-features` vẫn biên dịch): `MenuItemModel`, `IconState` / `IconTheme` / `TrayIcon{state,theme,size}`, `TrayView{items,icon,tooltip}`, `event_of(item) -> OsEvent` (open -> `ShowMain`, compact -> `OpenCompact`, login -> `SetLogin(!checked)`, logs -> `OpenLogs`, quit -> `QuitRequest`, `wait:<id>` -> `OpenSession`) |
| `os/tray_icons.rs` | 48 PNG (3 theme x 4 size x 4 state) nhúng từ `apps/win/assets/tray/` (bản sao `apps/shell/icons/tray/png`) |
| `os/tray.rs` | cfg `host`: `Labels::for_locale` (catalog `host.tray.*`, platform Win), `menu_items` (header `Waiting for you (n)` + max 8 dòng + Open dashboard, Compact window, Start with Windows (check), Open log folder, Quit), `TrayModel::poll(now)` -> `Skip` / `Apply(TrayView)` / `Wait(d)`; gate 1 s (`MIN_GAP`) cho cả menu + icon + tooltip; `release()` khi timer chạy; dùng `host_core::tray_state::{resolve,size_for,tooltip}` + `tray_waiting` |
| `os/win/tray.rs` | `MsgWindow::apply(&TrayView)`: `Shell_NotifyIconW` + `TrackPopupMenu` dựng từ `items` (lệnh `100 + i`), icon qua `icon::png_icon` (`CreateIconFromResourceEx`); click trái = `ShowMain`, `TaskbarCreated` thêm lại icon |
| `app/os_hub.rs` | `tray_waiting(vm)` (đếm waiting không snooze / working / error), `OsHub` giữ `TrayModel`; gate báo `Wait` thì gửi vào channel `wake`, `pump_wake` ngủ rồi gọi `tick`; `OpenCompact` -> `window::compact::open`, `OpenLogs` -> mở data dir (`CCM_DATA_DIR` hoặc prefs dir), `SetLogin` -> `os::login_item` (logic autostart đầy đủ thuộc WP-05.8) |

Lệch spike: giữ Win32 thuần (đã có từ WP-05.1 / toast) thay vì `tray-icon`; xem report.
