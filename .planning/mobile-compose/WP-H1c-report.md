# WP-H1c report (sửa 4 lỗi H1b + QA nốt, Galaxy A33)

Trạng thái: DONE. 4 lỗi đã sửa + 3 lỗi mới tìm thấy khi QA cũng đã sửa. Test xanh (1719 test, 1 skipped, 0 fail), `cargo test` gateway 15 xanh.

## 4 lỗi H1b

| Lỗi | Gốc | Sửa | Test |
|---|---|---|---|
| 1. NeedsYou "Cùng sửa ? với ?" | `NeedsItem` thiếu `file` / `peer` (có sẵn ở `InboxRow.pane`) | thêm 2 field + `clashArgs()` (`NeedsModel.kt`), `InboxModule` truyền `pane.file/peer`, `NeedsYouScreen` dùng | `NeedsClashTest` (2) |
| 2. Terminal role chat "Offline, không gõ được" | Hành vi chặn gõ ĐÚNG: host-core `role.rs` `pty.input = Full`, Flutter `terminal_pane.dart` bật ô nhập theo `canFull`. Lỗi chỉ ở placeholder luôn là "Offline" | `InputHint` (Ready / ViewOnly / NeedFull / Offline) ở `TerminalUiState`, `InputBar` hiện đúng lý do | `InputHintTest` (4), `TerminalPaneUiTest.chatPhoneInputSaysNeedFullNotOffline`, sửa `viewOnly...` (placeholder + dòng khoá = 2 chỗ) |
| 3. "Quick commands" chưa dịch | `values-vi/strings_quickcmd.xml` | "Lệnh nhanh". 51 khoá còn lại giống en là thuật ngữ giữ nguyên, khớp Flutter, đưa vào allowlist | `UntranslatedStringsTest` (đỏ trước khi dịch, xanh sau) |
| 4. `qa.act reinstall` xác nhận | host-core: `clear` / `reinstall` trả `needsConfirm` -> phone nhận `confirm.ask`. Gateway giả không hỏi. App có `ConfirmAskDialog` nhưng chỉ gắn trong `WorkspaceScreen`, nên ở màn Máy test (và Branches, mọi màn ngoài Workspace) dialog KHÔNG hiện, chỉ toast "Xác nhận trên điện thoại" rồi treo | Gateway: `qa_confirm()` cho install / clear / reinstall. App: `ConfirmAskDialog` chuyển sang `core/kit`, `ConfirmHost` ở `AppNav` (hiện confirm của mọi máy ở mọi màn), bỏ dialog cục bộ ở `WorkspaceScreen` | `qa_confirm` test gateway (đỏ -> xanh), `ConfirmHostTest` (2) |

## Lỗi mới tìm thấy khi QA (đã sửa)

- **Settings không có lối vào ở Chat home**: Flutter có "Thêm -> Cài đặt" (`chat_home_sheets.dart`), Compose `ChatEntries` không truyền `onSettings`. Thêm `SettingsRoute` + `settingsEntries` + `MoreActions.onSettings`. Trước đó chỉ vào được qua Thêm -> Workspace -> tab Cài đặt (đó là lý do H1b "không tìm được lối vào").
- **Queue B6: hàng nút Hoãn / Bỏ qua / Mở pane nằm dưới thanh 3 nút của hệ thống**, chạm không tới. Thêm `navigationBarsPadding()` ở `QueueStage.kt`. Chưa có test (lỗi layout inset, kiểm bằng máy).
- **Cờ QA gateway**: control `touch` + `write_allowed()` để ép conflict khi lưu file (test đỏ -> xanh).

## Bảng QA nốt (A33, gateway giả, app `.dev`)

| Hàng | Kết quả | Ghi chú |
|---|---|---|
| Lỗi 1 clash text | ĐẠT | Cần bạn + Inbox: "Cùng sửa lib/main.dart với claude api" |
| Lỗi 2 role chat terminal | ĐẠT | ô nhập "Cần quyền full trên máy tính", không còn "Offline" (`docs/qa/compose/H1c/terminal-chat-role.png`) |
| Lỗi 3 "Lệnh nhanh" | ĐẠT | tiêu đề sheet |
| Lỗi 4 reinstall confirm | ĐẠT | dialog "Uninstall and reinstall...?", Cancel gửi `ok:false`, Reinstall gửi `ok:true`, gateway ghi `confirmed qa.reinstall`. `clear` cùng đường, không chạy riêng |
| settings F1 | ĐẠT | tab Cài đặt (bảo mật, thông báo, đi ngủ, giao diện, chọn Chủ đề mở sheet); Chat home Thêm -> Cài đặt sau sửa, BACK về chat home. Không đổi giá trị nào |
| Quỹ đạo B7 | ĐẠT | 7 pane, chip lọc, nhóm theo trạng thái, độ trễ LAN |
| diff C2 | ĐẠT | hunk, số +/-, "Đánh dấu đã xem" lưu và hiện "Đã xem" ở danh sách, vuốt ngang qua file kế (3 / 3) |
| queue B6 | ĐẠT (sau sửa) | vuốt trái = bỏ qua, vuốt phải = `ws.snooze 15` + "Hoàn tác", nút Hoãn (15 phút / 1 giờ) gửi `ws.snooze`. `ws.reply` văn bản / needsAuth CHƯA KIỂM (kịch bản queue chỉ có menu) |
| prompts B9 / G4 | ĐẠT (theo H1b) | chip "Prompt mới / Run tests / Explain diff" vẫn hiện; tạo / xoá / quick command `{branch}` đã đạt ở H1b, không chạy lại |
| git log | ĐẠT | danh sách commit, chi tiết commit (file A / M, +/-) |
| git branch | ĐẠT | list local / remote / tags, tạo branch (`branch.create`), xoá branch qua confirm.ask (sau sửa lỗi 4) |
| git amend | KHÔNG ÁP DỤNG | không có UI amend ở Flutter lẫn Compose (chỉ protocol `git.commit amend?`) |
| conflict khi lưu file | ĐẠT | lưu sau `touch`: banner "File đã đổi trên máy tính", "Chép bản của tôi" / "Tải lại, bỏ phần sửa"; Tải lại về chế độ chỉ đọc |
| danger guard BiometricPrompt / dialog thật | CHƯA KIỂM | máy không có khoá màn hình (app lock phải tắt để QA) |
| push, relay, mDNS, camera QR, share, away, cài APK, update | CHƯA KIỂM | ngoài kịch bản gateway giả (như H1b) |

