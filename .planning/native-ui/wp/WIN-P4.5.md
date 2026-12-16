# WP-08.P4.5 Win: board + thẻ + done + menu thẻ

- Mục tiêu: board Windows đủ parity dòng spec WP-08.P4.5 (cột theo trạng thái / nhóm theo agent, thẻ session, cột done, menu chuột phải thẻ), khớp mac (`apps/mac/Sources/FeatureMonitor` hoặc tương đương, commit 6c318967 board group by agent via ffi lanes, report `MAC-P4.10-11b-report.md`).
- Spec: SPEC-08a bảng P4.6 dòng WP-08.P4.5, ma trận P4.1 (MON-*, BRD-*, CARD-*), E2E P4.4. Model board là core-vm `derive/board.rs` (WP-02.19 / WP-08.P4.1): dùng lại, không viết bản thứ 2.
- Khởi điểm: `apps/win/src/features/orbit/{board,detail,render,view,commands}.rs` có từ SKELETON. Audit trước: bảng mã spec có / thiếu đầu report, chỉ viết phần thiếu.
- Phạm vi: `apps/win/src/features/orbit/*`, test `apps/win/tests/board_p45.rs`. i18n: thêm key vào `apps/win/i18n/p4/{en,vi}.json` (đã nạp; gói inbox có thể vừa thêm key `inbox.*` ở đó, giữ nguyên key của họ, chỉ thêm `board.*` / `card.*`). Cần sửa `apps/win/src/app/*` thì tối thiểu, ghi rõ trong report.
- Cấm: features/{inbox,launch,rail,changes}/*, `wp-status.json`, `PROGRESS.md`, `.code_index/_meta.md`, Cargo.toml/lock, `ui/i18n.rs`.
- Lệnh tự kiểm (PowerShell): `cd apps/win; cargo test --locked -j 8 --no-fail-fast` + `cargo clippy --locked -j 8 --all-targets -- -D warnings`. Fail có sẵn (gói test-fix đang sửa): ui_round3::file_link_opens_files_viewer_at_line, window_frame::startup_options_restore_saved_bounds_only_when_asked.
- Nhìn thấy được: có. Snapshot / app debug chạy được thì chụp dark + light vào `docs/qa/native/win/P4.5/`; không thì CHƯA NHÌN.
- Report: `.planning/native-ui/wp/WIN-P4.5-report.md`.

## Nhật ký
- AUDIT: board 4 cột (running/needs/failed/done, theo mac round 6) + strip + thẻ + menu 3 mục có sẵn. THIẾU: group by agent/project (lane), project filter, BoardDone timeline, meter, file action, subagent popover, more menu mở rộng, freeze hover, notice, bàn phím, empty board, stale mờ.
- CODE: board_model (GroupBy/lanes/done/freeze/nav/card_live), board_state, board_actions, board_menu (menu 12 mục + notice), board_done, board.rs viết lại, view/render nối; root_ops +1 arm OpenWorkspace; i18n p4 +24 key. cargo check sạch.
- TEST: tests/board_p45.rs 11 gpui test + 9 unit xanh. Tiếp: full cargo test + clippy.
- XONG: full test 959 xanh, clippy sạch, report WIN-P4.5-report.md. CHƯA NHÌN.
- VONG1: 6 MED + LOW xong, 966 test xanh, clippy sạch.
