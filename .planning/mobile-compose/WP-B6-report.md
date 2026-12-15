# WP MC-B6 report: hàng đợi câu hỏi (queue)

Ngày 2026-12-15. Worktree `.claude/worktrees/mc-b6`, nhánh `wp/mc-b6`. Chưa commit.

Trạng thái: xong code + test. `./gradlew -Porrery.skipRust=true :app:testDebugUnitTest :app:verifyRoborazziDebug :app:assembleDebug` xanh: 702 test toàn app, 0 fail (70 test mới của WP này, gồm 10 shot Roborazzi queue + 2 shot kit). APK debug build được. Emulator: chưa chạy (xem cuối).

## File

Mới, `app/src/main/kotlin/dev/ccm/orrery/remote/`:

| File | Vai trò |
|---|---|
| `feature/queue/api/QueueRoute.kt` | `QueueRoute(machineId)` |
| `feature/queue/api/QueueEntry.kt` | `count(machineId): Flow<Int>`, `OpenButton(machineId, onOpen)` (icon + badge, ẩn khi 0), `Nudge(machineId, paneKey, onOpen)` (pill "N more waiting") |
| `feature/queue/domain/QueueModel.kt` | `QueuePhase`, `QueuePane`, `QueueTab`, `QueueWorkspace`, `isQueueCandidate`, `queueCount`, `queueSince`, `queueSignature`, `queueChoices`, `queueNudgeCounts` |
| `feature/queue/domain/QueueParse.kt` | parse `MachineView.workspace` JSON thành model của queue (giữ thứ tự pane theo tree leaves như Flutter), parse ISO since |
| `feature/queue/domain/QueueFlow.kt` | máy phase thuần: `QueueSlot` + `QueueFlow` (sync, begin, resume, refresh, skip, remove, reviewSkipped), port 1:1 `queue_model.dart` |
| `feature/queue/domain/QueueDriver.kt` | port `queue_driver.dart`: pick (qua `MenuAnswerer`), reply (`ws.reply` + `DangerController`, retry `needsAuth` 1 lần), snooze / undoSnooze (`ws.snooze`), skip, reload, timer gone 1.5s / sent 450ms / snooze undo 5s; `QueueTimings` để test chỉnh |
| `feature/queue/domain/QueueText.kt` | `queueQuestion`, `queueErrorMessage`, `queueElapsed` |
| `feature/queue/data/QueueSource.kt` | `QueueSource` + `RemoteQueueSource` (feed link + view + commands + retry) |
| `feature/queue/ui/QueueViewModel.kt` | 156 dòng: nối feed -> `QueueFlow.sync` -> `QueueUi`, gate role chat qua `CommandRunner.requireChat`, chỉ nhận lệnh từ cú bấm |
| `feature/queue/ui/QueueUi.kt`, `QueueCard.kt`, `QueueStage.kt`, `QueueScreen.kt`, `QueueEntryParts.kt` | UI chỉ dùng kit + token |
| `feature/queue/di/QueueModule.kt`, `QueueEntries.kt` | `QueueModule : QueueEntry`, entry nav `QueueRoute` |
| `core/kit/OrreryNote.kt`, `OrreryPill.kt`, `SwipeActionBox.kt` | visual chung mới (note icon + chữ, pill có nút ẩn, box vuốt 2 chiều) |

Test mới: `feature/queue/QueueFixtures.kt`, `domain/QueueFlowTest` (23), `ui/QueueViewModelTest` (22, virtual time), `ui/QueueScreenTest` (11, Robolectric Compose), `ui/QueueShotsEnTest` (7) + `QueueShotsViTest` (3), `core/kit/KitQueueScreenshotTest` (4: 2 shot + swipe box + pill).

Roborazzi mới: `queue_{ready,reply,stale,snoozed,done}_light_en`, `queue_{ready,pending}_dark_en`, `queue_{ready,stale}_light_vi`, `queue_ready_dark_vi`, `kit_queue_{light,dark}_en`. Ảnh chưa xem bằng mắt (hook giới hạn số ảnh đã đọc); chỉ `verifyRoborazziDebug` so với ảnh vừa ghi. Chủ nhân nên xem `queue_ready_light_en.png` và `queue_reply_light_en.png`.

Không tạo `strings_queue.xml`: mọi chuỗi (`queue_*`, `chat_undo`, `push_menu_stale`, `inbox_reason_*`, `duration_*`) đã có trong `strings_arb.xml`; `StringsParityTest` xanh.

## Hành vi

