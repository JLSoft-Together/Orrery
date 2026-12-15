# WP MC-B4b report: feature/chat gửi (composer, ask, stop, danger, row reply, reconnect strip)

Worktree `.claude/worktrees/mc-b4b`, nhánh `wp/mc-b4b`. Chưa commit.
`./gradlew -Porrery.skipRust=true :app:testDebugUnitTest :app:verifyRoborazziDebug :app:assembleDebug` xanh: 758 test toàn app, 0 fail (WP này thêm 40 test + 8 ảnh Roborazzi).

## File mới (dưới `app/src/main/kotlin/dev/ccm/orrery/remote/`)

- `core/kit/RoundButton.kt` (`OrreryRoundButton`, `RoundTone`), `core/kit/OrreryRing.kt` (`OrreryRing`, vòng context %). Ảnh `kit_round_{light,dark}_en`.
- `feature/chat/domain/ChatOutbox.kt` (`OutboxItem`, `OutboxState`, `dropEchoed`, `shellBlocked`, `sendable`), `RowMenu.kt` (`rowMenuPlan`, `cutMenuLabel`, max 3 lựa chọn, nhãn cắt 24).
- `feature/chat/data/ChatSender.kt`: outbox trong bộ nhớ (sending / sent / unsent), `ws.send {paneKey, text, authed?}`, echo drop theo `seen`, TTL 20 s, `needsAuth` hỏi lại đúng 1 lần.
- `feature/chat/ui/`: `ChatSendScreen` (`ChatFullScreen`, `ChatFullNav`, ráp slots), `ChatComposer` (`ComposerActions`, `ComposerSlots` = chỗ cắm B8: leading / trailing / strip), `ChatAsk` (`AskCard`, `WaitCard`, `SentLine`), `ChatOutboxItems` (`OutboxBubble`), `ChatHeader` (`ChatHeader`, vòng context từ 70%), `ChatReconnect` (`ReconnectStrip`), `ChatSheets` (session sheet, plus sheet), `ChatRowReply` (`RowMenuReply`), `ChatHomeSend` (`ChatHomeFull`).
- `feature/workspace/api/PaneActionsRoute.kt`, `feature/workspace/ui/PaneActionsScreen.kt`.

## Sửa file có sẵn (hunk)

- `feature/chat/domain/ChatWorkspace.kt`: `ChatPane.menu: RemoteMenu?` (parse bằng `RemoteMenu.parse`).
- `feature/chat/ui/ChatViewModel.kt` viết lại (~200 dòng): thêm `sender`, `stopper`, `answerer`, `danger`, `submit`, `resend`, `discard`, `stop`, `answer`, `openShell`, `outbox`, `sent`, `busy`, `opens`; tham số cuối có default nên test B4a không đổi.
- `ChatUi.kt`: `ChatUi.rules` (DangerRules từ hello, cache theo identity). `ChatScreen.kt`: tham số `listState`. `ChatList.kt`: `ChatListSlots.pending`. `ChatHomeViewModel.kt`: `answerer`, `answer`, `sentRows`, `busy`.
- `feature/chat/di/ChatEntries.kt`: dùng `ChatFullScreen` / `ChatHomeFull`, `onLongPress` -> `PaneActionsRoute`, `onSwitch` qua `machineHomeRoute`.
- `feature/chat/api/ChatHomeRoute.kt`: thêm `machineHomeRoute(machineId, chatEnabled)` (chat -> `ChatHomeRoute`, còn lại `WorkspaceRoute`).
- **Home (1 hunk)** `feature/home/di/HomeEntries.kt`: `onOpen` gọi `navigator.go(machineHomeRoute(id, graph.host.find(id)?.store?.view?.value?.chatEnabled == true))`; thay import `WorkspaceRoute` bằng `machineHomeRoute`.
- **Workspace (2 hunk)** `feature/workspace/di/WorkspaceEntries.kt`: thêm `entry<PaneActionsRoute>` (+2 import); `onSwitch` dùng `machineHomeRoute(...)`. Không đụng `WorkspaceTab.kt`, `WorkspaceScreen.kt`, `WorkspaceSlots.kt` (B6 đã sửa các file này, không xung đột).
- **Terminal (5 hunk, danger input line)**: `domain/PaneContext.kt` thêm `rules: DangerRules`; `data/PaneSource.kt` điền rules từ hello (cache theo identity); `ui/TerminalPaneViewModel.kt` thêm `danger`, `submitLine` kiểm luật (khớp luật -> hỏi, Cancel giữ chữ, Confirm gửi 1 lần rồi `clearTick+1`, chặn bấm lần 2), `TerminalUiState.clearTick`; `ui/TerminalInput.kt` `InputBar(clearTick)` xoá ô khi tick đổi; `ui/TerminalPaneScreen.kt` thêm `DangerConfirmHost(vm.danger)` và truyền `clearTick`.
- Không sửa `remote/command/**`, `feature/actions/**`, `AppGraph.kt`, `AppNav.kt`.
- Test fixture: `ChatFixtures.kt` thêm `paneJson(menu=)` và `menuJson`.

## Hành vi