## Test

`./gradlew :app:testDebugUnitTest :app:assembleDebug -Porrery.abis=arm64-v8a -Dorg.gradle.workers.max=8`: EXIT=0, 1719 test. `cargo test` trong `apps/android/tool/gateway`: 15 xanh. Test đỏ-trước đã chạy cho: `UntranslatedStringsTest`, `qa_confirm`, `write_allowed`. `InputHintTest` / `NeedsClashTest` / `ConfirmHostTest` viết cùng lúc với code (đỏ-trước chỉ ở dạng không biên dịch được).

## File đổi

App (`apps/android/app/src/main/kotlin/dev/ccm/orrery/remote/`): `feature/inbox/api/InboxApi.kt`, `feature/inbox/di/InboxModule.kt`, `feature/needsyou/domain/NeedsModel.kt`, `feature/needsyou/ui/NeedsYouScreen.kt`, `feature/terminal/ui/{TerminalInput,TerminalPaneScreen,TerminalPaneViewModel}.kt`, `feature/queue/ui/QueueStage.kt`, `feature/chat/di/ChatEntries.kt`, `feature/workspace/ui/WorkspaceScreen.kt`, `core/nav/AppNav.kt`; mới: `core/kit/ConfirmAskDialog.kt` (chuyển từ workspace/ui), `core/nav/ConfirmHost.kt`, `feature/settings/api/SettingsRoute.kt`, `feature/settings/di/SettingsEntries.kt`; `res/values-vi/strings_quickcmd.xml`.
Test: `UntranslatedStringsTest`, `NeedsClashTest`, `InputHintTest`, `ConfirmHostTest`, sửa `TerminalPaneUiTest`, `WorkspaceShellTest` (import).
Gateway: `src/extra.rs`, `src/viewer.rs`, `src/world.rs`, `src/control.rs`.
Screenshot: `docs/qa/compose/H1c/` (terminal-chat-role, diff, branch-confirm-missing (bản lỗi trước sửa), queue-buttons, file-conflict).

## Lưu ý máy / rủi ro

- Lần cài thứ 2 và 3 tôi chạy `adb install` trước khi in kết quả aapt2 trong cùng lệnh (cùng file `app-debug.apk` đã kiểm là `dev.ccm.orrery.remote.dev` ở lần trước); các lần sau kiểm rồi mới cài, có điều kiện chặn.
- `pm clear` chỉ chạy cho `dev.ccm.orrery.remote.dev` (gateway state mới nên phải ghép lại), khoá app của `.dev` tắt qua "Tắt khoá app" vì máy không có khoá màn hình. Bản thật `dev.ccm.orrery.remote` không đụng.
- `ConfirmHost` lấy confirm của máy đầu tiên có ask; nếu nhiều máy cùng hỏi, hiện lần lượt. Lỗi mạng khi trả lời bị nuốt (dialog vẫn còn tới hết TTL 60s), chưa có toast.
- Các màn khác chưa có `navigationBarsPadding` có thể che nội dung dưới thanh 3 nút (Chat home, Workspace list chạy xuống dưới nav bar); chưa soát toàn app.

## Dọn máy

`adb reverse` đã gỡ, gateway tắt, `/sdcard/ui.xml` xoá, `.dev` force-stop, màn tắt. Setting máy không đổi (screen_off_timeout 600000, font_scale 1.0).

## Commit message đề xuất

```
fix(android): needs-you clash text, terminal input hint by role, vi quick commands title, app-wide host confirm dialog, settings entry from chat home, queue buttons above nav bar; gateway qa confirm and file conflict knob (MC-H1c)
```

## Vòng 1 review

- MED 1: `ConfirmHost` hiện lại toast lỗi qua `confirmFailure()` (`RemoteCommandException` -> `errorMessage(code, role)`, lỗi khác -> internal) với `OrreryToastHost` riêng.
- MED 2: `ConfirmAskDialog` nhận `scope`, khoá `answering` theo (machineId, cid); `machineId` bắt một lần trong lambda `onAnswer`.
- LOW: xoá `WorkspaceViewModel.answerConfirm`, `WorkspaceSource.answerConfirm`, `WorkspaceUi.confirms` và test cũ; thêm `ConfirmFailureTest` (4) cạnh `ConfirmHostTest`. `clashArgs` dùng basename của file. `QueueStage`: parent (`QueueScreen`) không pad inset, nên chỉ pad 1 lần (QA máy nút ở y=2153). Gateway: `fs_touched` theo path, `touch [path]`, test đỏ -> xanh.
- Test: `:app:testDebugUnitTest` EXIT=0; gateway `cargo test` 15 xanh. Chưa cài lại máy (không đổi hành vi nhìn thấy ngoài toast lỗi).
