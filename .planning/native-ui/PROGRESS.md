# PROGRESS: đổi engine UI sang native (GPUI Windows, SwiftUI macOS)

Nhật ký chạy dần, mới nhất ở cuối. Trạng thái từng WP: `wp-status.json`. Lịch sử: tra bằng rg trong `progress/`, không đọc cả file.

## Tóm tắt hiện tại

- Handoff: `.planning/HANDOFF-2026-12-18-0815-win.md`. Nhánh `feat/push-phone-fixes`. `origin/master` = `2060ef86` (push 07:01 18/12). `master` local = `1bf71f6b` (lượt 21 xanh), CHƯA push: cần chủ nhân cho phép.
- Mục tiêu: UI native giống hệt Orca (`SPEC-12`). OP1..OP9, OP11A, OP11B đã commit; còn OP10 (soát parity + ảnh).
- Kế: xem ảnh, OP10, rồi các gói G trong `GAP-win-native.md`.

## Lưu trữ

| File | Nội dung |
|---|---|
| `progress/PROGRESS-2026-12-09_16.md` | 09/12 tới trước phiên chiều 17/12: spec, G0, P0, P1, spike, WP-01, WP-02, WP-06.0 |
| `progress/PROGRESS-2026-12-17_18.md` | 17/12 chiều tới 18/12 08:00: WIN-*, OP1..OP11, REOPEN18, DATA17, FIRSTRUN19, lượt 16..21, push 07:01 |

## Phiên 2026-12-18 08:15 (sau HANDOFF-0815)

- [x] 08:15 Handoff mới: `.planning/HANDOFF-2026-12-18-0815-win.md`.

## Phiên 2026-12-18 chiều (tiếp HANDOFF-0815)

- [x] Việc lẻ: bỏ `RailEvent::Open{Inbox,Orbit,Settings}` (không nơi nào emit), nút quay lại Cài đặt dùng `Icon::ArrowLeft` (asset mới `arrow-left.svg`), `Size::SETTINGS_NAV` 200 -> 256 (Orca `w-64`).
- [x] `.code_index`: cập nhật theo report OP3, OP5..OP9, OP11A/B, DATA17, FIRSTRUN19 (mới `win-shell.md`, `win-workspace.md`, `lookup-native-win.md`); index-check 0 lỗi.
- [ ] OP10 (opus) đang chạy: brief `wp/ORCA-OP10.md`, ảnh ra `.jin/shots-op10/`.
- [x] OP10 xong: `tests/orca_parity{,_parts}.rs` 10 test, 110 ảnh neutral ở `.jin/shots-op10/`, 14 lệch trong `wp/ORCA-OP10-report.md`.
- [x] Sửa lệch nhỏ OP10: #1 ô chat hiện khoá thô (`chat.rs`), #2 palette kéo tới đáy (`root_view.rs` `items_start`) + chân palette 36 (`FOOT_LINE`), #7 chân dialog nút dồn phải (`kit/dialog.rs`), #10 chip "@ @ file", #12 nhóm Cài đặt viết hoa; test mới `tests/i18n_keys.rs` (khoá viết cứng phải có trong catalog). 22 bộ 1257 xanh + parity xanh, clippy sạch.
- [ ] ORCA-FIX10A (opus: header hẹp #3, dải tab lên titlebar #6) và ORCA-FIX10B (sonnet: #5 #8 #9 #11 #13 #14) đang chạy.
- Còn: #4 sidebar phải (gói riêng), lệch cũ OP5..OP11B liệt kê cuối report OP10.
