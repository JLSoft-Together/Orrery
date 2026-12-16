# WP-08.P4.6 Win: compact, command panel, card focus (đổi tên, ghi chú), banner

- Mục tiêu: chế độ compact (cửa sổ nhỏ), command panel, card focus (đổi tên session, ghi chú), banner đủ parity dòng spec WP-08.P4.6, khớp mac (`apps/mac/Sources/FeatureMonitor` hoặc tương đương, commit 6c318967 board group by agent via ffi lanes, report `MAC-P4.10-11b-report.md`).
- Spec: SPEC-08a bảng P4.6 dòng WP-08.P4.6, ma trận P4.1 (MON-*, CMP-*, CMD-*, BNR-*, ghi chú), E2E P4.4. Model compact / command panel là core-vm `derive/{compact,quota,phone_chip}.rs` (WP-02.19): dùng lại, không viết bản thứ 2.
- Khởi điểm: `apps/win/src/features/orbit/*` (board vừa xong ở commit dc61d66d, report WIN-P4.5-report.md), `apps/win/src/app/{banners.rs,root_modes.rs}` có từ SKELETON. Audit trước: bảng mã spec có / thiếu đầu report, chỉ viết phần thiếu.
- Phạm vi: `apps/win/src/features/orbit/*`, `apps/win/src/app/{banners,root_modes}.rs`, test `apps/win/tests/compact_p46.rs`. i18n: thêm key vào `apps/win/i18n/p4/{en,vi}.json` (đã nạp; gói inbox có thể vừa thêm key `inbox.*` ở đó, giữ nguyên key của họ, chỉ thêm `compact.*` / `cmd.*` / `note.*` / `banner.*`). Cần sửa `apps/win/src/app/*` thì tối thiểu, ghi rõ trong report.
- Cấm: apps/win/src/term/* (gói terminal đang chạy), features/{inbox,launch,rail,changes}/*, `wp-status.json`, `PROGRESS.md`, `.code_index/_meta.md`, Cargo.toml/lock, `ui/i18n.rs`.
- Lệnh tự kiểm (PowerShell): `cd apps/win; cargo test --locked -j 8 --no-fail-fast` + `cargo clippy --locked -j 8 --all-targets -- -D warnings`. Toàn bộ đang xanh (966 pass) trước gói này.
- Nhìn thấy được: có. Snapshot / app debug chạy được thì chụp dark + light vào `docs/qa/native/win/P4.6/`; không thì CHƯA NHÌN.
- Thêm (nợ từ P4.5): session trùng id trên 2 máy: `OrbitEvent::OpenSession`, `toggle_pin`, `snooze`, `vm::board::board` khoá theo id (test `known_limit_pin_is_keyed_by_id_only` trong `tests/board_p45_r1.rs`). Đổi sang khoá `(machine, id)` (dùng `SessionRef` nếu có), sửa test đó thành test xanh. Được sửa `apps/win/src/vm/board*.rs`, `vm/pins*`, root nối event.
- Report: `.planning/native-ui/wp/WIN-P4.6-report.md`.

## Nhật ký
- Bước 1 (nợ khoá (machine,id)): xong code. pin_key + toggle_pin_of, board()/OrbitData.snoozed theo SessionRef, OrbitEvent::OpenSession/ViewDiff(SessionRef), CommandRow.machine, tree::apply_pins theo máy; test known_limit đổi thành xanh. Chờ cargo test.
- Bước 2: compact view thật (compact.rs + compact_model.rs dùng core_vm derive::compact), rename inline + note popover (edit.rs), signals card focus (signals.rs), banner port '+N'; i18n p4 compact.* note.* card.signal.* banner.more. Chờ test.
- Bước 3 (test): `cargo test --locked -j 8 --no-fail-fast` 1009 pass / 0 fail (49 suite, +11 `compact_p46`, +1 test (machine,id)); clippy sạch phần mới, còn 1 lỗi cũ `clippy::unnecessary_filter_map` ở `src/window/frame.rs:36` (ngoài phạm vi, không do gói này).
- Bước 4 (nhìn): CHƯA NHÌN (không chạy app debug, không chụp snapshot).
- Report: `.planning/native-ui/wp/WIN-P4.6-report.md`.
