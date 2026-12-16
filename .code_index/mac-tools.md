# mac-tools: round 7 app mac (P8 đến P11, OS, kênh core)

App: `mac.md`, kit: `mac-kit.md`, core: `mac-core.md`. Report: `.planning/native-ui/wp/MAC-SKELETON-report.md` Round 7.

## Kênh core

- `OrreryBridge/Channels.swift`: `Channels` (async `call(channel, args) -> Result<JSONValue, ChannelError>`), `OfflineChannels`, `MissingChannels` (app thật: FFI chưa có `ipc_dispatch`, mọi kênh `.notPorted`), `FakeChannels` (fixture / test, ghi lại lời gọi), `Load<T>`, `ChannelHub` (@MainActor: `call`, `emit`, `listen`). `AppModel.channels`; fixture nạp `RunFixtures` + `DiskFixtures` + `AgentToolsFixtures` + `SettingsFixtures` (`installFixtureChannels`).
- View gặp `.notPorted` / `.offline`: EmptyState hoặc InlineNote `L.s(error.key)`, nút tắt, không spinner vô hạn.

## Target mới

| Target | Nội dung |
|---|---|
| `FeatureRun` | `RunModel(hub:)` (`cwd` do Router đặt, run / stop / reload chỉ khi bấm, log max 5000, crash nhóm + `crashPrompt`), `RunView(model:, actions: RunActions(paste:))`, `DevicesModel` (gộp adb + AVD `DeviceMerge`, wipe qua ConfirmCard, Wi-Fi IP + mã 6 số), `DevicesView` |
| `FeatureDisk` | `DiskModel(hub:)` (volume, breadcrumb, list + `SizeBar`, treemap `Treemap.layout` squarify, tìm >= 2 ký tự, quét, xoá chỉ sau `requestDelete` + `confirmDelete`), `HistoryModel` (input thuần từ monitor: heatmap 7x24, thống kê tool, session gần đây) |
| `FeatureAgentTools` | Plan board (`PlanBoardModel(root:)`, tick ghi file thật, so mtime, lỗi `.stale`), prompts (`PromptStore` local `ccm.mac.prompts.v1` + `ccm:prompts-get` khi có, `PromptRules` vars / secret / scope), `PromptPickerDialog`, hàng đợi (`PromptQueueStore` `ccm.mac.queue.v1`, max 50 x 20000, `sessionChanged` tự điền working -> idle), `SecretScan` + `SecretGuardDialog` |
| `FeatureSettings` | 11 trang (`SettingsPage`), `SettingsRegistry` tìm bỏ dấu + flash 1,2 s, `SettingsChannelStore`, pref `clashToast`, `queueAutoFill`, `loginItem` closure |

## Router (round 7)

- `AppModel+Start`: toast (`showToast`, 6 s, 1 Task), toast Hoàn tác khi đóng pane, layout "mở khi khởi động" (chờ dữ liệu max 5 s, chỉ khi workspace trống), `runningPaneCount`.
- `AppModel+Projects`: switcher ⌃⌥P xếp MRU (`ProjectMRU`), ↩ mở, ⌘↩ tab shell mới ở root, ⇧⌫ quên (`ProjectForget` tombstone theo giờ, tự hiện lại khi project có hoạt động mới, toast Hoàn tác), giữ ⌃⌥ bấm P để bước, thả là mở.
- `AppModel+Palette`: 5 scope (all, `@` sessions, `>` commands, `:` projects, `;` prompts), Tab / ⇧Tab, đếm từng scope, khớp bỏ dấu (`TextSearch`).
- `AppModel+AgentTools`: History từ monitor, tự điền hàng đợi, `guardCommit` (quét file staged ≤ 512 KB nền, overlay `.secretGuard`, chờ Huỷ / Vẫn commit qua continuation), prompt vào palette, dán qua `paneInput` (không Enter).
- `AppModel+Clash`: chip header pane `ClashFinder` (span `edit` trùng session khác còn chạy), menu 3 file + "và N", Bỏ qua (`ccm.mac.clashIgnore.v1` max 200, dọn session đã đóng), Worktree riêng (mở hộp session mới), toast clash mới (Settings tắt được).
- `StatusBarView`: chip "đầy ~HH:MM" (`QuotaForecast`, chỉ khi có `resetsAt` thật).
- Lệnh mới: `run ⇧⌘R`, `devices ⇧⌘D`, `disk`, `history ⇧⌘Y`, `planBoard ⇧⌘B`, `prompts ⌘;`, `queue ⇧⌘Q`; menu Công cụ.

## AppShell (OS)

- WP-06.8 `StatusItem/TrayModel.swift` (thuần): `TrayIconState.resolve` error > needs > running > idle (symbol SF, idle / running template, needs / error tô màu), `TrayModel.view()` -> `TrayView{items,icon,title,tooltip}` (header `host.tray.waiting` + max 8 dòng clip 60 + Open, Compact, Open at login (check, disabled khi `LoginItem.get()` nil), Logs, Quit; chữ `HostL10n` catalog `host.tray.*`, `login.mac`), `TrayText.rowLabel/tooltip` cùng `tray_waiting.rs` / `tray_state.rs`, `TrayGate.poll(view, now:)` gate 1 s (`skip/apply/wait`, `release`) như win `TrayModel`. `StatusItem/StatusItemController.swift`: `NSStatusItem` + `NSMenuDelegate` (hoãn cập nhật khi menu mở tới `menuDidClose`, `DispatchWorkItem` cho `wait`), `relabel()` khi đổi ngôn ngữ; `TraySummary` có thêm `running` / `errors`. `Dock/DockModel.swift` (`label` rỗng khi 0, "9+" khi > 9, `AttentionGate` bounce khi tăng lúc không active) + `DockController` (`update(waiting:)` badge + `requestUserAttention(.informationalRequest)`, `setBadge(count:)` cho hook `badge` của Rust; `setLabel` / `isActive` / `attract` inject). `Core/QuitGuard.swift` (hỏi khi còn pane đang chạy). Icon dùng SF Symbols, chưa có PDF `StatusIcons`; tray_state / tray_waiting chưa có FFI nên Swift tự tính từ `MonitorState`. Test `StatusItemTests`.
- `MacUi`: `notify` -> `UserNotificationPoster.post(notice:)` (category theo action), `withdraw`, `trayRefresh`, `loginItem`.
- Thông báo chờ có ô Trả lời (`UNTextInputNotificationAction`): ngoại lệ 10, chỉ session local, `NoticeReplyText.clean` 1 dòng max 2000, `HubPaneInput.reply` = bracketed paste + Enter qua `sendKeys`; có inbox item core thì đi `FfiNoticeReply`.
- `project.yml`: `ORRERY_CORE_PREBUILT=1` bỏ bước build Rust (khi agent khác đang sửa `apps/core`).
