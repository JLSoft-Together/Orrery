# ORCA-OP8: Cài đặt, command palette, hộp mở phiên giống Orca

Mục tiêu: Settings, palette, launch theo số đo Orca (d58d4e16): cột nội dung max 720, hàng >= 44, palette rộng 660. Giữ đủ cài đặt, phím tắt, hành động; giá trị đã lưu không đổi.
Vùng file: `apps/win/src/features/{settings,palette,launch}/**`, `app/settings_win.rs`, `tests/{settings_*,palette_win,launch_*}`, test mới. Cấm file khác. `i18n/{en,vi}.json` chỉ thêm khoá.

## Nhật ký
- Đọc SPEC-12 OP8, 12b mục 9-10, DECISIONS 18/12, report OP2/OP3. Token `parts::{SettingsPage,Palette}` đã có sẵn ở OP1.
- Quyết định: Settings thành trang trong cửa sổ chính cần sửa `app/root*` (vùng OP3, cấm với con): chỉ restyle theo Orca trong cửa sổ Settings hiện có, ghi "cần thêm" vào report.
- Viết 3 file test đỏ trước: `settings_orca8`, `palette_orca8`, `launch_orca8`.
- Test đỏ trước: 10/10 đỏ (selector chưa có; về = about 'CARGO_PKG_VERSION' khác version thật; launch 653 thay vì 680 do khung nội dung)
- launch: shell NewSessionView w=W_XL/0.96 (max_w 96% của cha co theo nội dung ra 653 thay vì 680); switcher 660, list max 600, hàng 44
- settings: look.rs (cột 720, thẻ bo 14, ô 44, tiêu đề 24/600), crumb h48, nav Orca; palette 660/h48/hàng 44/list max 600; about version = boot::single::version()
- test xanh: 12 bộ 63 đạt (settings_*, palette_*, launch_*, update_ui)
