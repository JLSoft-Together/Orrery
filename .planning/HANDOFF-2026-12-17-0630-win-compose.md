# HANDOFF 2026-12-17 06:30 win + compose (máy Windows)

Đợt đêm 16-17/12 theo HANDOFF-0214 (đã chuyển archive). Bản mac `HANDOFF-2026-12-17-0210-mac.md` giữ nguyên.

## Chờ chủ nhân

1. **SỰ CỐ A33:** 02:55 agent MC-H2 cài bản `nonMinifiedRelease` đè app thật `dev.ccm.orrery.remote` 4.1.1 (versionCode 40101, cùng chữ ký 538c, dữ liệu còn). Con thử cài lại bằng `apps/mobile/build/app/outputs/flutter-apk/app-release.apk` thì `INSTALL_FAILED_VERSION_DOWNGRADE` (file đó versionCode 1), đã dừng. Cách phục hồi: build Flutter 4.1.1+40101 ký key 538c rồi `adb install -r`, hoặc dùng file APK 4.1.1 gốc của chủ nhân. Từ sau đó gradle `.benchmark` có suffix riêng, brief bắt aapt2 kiểm package trước mỗi lần cài.
2. **Duyệt ảnh (mọi gói win "CHƯA NHÌN"):** `docs/qa/native/win/1217-sheet.png` (29 scene dark vi). 165 ảnh baseline ở `apps/win/tests/shots/baseline/` (20 MB) CHƯA commit; duyệt xong thì commit (cân ngưỡng Q3 30 MB cộng mac 6,6 MB). Terminal: 60 ảnh chuẩn `apps/win/tests/golden/term/` đã commit, chờ duyệt G5.
3. Soak 8 giờ phone (`apps/android/tool/soak.mjs`, lệnh trong `.planning/mobile-compose/WP-H2-report.md`).
4. MC-H4 cần key ký release trên máy; MC-H5 cutover KHÔNG làm. WP-10.11@win (G5 handoff, khoá Preview) không làm, chờ chủ nhân.
5. QA tay: app debug win mở thử rail, board, compact, đổi tên / ghi chú, inbox, launch (Ctrl+Alt+P switcher, layouts, restore sau tắt không sạch, kéo file vào chọn agent), DiffView inline, terminal (con trỏ, nháy, emoji / CJK).

## Commit đợt (đã push 06:30)

895fe01d MC-H1, 91bf73e4 build/test fix (tree-sitter-scss vendored), 3bb05671 P4.7 rail, 4a3791eb P7.4 DiffView, 8c24119b P4.9 inbox, 26232483 P5.10 launch, 588ef6e9 MC-H2 perf, e2cb56a5 MC-H1b, 5deb2601 WIN-tests-1217, dc61d66d P4.5 board, c4acfeb6 clippy, 71e7ad20 P4.6 compact, 430f48a7 03.10W-a terminal, b19756c0 09.7@win harness, a938ebe6 MC-H1c, d3f73718 WIN-CLEAN-1217, 72437502 docs, fc11ed2c WIN-FIX-1217 (review cuối đợt 1 HIGH + 6 MED + 5 LOW).

## Trạng thái test

- win: `cargo test --locked -j 8 --no-fail-fast` 0 fail, clippy `--all-targets -D warnings` sạch.
- core: host-core, core-vm, term-core, layer-rules xanh; clippy core còn lỗi cũ: host-core `instance.rs:190`, core-vm `diff/inline.rs:69`, term-core `tests/record_hub.rs:7`, core-transcript 3 lỗi, core-http `tests/tap.rs:166`.
- android: `:app:testDebugUnitTest` xanh (1719+), gateway 15 xanh.
- qa-fast còn FAIL ngoài phạm vi: native-arch 2 file (`ffi-swift/vm_dto.rs` 619, `ui-base/theme/generated.rs` sinh tự động), lint-ui-strings 3 lỗi Swift mac, own-timer mac 6, `scripts/golden-export.mjs:258` tự lỗi, android tool test path `F:\F:\...app_en.arb`.

## Việc tiếp (win)

- `node scripts/wp-next.mjs --machine win --no-lag`: còn WP-10.11@win (chờ chủ nhân). Các gói P4.x / P5.10 / P7.4 / 03.10W-a đều `partial`: phần còn thiếu ghi trong `why` của `wp-status.json` và report từng gói (`.planning/native-ui/wp/WIN-*-report.md`), ví dụ P4.9 thiếu INB-007/008/009, NTF-011/012; P4.5 MON-016, fork / star / VS Code; snapshot thiếu git-log, inbox có nháp, card focus, clock tiêm.
- Dọn tiếp: clippy core lỗi cũ, `golden-export.mjs:258`, đường dẫn android tool test, `.code_index/win.md` > 8 KB.

## Luật giữ nguyên

Thiết bị: chỉ package `.dev` trên A33 RFCTB05YJWJ, không đụng `dev.ccm.orrery.remote`, không đụng emulator, không đụng app Orrery đang chạy (4317 / 4419). Cargo trong PowerShell `-j 8`. Không comment code. Không em dash / chấm giữa.
