# win-tray: tray native Windows (WP-05.6)

Test thuần + `#[gpui::test]` chạy trên mac; phần `cfg(windows)` chưa chạy, xem `.planning/native-ui/wp/WP-05.6-report.md`.

| File | Việc |
|---|---|
| `os/tray_menu.rs` | Thuần, không host-core (cross-check Windows `--no-default-features` vẫn biên dịch): `MenuItemModel`, `IconState` / `IconTheme` / `TrayIcon{state,theme,size}`, `TrayView{items,icon,tooltip}`, `event_of(item) -> OsEvent` (open -> `ShowMain`, compact -> `OpenCompact`, login -> `SetLogin(!checked)`, logs -> `OpenLogs`, quit -> `QuitRequest`, `wait:<id>` -> `OpenSession`) |
| `os/tray_icons.rs` | 48 PNG (3 theme x 4 size x 4 state) nhúng từ `apps/win/assets/tray/` (bản sao `apps/shell/icons/tray/png`) |
| `os/tray.rs` | cfg `host`: `Labels::for_locale` (catalog `host.tray.*`, platform Win), `menu_items` (header `Waiting for you (n)` + max 8 dòng + Open dashboard, Compact window, Start with Windows (check), Open log folder, Quit), `TrayModel::poll(now)` -> `Skip` / `Apply(TrayView)` / `Wait(d)`; gate 1 s (`MIN_GAP`) cho cả menu + icon + tooltip; `release()` khi timer chạy; dùng `host_core::tray_state::{resolve,size_for,tooltip}` + `tray_waiting` |
| `os/win/tray.rs` | `MsgWindow::apply(&TrayView)`: `Shell_NotifyIconW` + `TrackPopupMenu` dựng từ `items` (lệnh `100 + i`), icon qua `icon::png_icon` (`CreateIconFromResourceEx`); click trái = `ShowMain`, `TaskbarCreated` thêm lại icon |
| `app/os_hub.rs` | `tray_waiting(vm)` (đếm waiting không snooze / working / error), `OsHub` giữ `TrayModel`; gate báo `Wait` thì gửi vào channel `wake`, `pump_wake` ngủ rồi gọi `tick`; `OpenCompact` -> `window::compact::open`, `OpenLogs` -> mở data dir (`CCM_DATA_DIR` hoặc prefs dir), `SetLogin` -> `os::login_item` (autostart: mục WP-05.8 bên dưới) |

Lệch spike: giữ Win32 thuần (đã có từ WP-05.1 / toast) thay vì `tray-icon`; xem report.

## Deep link, autostart, power, drop (WP-05.8)

| File | Vai trò |
|---|---|
| `os/deeplink.rs` | Thuần: `kind_of(url)` -> `LinkKind::{Open, Focus, Menu, Snooze, Session}` (host: `host_core::links::parse`; không host: tiền tố + khoá bắt buộc), max 1024 byte, không ký tự điều khiển. `link_event`: session -> `OpenSession`, open / focus -> `ShowMain`, menu / snooze -> `None` (không reveal cửa sổ). `plan_startup(args)` max 10 link argv lần đầu -> `Startup::{Os, Agent}`; `set_startup` (gọi ở `boot::run` trước `single::start`), `take_startup`, `deliver_os` |
| `boot/single.rs` | `event_for_link` / `event_for_ctl` trả `Option<OsEvent>`; thread `publish` (và `publish_headless`) sau khi publish gửi event session, link agent đi `host_core::links::handle` (hàng đợi `LinkGate` chờ workspace sẵn sàng). `tauri_compat::event_for` dùng `link_event` |
| `os/autostart.rs` | (đổi tên từ `login.rs`) `run_command`, `is_enabled`, `run_value_name`, `heal_enabled(release, no_single)`, `install_dirs(exe, LOCALAPPDATA, ProgramFiles)`; `os::login_item` giữ nguyên đường đi; `os/win/autostart.rs::{apply, heal}` (heal = `win_io::rewrite_if_own`, bỏ qua khi `StartupApproved` tắt hoặc value trỏ kênh khác); `os::heal_autostart()` gọi ở `boot::run`, chỉ release, không khi `ORRERY_E2E_NO_SINGLE` |
| `os/power.rs`, `os/win/power.rs` | `from_wparam` (`PBT_APMSUSPEND` -> Suspend; `RESUMESUSPEND` / `RESUMEAUTOMATIC` -> Resume), `on_event` chỉ ghi `[win] power: ...` (C7: không gắn lại, không resync). `RegisterSuspendResumeNotification` trên message-only window của tray (`MsgWindow::_power`), `WM_POWERBROADCAST` trong `win/tray.rs::wndproc` |
| `app/root_drop.rs` | `plan(paths, terminal_ready)` -> `DropAction::{Paste, Ignore}` (quote theo `features::agent::quote_path`, bỏ trùng / rỗng / ký tự điều khiển, max `DROP_MAX` 200); `Root::drop_files` (on_drop `ExternalPaths` ở root) dán vào terminal active qua `TerminalView::paste_text`. Chưa có: thả vào Attach sheet (`SheetView.model` pub(super)) |

Test: `tests/os_links.rs` (6), `os/{deeplink,autostart,power}.rs`, `app/root_drop.rs`, `boot/single/tests.rs`.

## WP-05.7 toast / badge / flash / agent-monitor

| File | Nội dung |
|---|---|
| `os/toast.rs` | `payload_text(_for)` = `core_vm::text::mask_secrets` (home -> `~`) rồi max 2 dòng x 120 ký tự, áp trong `toast_xml` cho title + body (mọi `Notification`, ngoại lệ 8). `toast_xml_with(n, Some(&ReplyUi))`: `<input id="reply">` + nút Send `activationType="foreground"` `hint-inputId="reply"` (arguments = `reply_args`), chừa 1 trong max 5 action. `BODY_MAX` = 120 |
| `os/reply.rs` | `reply_args` / `parse_reply_args` (`reply?pane=&item=&stamp=`), `submit(ask, send) -> Outcome`, `log_line` (không ghi chữ gõ). Chữ gửi qua `facade::inbox_send_text`, cùng đường với Inbox (`win-inbox.md`, `host-core-answer.md`). Ô gõ chỉ có khi pane `waiting` và màn Clear. App đã thoát thì bấm Gửi không có tác dụng |
| `os/win/toast.rs::listen` | Sự kiện của toast có ô gõ: Activated, Dismissed, Failed |
| `os/attention.rs` | `should_flash(kind, window_active)` (Stop luôn qua; còn lại chỉ khi cửa sổ nền, dùng ở `host_pump` `UiCall::Flash`), `badge_label(count)` ("", "1".."9", "9+", làm nhãn overlay), `overlay_count` |
| `os/agent_link.rs` | `agent-monitor` HKCU (R1A-32): `Build::{Dev, Preview, Stable}` (`current_build`: debug = Dev, `Channel::Preview`, còn lại Stable), `should_write(build, env, existing_cmd, exe_exists)` (Stable luôn ghi, Preview chỉ khi trống / exe mất, Dev không, env `ORRERY_WIN_PROTOCOL=0` tắt hết), `agent_values`, `exe_of_command`. `os/win/protocol.rs::register_agent` đọc `...\agent-monitor\shell\open\command` rồi ghi; `os::register_protocol` gọi sau khi ghi `orrery` |

Test: `tests/os_toast.rs` (4), `os/{toast,reply,attention,agent_link}.rs`.
