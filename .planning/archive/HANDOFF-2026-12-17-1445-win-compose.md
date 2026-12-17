# HANDOFF 2026-12-17 14:45 win + compose (máy Windows)

Đợt ngày 17/12, tiếp HANDOFF-0630 (đã chuyển archive). Bản mac `HANDOFF-2026-12-17-0210-mac.md` giữ nguyên. Chủ nhân chuyển sang máy Windows khác làm tiếp: `git pull` rồi đọc file này.

## Chờ chủ nhân

1. A33 RFCTB05YJWJ là máy test: được gỡ / cài mọi package, kể cả `dev.ccm.orrery.remote` (chủ nhân chốt 17/12, không cần phục hồi bản 4.1.1).
2. Sheet ảnh win `docs/qa/native/win/1217-sheet.png` đã duyệt; 165 ảnh baseline đã commit (0d8f3a86). 60 ảnh golden terminal `apps/win/tests/golden/term/` vẫn chờ duyệt G5.
3. Soak 8 giờ phone (`apps/android/tool/soak.mjs`, lệnh trong `.planning/mobile-compose/WP-H2-report.md`).
4. MC-H4 cần key ký release; MC-H5 cutover KHÔNG làm; WP-10.11@win (G5 handoff, khoá Preview) chờ chủ nhân.
5. QA tay app debug win: inbox (Gửi text kèm Enter, nút menu, phím M), launch (template, Recent, chip account, cảnh báo limit, switcher MRU, kéo file vào), cùng các mục cũ (rail, board, compact, DiffView, terminal).

## Commit đợt này (đã push)

0d8f3a86 baseline 165 ảnh, 88a6a28e CORE-CLEAN-1217 (clippy core sạch, golden-export chạy vitest bằng node, path arb android tool), a743e405 WEB-GOLDEN-1217 (`.gitattributes` fixture eol=lf + test chuẩn hoá CRLF), 85db03f4 WIN-P4.9b inbox, 28d39e8f WIN-P5.10b launch, e391fac8 wp-status, cộng commit index + handoff cuối đợt.

## Bảng WP

| WP | Trạng thái | Model | Review | Ghi chú |
|---|---|---|---|---|
| CORE-CLEAN-1217 | ĐẠT | sonnet | main đọc diff | `#[allow]` có lý do trong report |
| WEB-GOLDEN-1217 | ĐẠT | sonnet | main đọc diff | nguyên nhân core.autocrlf, không `-u` snapshot |
| WIN-P4.9b | partial | sonnet | opus: 1 HIGH 2 MED 4 LOW, sửa hết | còn NTF-011/012, chip popover, toast menu trong app |
| WIN-P5.10b | partial | sonnet | sonnet: 1 HIGH 4 MED 5 LOW, sửa hết | còn LCH-007, LCH-008, yêu thích; account đổi pick global của provider |
| INDEX-1217 | ĐẠT | haiku | index-check 0 lỗi | thêm win-launch.md, win-inbox.md; tách 9 file > 8 KB |

## Trạng thái test (14:00)

- win: `cargo test --locked -j 8 --no-fail-fast` 0 fail; clippy `--all-targets -D warnings` sạch (main bỏ import thừa `PaletteKind` ở `tests/ui_round6.rs`).
- core: `cargo clippy --workspace --all-targets -D warnings` sạch; host-core + core-vm test 0 fail.
- web: `vitest run src/golden` 343 pass.
- android: unit + gateway xanh (từ đợt trước, đợt này không đổi Kotlin; chỉ sửa `apps/android/tool/tool.test.mjs`, node --test 7 pass).

## Việc tiếp (win)

- NTF-011/012: toast OS có ô gõ trả lời. Cần `host/bridge.rs::notification` map `Notice.reply` sang `Notification` / `ReplyUi`, `vm/notify.rs` thêm trường reply, `os/win/toast.rs` dùng `toast_xml_with` + parse `userInput`, gọi `host_core::facade::notice_reply`. Gõ vào pane: model opus.
- LCH-007 (resume list), LCH-008 (hàng mở nhanh): thiếu host action trên win.
- P4.5 board: MON-016 diff lượt gần nhất, fork / star / VS Code. P7.4 DiffView: chọn text mức ký tự. P4.7 rail: RAIL-015/016/020/021.
- Snapshot harness: thiếu scene git-log, inbox có nháp / có menu, card focus, hover; giờ tương đối chưa tiêm clock.
- qa-fast còn FAIL ngoài phạm vi: native-arch `ui-base/theme/generated.rs` (sinh tự động) + `apps/win/src/vm/model.rs` 303 dòng (max 300, tách 1 phần); `vm_dto.rs` đã tách (FFI-SPLIT-1217), lint-ui-strings 3 lỗi Swift mac, own-timer mac 6.

## Lưu ý máy

- Ổ F máy này từng đầy (còn 70 MB) vì `apps/core/target` 175 GB; main đã xoá `debug/incremental` và `deps` cũ hơn 2 ngày. Máy mới: canh dung lượng ổ chứa repo khi chạy cargo cả workspace.
- Cargo trong PowerShell `-j 8` (Git Bash `link` che link.exe). Job nền PowerShell nối nhiều lệnh cargo có lần không báo về dù đã chạy xong: kiểm log + tiến trình, đừng đợi mãi.

## Luật giữ nguyên

Không đụng emulator 127.0.0.1:*, không đụng app Orrery đang chạy (4317 / 4419). Không comment code. Không em dash / chấm giữa. Không trailer trong commit. Tối đa 3 agent cùng lúc; opus cho terminal / gõ vào pane / crypto / concurrency / review cuối đợt.
