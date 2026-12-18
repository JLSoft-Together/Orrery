# ORCA-OP11A

Mục tiêu: giống Orca (`D:\work\ref\orca` d58d4e16, chỉ đọc). Cài đặt mở thành một TRANG trong cửa sổ chính (thay cửa sổ riêng 940x660), có nút quay lại và chuyển trang như Orca; command palette cách mép trên 20% cửa sổ.

Vùng file: `apps/win/src/app/**`, `features/settings/{view,frame,mod}.rs` (chỉ phần gắn vào trang), `features/palette/**` (chỉ vị trí), `window/**` (chỉ nếu cần bỏ cửa sổ riêng), test mới. `i18n/{en,vi}.json` chỉ thêm khoá.
Cấm: `ui/kit/**`, `ui/{theme,tokens,fonts}*`, `vm/**`, `boot/**`, `host/**`, `term/**`, `features/` khác.

## Nhật ký
- Đọc brief, SPEC-12, DECISIONS 18/12, report OP8 / OP3 / REOPEN18, rules 1217b/c, index win-settings.
- Viết test `tests/settings_page_op11.rs` 7 test (gear mở trang, đầu nav + nút quay lại, Esc, phím tắt + gọi từ ngoài, đóng palette, trượt 8 / 180ms, palette 20%).
- Thêm stub (Page::Settings, Root::settings(), open_settings(cx, page)) rồi chạy: 7/7 đỏ đúng chỗ.
- Code: settings_win.rs (route global, open_settings_page, close_settings), root (Page::Settings, field), root_ops/show_page, root_view (trang, ẩn danh sách session, palette 20%), app_rail (gear sáng), host_pump/root_tools/main_win chuyển sang trang, SettingsView (SettingsEvent::Back, Esc, đầu nav + nút quay lại, trượt 8 / 180ms), i18n settings.back. Test lề phải nút quay lại sửa 12 -> 13 (lề 12 + vạch 1 như Orca border-r + px-3).
- 24 bộ liên quan (arch, boot, window_*, settings_*, palette_*, rail_orca4*, fix_1218, ...): 135 đạt, 0 đỏ.
- clippy lượt 1: 1 lỗi ở `features/files/select.rs:4` (import thừa, file agent khác), chờ 2 phút chạy lại.
- native-arch-check: 1 vi phạm có sẵn (ui-base generated.rs), không phải file gói. Sắp lại import view.rs.
- clippy lượt 2 `--all-targets -D warnings`: sạch (exit 0). `--lib app::` 28 đạt; `settings_page_op11` chạy lại 7 đạt. Viết report.
