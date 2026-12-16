# WP-H1b report (Compose Android QA với fake gateway)

Trạng thái: PARTIAL. Gateway giả đầy đủ + QA 12 hàng trên Galaxy A33 (RFCTB05YJWJ, app `.dev`); 3 lỗi sản phẩm sửa tại chỗ.

## Gateway giả (`apps/android/tool/gateway/`)

Crate Rust `orrery-fake-gateway`, dùng `core-remote-proto` (path `../../../core/crates/core-remote-proto`), `cargo test`: 13 xanh.

Chạy: `cd apps/android/tool/gateway && cargo run -- --jpeg <ảnh.jpg> --state <gw-state.json>` (in 1 dòng JSON có `qr`).
Ghép: `adb reverse tcp:47811 tcp:47811`, rồi `am start -n dev.ccm.orrery.remote.dev/dev.ccm.orrery.remote.MainActivity -e pairQr <qr>`.

Cờ: `--port` (47811), `--control` (47812), `--exp`, `--role v|c|f`, `--jpeg`, `--state` (giữ khoá + thiết bị, restart không mất ghép).
Control TCP 47812: `role <v|c|f>`, `event <json>`, `ask <pane>`, `settle <pane>`, `snapshot`, `clip <text>`, `drop`, `restarting`, `log [n]`, `clipboard`, `status`.
Phủ lệnh: ws.*, pty.*, chat.*, queue (menu/snooze/reply), prompts.list/save/delete, checklist.get/toggle/run, clip.push, fs.* (list/read/write/put), git.*, log.*, branch.*, run.*, machine.state, pipeline.get, qa.devices/shot/act, confirm.*, push.register. Role gate port từ host-core `role.rs`.
Kịch bản: 7 pane (claude idle, codex hỏi permission, claude api hỏi menu, shell, claude lib working + clash, failed, done), 2 tab, 3 quick command.

## Bảng 20 hàng

| Hàng | Kết quả | Ghi chú |
|---|---|---|
| role gate, danger guard (B5) | ĐẠT một phần | view/chat/full đúng (ẩn Thêm ảnh, chặn `!`, khoá ô nhập, phím mũi tên). Rule danger parse ĐẠT; BiometricPrompt/dialog thật CHƯA KIỂM (máy không khoá màn, NotAvailable = pass) |
| deep link (D3) | ĐẠT | `orrery-remote://m/<id>/testdev` với `-p .dev` mở thẳng Máy test |
| inbox (D4, G5) | ĐẠT | nhóm, clash text đúng. LỖI nhỏ: màn Cần bạn hiện "Cùng sửa ? với ?" (`NeedsYouScreen.kt:127` hardcode, `NeedsItem` thiếu field) |
| Trạng thái các máy (E2) | ĐẠT | machine.state parse, ws.handoff gửi đúng |
| settings (F1) | CHƯA KIỂM | không tìm được lối vào trong thời gian QA |
| Quỹ đạo / monitor (B7) | CHƯA KIỂM | gateway có dashboard snapshot, chưa duyệt UI |
| queue (B6) | ĐẠT một phần | ws.menu (đếm 4 xuống 3) + ws.snooze OK; ws.reply văn bản, needsAuth chưa thử |
| media, clip, checklist (B8) | ĐẠT một phần | checklist get/toggle/run OK sau fix (Run "Đang chạy" rồi "Đạt"); clip, fs.put/ảnh CHƯA KIỂM (chưa thử) |
| prompts (B9, G4) | ĐẠT | chip, tạo (prompts.save), xoá có xác nhận (UI biến mất); quick command ghim + `{branch}` mở rộng thành `git checkout main` + `\r` |
| viewers C1 (explorer, file, edit) | ĐẠT | list, đọc, sửa + lưu (fs.write base ok). Conflict CHƯA KIỂM |
| diff C2 | CHƯA KIỂM | chưa mở |
| git C3 | ĐẠT một phần | stage/unstage, discard có xác nhận + gửi, commit OK sau fix IME. Amend, branch, log CHƯA KIỂM |
| run C4 | ĐẠT | configs/devices, start, log, Dừng (stopped). Highlight crash CHƯA KIỂM |
| testdev, pipeline (E1, E2) | ĐẠT | qa.devices, qa.shot hiện ảnh, qa.act reinstall gửi (gateway không bật confirm cho reinstall); pipeline + ws.merge OK |
| push (D1, D2) | CHƯA KIỂM | cần Firebase |
| share (D5), away/sleep (D4) | CHƯA KIỂM | |
| cài APK (E3), update (F3) | CHƯA KIỂM | |
| security (F2) | CHƯA KIỂM | BiometricPrompt/FLAG_SECURE cần khoá màn |
| relay, mDNS, camera QR | CHƯA KIỂM | gateway giả không có |

Tổng (gộp theo hàng bảng): 8 ĐẠT / 0 LỖI chặn (1 lỗi nhỏ cosmetic) / 12 CHƯA KIỂM hoặc một phần.

## Lỗi sản phẩm tìm thấy

1. **Crash mở terminal** `PatternSyntaxException` (`QuickCmd.kt:10`, ICU không chấp nhận `}` chưa escape). Đã sửa `\}`. JVM test không bắt được. Đã xác minh trên máy.
2. **Ô commit bị bàn phím che** (`ChangesParts.kt`, CommitBar). Thêm `.imePadding()`. Đã xác minh.
3. **Checklist không có lối vào**: `DefaultToolRoutes` thiếu `ViewerTool.Checklist` (`ViewersEntries.kt`). Đã thêm route; menu hiện "Checklist trước khi merge" khi có cap.

Cần WP riêng:
- NeedsYou "Cùng sửa ? với ?" (`NeedsYouScreen.kt:127`, `InboxApi.kt` `NeedsItem`).
- Terminal role chat hiện "Offline, không gõ được" dù máy online (`TerminalInput.kt:94`).
- Tiêu đề "Quick commands" chưa dịch trong `values-vi/strings_quickcmd.xml`.
- `qa.act reinstall` không hỏi xác nhận ở gateway giả; cần đối chiếu host-core.

## Test

`./gradlew :app:testDebugUnitTest :app:assembleDebug -Porrery.abis=arm64-v8a` xanh (EXIT=0) sau 3 sửa. `cargo test` gateway 13 xanh. Screenshot: `docs/qa/compose/H1b/` (prompt-editor.png, changes.png).

## File đổi

- `apps/android/app/src/main/kotlin/dev/ccm/orrery/remote/feature/quickcmd/domain/QuickCmd.kt`
- `.../feature/viewers/ui/changes/ChangesParts.kt`
- `.../feature/viewers/di/ViewersEntries.kt`
- Mới: `apps/android/tool/gateway/`, `.planning/mobile-compose/WP-H1b*.md`, `docs/qa/compose/H1b/`

## Dọn máy

adb reverse đã gỡ, gateway tắt, `/sdcard/ui.xml` xoá, màn tắt. Setting máy không đổi (screen_off_timeout 600000, font_scale 1.0). `.dev` còn cài; bản thật `dev.ccm.orrery.remote` không đụng.

## Commit message đề xuất

```
feat(android): fake gateway tool for device QA; fix terminal crash on ICU regex, commit bar under IME, checklist route (MC-H1b)
```
