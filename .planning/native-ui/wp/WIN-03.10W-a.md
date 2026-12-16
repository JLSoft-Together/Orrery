# WP-03.10W-a Terminal Win: vẽ GPUI

- Mục tiêu: theo SPEC-03 dòng 476: `apps/win/src/term/{element,paint,cache,font}.rs`: grid, damage (chỉ vẽ lại dòng đổi), cache dòng (shaped line), font fallback (CJK, emoji, Nerd Font), con trỏ (block / bar / underline, nháy, unfocused hollow), theme (ANSI 16 + 256 + truecolor, bold-bright, dim, inverse, underline / undercurl, selection), ảnh chuẩn 30 case grid parity.
- Spec: SPEC-03-terminal.md mục vẽ (tìm "03.10W-a", "paint", "damage") + S1 mục 2, 7 (`spikes/native/s1-term-win/REPORT.md`, có số đo spike). Mac đã làm: `MAC-03.10M-a-report.md` (đối chiếu case + fixture dùng chung `term-core`).
- Khởi điểm: `apps/win/src/term/{paint.rs,rows.rs,view.rs,marks*.rs}` có từ SKELETON. Audit trước, viết bảng có / thiếu đầu report, tách theo file spec, không viết lại phần đã đúng. Fixture / grid model lấy từ `term-core` (dùng chung mac), không viết bản thứ 2.
- Phạm vi: `apps/win/src/term/*` (trừ input / ime / select / keys / pane_input: gói 03.10W-b), test `apps/win/tests/term_paint*.rs`, ảnh chuẩn `apps/win/tests/golden/term/` (hoặc nơi WIN-09.7 snapshot dùng, xem `WIN-09.7-report.md`).
- Cấm: features/*, app/*, Cargo.toml/lock (cần crate mới thì ghi report), wp-status.json, PROGRESS.md.
- Hiệu năng: S1 có ngân sách frame / RAM; không clone grid mỗi frame, không shape lại dòng không đổi. Đo bằng bench / test thời gian có sẵn trong spike nếu có.
- Lệnh (PowerShell): `cd apps/win; cargo test --locked -j 8 --no-fail-fast` + `cargo clippy --locked -j 8 --all-targets -- -D warnings`. Ổ F kiểm > 20 GB.
- Nhìn thấy được: có: ảnh chuẩn 30 case (dark + light) là bằng chứng; chủ nhân duyệt (cổng G5).
- Report: `.planning/native-ui/wp/WIN-03.10W-a-report.md`.

## Nhật ký
- 2026-12-17 AUDIT: đọc paint/rows/view + term-core fixture 30 case + palette; thiếu: font fallback CJK/emoji/Nerd + tắt ligature, cursor shape/blink/hollow, bold-bright, strikeout, undercurl, underline color, damage, LRU 2000, force width sai với dấu tổ hợp, lineHeight 1.4 lệch spec 1.25.
- 2026-12-17 CODE: thêm term/{font,cache,element}.rs, sửa rows/paint/view/session; test tests/term_paint.rs (parity 30 fixture text + style) + term_paint_gpui.rs (7) xanh. Clippy crate vỡ ở window/frame.rs + tests/board_p45.rs (không phải file gói này).
- 2026-12-17 NHÌN: tests/term_paint_shots.rs (feature qa-shot, ignore) chụp 30 case x orrery-dark/light vào tests/golden/term; đang build qa-shot. .code_index/win.md thêm dòng Terminal vẽ.
- 2026-12-17 ẢNH: 60 ảnh tests/golden/term (dark+light) chụp xong, kiểm script ok; report nháp đã ghi; đang chạy full cargo test.
- 2026-12-17 XONG: full cargo test 1009 pass 0 fail; clippy sạch ở term/*, crate còn đỏ do window/frame.rs, tests/board_p45.rs, features/orbit (ngoài gói). Report WIN-03.10W-a-report.md.
- 2026-12-17 VÒNG 1: sửa 4 MED + 4 LOW, test 1016 pass, clippy exit 0, ảnh đổi 0/60.
