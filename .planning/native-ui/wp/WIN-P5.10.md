# WP-08.P5.10 Win: launch picker, project switcher, layouts dialog, restore picker, close confirm, agent choice

- Mục tiêu: đủ parity dòng spec của WP-08.P5.10 trên Windows GPUI, khớp hành vi mac (apps/mac/Sources/FeatureWorkspace (launch/layouts/restore), report MAC-P5.*).
- Spec: SPEC-08a bảng P5.6 dòng WP-08.P5.10, ma trận P5.1 (LCH-*, LAY-*, RST-*, CLS-*), E2E P5.4. SPEC-05-win-gpui.md phần tương ứng.
- Khởi điểm: code win đã có một phần từ WIN-SKELETON. Audit trước: bảng mã spec đã có / thiếu ở đầu report, chỉ viết phần thiếu. Logic thuần lấy từ core-vm / host-core nếu đã có, không viết bản thứ 2.
- Phạm vi: apps/win/src/features/launch/*, apps/win/src/app/{confirm.rs,root_sheets.rs}, test `apps/win/tests/<tên gói>*.rs`. i18n: CHỈ thêm key vào `apps/win/i18n/p5/{en,vi}.json` (main đã tạo + nạp sẵn). Cần sửa `apps/win/src/app/root*.rs` / keymap thì tối thiểu, ghi rõ.
- Cấm: apps/win/src/features/{inbox,rail,changes}/*, apps/win/src/app/{toasts*,notify_hub.rs} (gói khác), `wp-status.json`, `PROGRESS.md`, `.code_index/_meta.md`, Cargo.toml/lock.
- Lệnh tự kiểm (PowerShell): `cd apps/win; cargo test --locked -j 8 <lọc>`, rồi `cargo test --locked -j 8 --no-fail-fast` + `cargo clippy --locked -j 8 --all-targets -- -D warnings`. Đã biết fail có sẵn (không phải của gói): ui_round3::file_link_opens_files_viewer_at_line, window_frame::startup_options_restore_saved_bounds_only_when_asked.
- Nhìn thấy được: có. Chạy được snapshot / app debug thì chụp dark + light vào `docs/qa/native/win/P5.10/`; không thì CHƯA NHÌN.
- Report: `.planning/native-ui/wp/WIN-P5.10-report.md`.

## Nhật ký
