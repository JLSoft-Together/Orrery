# ORCA-OP11A: report

Trạng thái: DONE phần code + test. CHƯA NHÌN ảnh, CHƯA bấm thật trên app chạy thật.

## Đổi gì (`apps/win/`)
- Cài đặt là TRANG `Page::Settings` trong cửa sổ chính, bỏ cửa sổ riêng 940x660 (`SettingsWindow` global, `open_window`). SettingsView tạo lúc mở, bỏ khi rời trang (như Orca unmount `<Settings/>`), nhớ trang trước để quay lại.
- `app/settings_win.rs`: giữ `about_info` / `shortcut_items` (test cũ import); thêm `SettingsRoute` (handle cửa sổ chính, đặt trong `Root::new`), `open_settings(cx, page)` (gọi từ chỗ chỉ có `&mut App`, `cx.defer` rồi `update` cửa sổ chính), `Root::open_settings_page` (thoát compact, đóng overlay, nhớ trang trước) và `Root::close_settings`.
- `app/root.rs`: biến thể `Page::Settings`, trường `settings`, `settings_back`, `settings()`. `root_ops.rs`: `show_page` rời Cài đặt thì bỏ view; `Page::Settings` chưa có view thì mở trang đã nhớ; focus vào Cài đặt; `Command::Settings` mở trang. `root_view.rs`: vẽ trang, ẩn danh sách session (app rail giữ, thẻ nội dung không thụt), tiêu đề cửa sổ "Cài đặt", palette cách trên `20%` chiều cao cửa sổ (Orca `top-[20%]`, trước 96px cố định). `app_rail.rs`: nút bánh răng sáng khi đang ở Cài đặt.
- Đường mở: rail / app rail / palette / phím tắt (`Command::Settings`); host `UiCall::Settings` (tray, deep link, core: `host_pump.rs` gọi `reveal` rồi chuyển trang, cửa sổ đang ẩn thì hiện lại); `PromptPicker` "Mới" (`root_tools.rs`, `subscribe_in`); Git log "Quản lý tài khoản" (`tools.rs`, qua `open_settings`); `--overlay settings[:page]` lúc khởi động (`window/main_win.rs`, chuyển trang rồi chụp `ORRERY_WIN_SHOT` như cũ).
- `features/settings/view.rs`: `SettingsEvent::Back`; Esc: hộp cập nhật mở thì đóng, ô tìm có chữ thì xoá, còn lại quay lại (Orca `use-settings-keyboard-navigation`), `stop_propagation`; bố cục như Orca: cột trái [đầu nav h48 + nav], cột phải [breadcrumb h48 + thân]; hiện ra trượt 8 + mờ dần 180ms ease-out (Orca `settings-shell-enter`), chỉ khi motion Full. `frame.rs`: `nav_head` h48 px12, nút "Quay lại ứng dụng" h32 rộng hết, icon 16. `mod.rs`: export `SettingsEvent`.
- i18n: `settings.back` (en "Back to app", vi "Quay lại ứng dụng").
- Token dùng có sẵn: `parts::SettingsPage::{NAV_HEAD_H, NAV_HEAD_PAD_X, BACK_H, SLIDE, OPEN}`.

## Tiêu chí 6/6
Trang trong cửa sổ chính; nút quay lại; chuyển trang (app rail rời Cài đặt, quay về trang trước); mọi đường mở đã chuyển; palette 20%; giá trị đã lưu không đổi (không đụng prefs, trang nhớ `ccm.settings.page` vẫn dùng).

## Test
- Mới `tests/settings_page_op11.rs` 7 test. Đỏ trước (sau stub API): 7/7 đỏ (page vẫn Workspace, không có `set-nav-head` / `set-shell`, palette 96 thay 160, palette không đóng). Xanh sau: 7/7.
- Sửa test của chính con trước khi xanh: lề phải nút quay lại 12 -> 13 (lề 12 + vạch 1, đúng Orca `border-r` + `px-3`).
- 24 bộ liên quan (`arch`, `boot`, `chrome`, `fix_1218`, `launch_orca8`, `pages_op9`, `palette_orca8`, `palette_win`, `rail_orca4`, `rail_orca4_motion`, `settings_access9`, `settings_access9_core`, `settings_frame`, `settings_orca8`, `settings_page_op11`, `settings_prefs`, `ui_toasts`, `update_ui`, `window_bounds`, `window_frame`, `window_look`, `window_orca_frame`, `window_reopen`, `window_titlebar`): 135 đạt, 0 đỏ.
- clippy `--all-targets -D warnings`: sạch (lượt 1 vướng import thừa ở `features/files/select.rs` của agent khác, chờ 2 phút chạy lại thì sạch). `--lib app::` 28 đạt.

## Còn lệch Orca
- Mũi tên quay lại là `ChevronRight` xoay 180 độ; Orca dùng `ArrowLeft` (thêm icon cần `ui/icons.rs` + asset, ngoài vùng).
- Esc ở trang Phím tắt: Orca cần bấm 2 lần (toast "Press ESC again"); bản này 1 lần.
- Nav Cài đặt rộng `Size::SETTINGS_NAV` 200, Orca `w-64` 256 (token, ngoài vùng).
- Chỉ palette lệnh / Jump / Projects (`Overlay::Palette`) đặt 20%; switcher và dialog khác vẫn căn giữa.

## CHƯA KIỂM
- Ảnh: CHƯA CHỤP, CHƯA NHÌN. Bấm thật trên app (tray, deep link, cửa sổ đang ẩn): CHƯA. `reveal` trong test chỉ chạy nhánh không HWND.
- `--features e2e` / `--no-default-features`: chưa build.

## Ngoài phạm vi
- `ui/tokens.rs`: `Size::SETTINGS_W` / `SETTINGS_H` giờ không ai dùng, bỏ được.
- `ui/icons.rs`: thêm `ArrowLeft`.
- `features/rail/view.rs`: `RailEvent::OpenSettings` vẫn đi `Command::Settings` (đúng), agent dọn `RailEvent` lưu ý.
- `.code_index/win-settings.md` (main): "Settings là trang `Page::Settings` trong cửa sổ chính: `app/settings_win.rs` (`open_settings`, `Root::open_settings_page` / `close_settings`, `SettingsRoute`), `SettingsEvent::Back`, Esc xoá tìm rồi quay lại; test `tests/settings_page_op11.rs`."

## Commit message
feat(win): open Settings as a page of the main window with a back button and 180ms entry, place the palette at 20% of the window