- Phase: `Ready / Sending / PendingUndo / Snoozed / Sent / Stale / Gone / Unsure`, đúng bảng chuyển của Flutter. Thứ tự hàng đợi: `since` cũ nhất trước (inbox.since ISO, rơi về `menu.sinceMillis`), pane đến sau xuống cuối. Counter "i / n" tính số thẻ đã trả lời, không tính thẻ skip.
- Trả lời menu: chỉ khi chủ nhân bấm nút lựa chọn. `MenuAnswerer.answer` có undo 3s ("Picked X" + Undo), hết 3s mới gửi `ws.menu {paneKey, sig, index}`. Undo hoặc rời màn: không gửi. Kết quả: Sent -> thẻ "Sent" rồi sang thẻ kế sau 450ms; Stale (kể cả server trả `busy`) -> thẻ stale + nút "Show the new question"; `notFound/notWaiting` -> gone; lỗi khác -> về Ready kèm toast.
- Reply text: pane không có menu và máy có cap `queue` -> ô nhập + Send. `DangerController.check` trước (dialog "Send anyway" như B5), gửi `ws.reply {paneKey, text, authed?}` timeout 8s; `needsAuth` hỏi lại 1 lần rồi gửi `authed:true`; `useMenu` -> stale, `notWaiting` -> gone, `timeout/offline` -> Unsure (không tự gửi lại, chờ desktop settle). Bấm Send 2 lần trong lúc dialog mở chỉ gửi 1 lần.
- Snooze (cap `queue`): menu "15 minutes / 1 hour" hoặc vuốt phải = 15 phút, gửi `ws.snooze {paneKey, minutes}`; thẻ hiện "Snoozed for N minutes" + Undo 5s (`minutes:null`), hết 5s thẻ rời đi. Snooze lưu ở desktop (`pane.snoozed` trong workspace), phone không lưu gì cục bộ; vì vậy không dùng DataStore / `viewPrefs`. Hết hạn snooze: pane lại `asked` và không snoozed -> thẻ mới.
- Skip: nút hoặc vuốt trái, ẩn thẻ trong lượt này; cuối hàng đợi hiện "Skipped N" + "Review skipped".
- Gone: desktop đã trả lời -> "Answered on the computer", rời sau 1.5s.
- Offline: `enabled = link Ready && có workspace && !stale`; mất kết nối giữa chừng giữ thẻ, nút mờ, VM từ chối mọi lệnh. Trước lần sync đầu: `SkeletonRows`, không bao giờ hiện "all done" sai. Banner dùng kit `ConnectionBanner`.
- Role: `ws.menu / ws.reply / ws.snooze` cần chat (khớp `role.rs`). Role view: bấm thì toast `role_no_chat`, không gửi.
- Không bao giờ gửi khi state đổi: có test VM (đổi menu 6 lần, pane working, snoozed, link offline/ready, 30s ảo) và test Robolectric (đổi feed + chờ 10s), cả hai khẳng định 0 lệnh.

## Chỗ gắn

Flutter mở queue từ nút "Waiting for you (N)" ở `inbox_page` và `chat_home_page`, và pill `QueueNudge` trong màn terminal (`deep_link_host`). Inbox tab là MC-D4 nên đặt tạm:
- Entry tạm: icon "câu hỏi" + badge số ở header Workspace (cạnh nút đổi chế độ), chỉ hiện khi `count > 0`, bấm -> `QueueRoute(machineId)`. Khi D4 làm Inbox: gọi `graph.queue.OpenButton(...)` hoặc `navigator.go(QueueRoute(id))` trong Inbox rồi bỏ `headerAction`.
- Nudge: `graph.queue.Nudge(machineId, paneKey, onOpen, modifier)` đã sẵn trong `QueueEntry`, chưa gắn vì màn terminal (B3) cấm sửa; lead / B3 đặt trong `Box` overlay (Flutter: top = status bar + 60dp, right = 12dp). Ẩn bằng nút X (nhớ qua `rememberSaveable`).
- "Open pane" trong thẻ: `ChatRoute` nếu pane agent claude/codex và máy `chatEnabled`, còn lại `TerminalRoute(machineId, paneKey, sessionId)` (logic copy từ `paneTarget` vì không được import `feature.workspace.domain`).

## Sửa file dùng chung (lead cần biết khi merge)