- Composer: nhiều dòng (max 5 dòng, 2000 ký tự), gửi qua `vm.submit`: trim, role view chặn (toast), role chat + dòng `!` toast `role_need_full_shell`, danger check, rồi `ws.send`. Cancel danger giữ nguyên chữ, không gửi. Chữ chỉ bị xoá khi đã được chấp nhận. Chip gợi ý chỉ hiện khi chat rỗng, bấm gửi ngay (qua cùng đường danger). Cuộn về tin mới nhất sau khi gửi. Nút Stop thay Send khi pane đang chạy và ô rỗng.
- Tin gửi lỗi (offline, lỗi server) giữ trong outbox ở trạng thái "Chưa gửi" + nút "Gửi lại". Không persist (MC-G1 / G2).
- Ask card: hiện khi pane có menu (`ws.menu` chỉ chạy từ cú bấm của chủ nhân). Bấm mục thường -> `MenuAnswerer` (undo 3 s bằng toast có nút Undo đặt ngay trên composer) -> `ws.menu {paneKey, sig, index}` -> dòng "Đã gửi X". Đang chờ undo thì bỏ qua bấm tiếp (tránh `PromptGate` thay lời hỏi cũ). Menu đổi `sig` hoặc mất mạng trong lúc chờ thì không gửi. Mục `other` hoặc checkbox / submit mở terminal (không tự trả lời). Pane asked không có menu -> `WaitCard` + nút mở terminal.
- Stop: qua `StopController` (có hộp xác nhận của B5), cần role chat.
- Header: back, glyph + title, rail + project, "Không có mạng" khi offline, vòng context từ 70%, nút More. Sheet Session: View terminal (agent), Pane actions (`PaneActionsRoute`), Tools (ẩn, chờ MC-C). Sheet Plus: New shell (`ws.open`, đợi pane 8 s rồi mở) và View terminal.
- Reconnect strip: `CalmTracker` (grace 3 s) + `ConnectionBanner`, thêm dòng "Đã nối lại" 1.6 s.
- Inbox row: `RowMenuReply` (<= 3 lựa chọn đơn giản inline, còn lại nút "Reply" mở chat), cùng undo 3 s. Long press hàng -> pane actions (`PaneActionsRoute`, dùng `PaneActionsHost` của workspace; Stop đợi hộp xác nhận xong mới đóng màn).
- Điều hướng: Home mở máy / đổi máy -> `ChatHomeRoute` nếu hello có `chat >= 1`, ngược lại `WorkspaceRoute`. Quy tắc agent + chatEnabled -> chat, còn lại terminal đã có từ B1 / B4a.
- Mở file từ FilesCard: toast `workspace_soon_body` (viewer là MC-C).

## Test

- `ChatSenderTest` (11, giờ ảo), `ChatViewModelSendTest` (13: payload, offline thành unsent + resend, view role, bang line, danger cancel / confirm / safe, needsAuth 1 lần, "không gửi nếu không bấm" khi menu đứng yên 60 s + đổi feed, undo 3 s, undo, bấm lần 2, stop), `RowMenuTest` (6, port `inbox_reply_test`), `ChatSendUiTest` (6 Robolectric: gửi, view role khoá, danger cancel giữ chữ, danger confirm authed, chip, ask card chỉ hiện undo sau cú bấm), `TerminalDangerTest` (3).
- Roborazzi: `chat_send_{light,dark}_en`, `chat_send_light_vi`, `kit_round_{light,dark}_en`. Chưa xem ảnh bằng mắt (hook giới hạn ảnh), chỉ `verifyRoborazziDebug`.

## Emulator

AVD tự bật, pair `fake_gateway` bình thường. Xong: Home thấy "Fake Desktop", mở máy vào Workspace (gateway không có `chat` trong hello nên đúng là không vào chat home), mở pane claude vào terminal, thanh nhập hiện (role view của gateway giả nên khoá). KHÔNG verify được: chat screen, composer, ask card, danger terminal (gateway giả không có dữ liệu chat, không có `dangerRules`, role view). Đã dựa vào test JVM / Robolectric. Đã tắt emulator + gateway, gỡ reverse, xoá `.jin/qa/adhoc/*`, không giữ ảnh.

## Khác Flutter

- "Gửi bị khoá khi offline": Flutter chỉ khoá composer theo role, không theo link; con làm đúng vậy. Offline gửi thì thành "Chưa gửi" + Gửi lại. Nếu chủ nhân muốn khoá cứng khi offline, đổi `enabled` trong `ChatSendScreen.kt` (1 dòng).
- Stop có hộp xác nhận (B5), Flutter gửi ngay. Danger dùng dialog xác nhận trong app (chưa có app lock), chặt hơn Flutter.
- Undo menu là toast phía trên composer, không phải thẻ inline có thanh đếm ngược. Mục menu checkbox / submit mở terminal, Flutter gửi `ws.menu`.
- Không có: chỉ báo độ trễ chậm (chưa có latency trong Kotlin), terminal nhúng trong chat (chuyển sang `TerminalRoute`), chat machine sheet riêng (dùng `MachineSwitchSheet` của B4a), nút pair / manage trong sheet máy, Tools / viewer (MC-C), pick / upload ảnh, mic (MC-B8: dùng `ComposerSlots`), saved prompts (MC-B9), draft (MC-G2), outbox bền (MC-G1), crash draft.
- `ChatComposer` dùng `OrreryTextField` (viền chữ nhật bo `control`) thay vì khung pill tròn của Flutter.
- Root cho Tools / New shell lấy `pane.cwd`, Flutter ưu tiên `tab.project`.
- Máy chưa nhận hello khi bấm mở (hello chưa về): vào Workspace như cũ, không tự chuyển sang chat home khi hello tới sau.
