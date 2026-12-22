# win-shell: khung cửa sổ, app rail, trang, Settings page (Orca, OP3 / OP9 / OP11)

Khung ngoài của `apps/win` theo Orca. Report: `.planning/native-ui/wp/ORCA-OP3-report.md`, `ORCA-OP9-report.md`, `ORCA-OP11A-report.md`, `ORCA-OP11B-report.md`.

## Đường vào

| Việc | File |
|---|---|
| App rail cột 40 (8 nút trang + Cài đặt, chấm báo khi có session chờ) | `apps/win/src/app/app_rail.rs`, token `ui/tokens/shell.rs::AppRail` |
| Thẻ nội dung bo 8 trên nền khung xám, 4 góc tô lại vì GPUI cắt hình chữ nhật | `apps/win/src/app/shell_card.rs::shell_card`, `notches`, `card_edge` |
| Titlebar tự vẽ cao 36, mờ 80% khi mất focus | `apps/win/src/app/titlebar.rs::caption_ink`, `apps/win/src/window/chrome.rs::titlebar` |
| Màu caption / text DWM theo theme | `apps/win/src/os/dwm.rs::plan`, `apply_to_window` |
| Toast rộng 416, X tròn, hiện mờ dần | `apps/win/src/app/toasts.rs::ToastRow`, token `ui/tokens/parts.rs::Toast` |
| Status bar cao 24 | `apps/win/src/features/statusbar/view.rs::statusbar` |
| Khung 7 trang (inbox, orbit, usage, run, devices, disk, history) | selector `page.<n>` và `page.<n>.head` (cao `Size::PAGE_HEAD` 48), `kit::page_header`, `kit::canvas_fill` |
| Settings là trang `Page::Settings` của cửa sổ chính (nút quay lại, vào 180 ms, Esc xoá tìm rồi quay lại) | `apps/win/src/app/settings_win.rs::open_settings`, `Root::open_settings_page`, `Root::close_settings`, `SettingsRoute`; `SettingsEvent::Back` |
| Palette đặt cách trên 20% cửa sổ, Jump rộng 900 cách trên min(10%, 64) | `apps/win/src/features/palette/layout.rs::top_offset`, `frame_width`, kit `ui/kit/quick_look.rs` |

## Bất biến

- Đầu cây rail không còn Cần bạn / Quỹ đạo / Cài đặt (đã ở app rail); chân cây chỉ Help, `min_h` giữ 45 px. Rail không còn `border_r_1`.
- Cửa sổ hẹp: status bar cuộn ngang, không tràn.
- Titlebar trang Workspace 1 nhóm: giữa là dải tab, thanh lấy màu dải, trái giữ `chrome`. Trang khác hoặc từ 2 nhóm trở lên thì hiện tên cửa sổ (`apps/win/src/app/titlebar.rs::title_bar`, `title_name`).
- Nút X của titlebar trả `HTCLOSE`, đi qua `close_guard` như cũ (`win-window.md`).
- Token đã bỏ ở OP11B: `Size::TAB_MAX`, `TAB_STRIP`, `PALETTE_ROW`, `SETTINGS_W`, `SETTINGS_H`; thêm `TREEMAP_FULL_H` 440, `ORBIT_EDIT_W` 352 (`ui/tokens.rs`).
- Sidebar phải hiện thì thẻ nội dung bỏ lề phải 6, sidebar chạm mép cửa sổ (`shell_card::Inset.right`). Phím `Command::SideRight`: Windows Ctrl+Alt+B, mac Cmd+L (Ctrl+B để lại cho tmux trong terminal); prefs `side_right { open, width, tab }`, mặc định đóng. Nút quay lại Cài đặt dùng `Icon::ArrowLeft`, nav `Size::SETTINGS_NAV` 256 (Orca `w-64`).

## Liên kết

Test: `window_orca_frame.rs`, `window_titlebar.rs`, `pages_op9.rs`, `rail_orca4.rs`, `settings_page_op11.rs`. Kit: `win-kit.md`. Rail: `win-rail.md`. Cửa sổ: `win-window.md`. Settings: `win-settings.md`.

- FIX12D: sidebar phải hiện thì thân = [cột trái (titlebar + hàng), cột sidebar]; titlebar dừng ở mép sidebar, bỏ chừa 138 và nút `titlebar.side-right`; nút cửa sổ vẽ sau cùng đè hàng đầu sidebar (`app/root_view.rs`, `app/titlebar.rs::title_bar`).
- FIX12C: toast `app/toasts.rs` gập khi >= 2 (ghost nâng `Toast::PEEK` 14, co 5%), xoè khi rê `#app-toasts` (global `StackExpanded`); test `fix12c.rs`.

Tips phím tắt (S5 22/12): `apps/win/src/app/tips.rs`. Phím: `Root::run_cmd` gọi `tips_key`. Chuột: observer workspace trong `root.rs` (`tips_layout` so tab / group) + `show_page(Inbox)`; bỏ qua khi phím, share mode, có overlay, tắt Tips. Trạng thái ở prefs `ccm.tips` (`tips_state`). Chưa có tip `tab` / `focus` vì win chưa làm Ctrl+Alt+1..9 và wsFocus.