Chỉ các hunk sau, không sửa `remote/command/**`, `feature/chat/**`, `feature/terminal/**`, `feature/monitor/**`, `NameDialog`, `.code_index`, plan:
- `core/di/AppGraph.kt`: thêm import `QueueModule` và `val queue: QueueModule by lazy { QueueModule(host, machines) }` ngay sau `workspace`.
- `core/nav/AppNav.kt`: thêm import `QueueRoute`, `queueEntries`; trong `entryProvider` thêm `queueEntries(graph, navigator)` sau `workspaceEntries(...)`; `workspaceSlots(graph)` đổi thành `workspaceSlots(graph, navigator)` và thêm tham số `headerAction = { machineId -> graph.queue.OpenButton(machineId, onOpen = { navigator.go(QueueRoute(machineId)) }) }`.
- `feature/workspace/api/WorkspaceSlots.kt`: thêm tham số cuối `headerAction: @Composable (machineId: String) -> Unit = {}`.
- `feature/workspace/ui/WorkspaceTab.kt`: `WorkspaceTabActions` thêm tham số cuối `headerAction: @Composable () -> Unit = {}`; trong `WorkspaceHeader` thêm 1 dòng `actions.headerAction()` ngay trước `if (!wide) { ViewModeButton(...) }`.
- `feature/workspace/ui/WorkspaceScreen.kt`: truyền `headerAction = { slots.headerAction(vm.machineId) }` vào `WorkspaceTabActions(...)`.
Các tham số mới đều có default nên test workspace cũ không phải sửa. `WorkspaceTab.kt` cũng bị `mc-b4a` sửa, hunk nhỏ, merge tay được.

## Khác Flutter

- `PaneInfo` của workspace không có `menu`; queue tự parse workspace JSON ra `QueuePane` (có `RemoteMenu`) để không import chéo `feature.workspace.domain` và không sửa workspace domain. Không tạo model menu mới: dùng `RemoteMenu` của B5.
- Server trả `busy` cho `ws.menu` giờ cũng thành thẻ Stale (B5 gộp `stale|busy`); Flutter chỉ `stale` mới stale, `busy` quay về Ready. Chặt hơn, reload bằng 1 cú bấm.
- Hint "Swipe left to skip..." chỉ nhớ trong 1 lần mở màn (Flutter nhớ cả phiên bằng biến static).
- Thẻ có lỗi: toast qua `CommandRunner` (nút Retry cho lỗi kết nối); Flutter dùng SnackBar. Undo menu dùng toast `MenuUndoHost` của B5 thay SnackBar.
- `needsAuth`: Android chưa có app lock, nên lần hỏi lại dùng dialog `DangerController.prompt` (như B5), không phải màn khoá thiết bị.
- Role view bị chặn ở phone (Flutter để server từ chối).
- Vuốt dùng `SwipeToDismissBox` + cờ chống bắn nhiều lần mỗi cú vuốt (bug phát hiện qua test: `confirmValueChange` được gọi lặp khi trả `false`).
- Không port `ReconnectStrip` riêng: kit `ConnectionBanner`.

## Test

- Domain: toàn bộ 20 case `queue_model_test.dart` + parse (question cap, since ISO, since từ menu), nudge counts, choices chỉ lấy mục plain.
- VM (virtual time): 22 case tương ứng `queue_ui_test.dart` (thứ tự + counter, undo 3s rồi gửi, stale từ server, menu đổi + reload, gone 1.5s, skip + review, snooze 5s, undo snooze, undo sau khi pane dừng, snooze hết hạn, reply, danger authed + cancel, double send, useMenu / notWaiting, timeout -> unsure, rời màn huỷ answer đang chờ, draft giữ khi stale, không cap, offline trước sync, mất kết nối giữa chừng, role view, state đổi không gửi gì).
- Robolectric: undo trong 3s không gửi, chờ 3s gửi đúng 1 lần, snooze ẩn thẻ rồi sang thẻ kế, vuốt trái skip / vuốt phải snooze, đổi feed không gửi, không cap, reply, rỗng = all done, offline = skeleton, nút Open pane.
- Chưa port: 3 test điểm vào của Flutter (inbox / chat_home / nudge mở QueuePage) vì D4 / B3 chưa có; nudge đã có hàm đếm + composable.

## Emulator

Chưa chạy. `adb devices` trống, và `fake_gateway` (`apps/mobile/rust/tests/common/commands.rs`) chỉ có 1 pane `rail: "idle"`, không có pane đang hỏi, nên queue không có thẻ nào để thử (nút header cũng ẩn vì count = 0). Muốn thử tay cần gateway có pane `rail: "asked"` kèm `menu` hoặc `question`. Không chụp ảnh nào, không bật emulator, không tạo file tạm ngoài repo.
