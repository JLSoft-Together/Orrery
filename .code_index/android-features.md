# android-features: feature của app Compose (`apps/android`)

Tầng chung + design system ở `android.md`. Path dưới `app/src/main/kotlin/dev/ccm/orrery/remote/`. Report từng WP: `.planning/mobile-compose/WP-<id>-report.md`.

| Path | Vai trò |
|---|---|
| `feature/home` | MC-A7: `domain` (nhóm máy union-find, nhãn, tally, switch rows), `data/RemoteHomeSource` (cũng là `MachineSwitcher`), `api/MachineSwitchUi` (chip + sheet cho workspace), `HomeViewModel` |
| `feature/workspace` | MC-B1: shell 4 tab (`OrreryNavSuite`, slot `WorkspaceSlots` monitor / inbox / settings), grid / single / tablet split >= 720dp, pane actions + open pane + `confirm.ask`, skeleton + timeout 10 s; `di/ComingSoon` cho tab chưa có |
| `feature/chat` | B4a đọc + B4b gửi (`ChatSender`, composer, ask, stop, danger, outbox RAM; `machineHomeRoute`): `ChatHomeRoute` (hộp thư, search), `ChatRoute` (`LazyColumn` đảo, key `chat-<id>`), markdown thuần ở `domain` parse trên Default + cache theo item, `ChatWatcher` (watch / older / pause); kit `OrreryCodeBlock` |
| `feature/terminal` | B2: `TerminalModel` parse 1 thread / pane, UI đọc `TerminalFrame` bất biến; `PtyStreams` (max 4, input gộp 30 ms, queue offline 8 KiB chỉ gửi khi bấm, tail 64 KiB, không `pty.resize`); `MachinePty`, `PtyFeed` giữ thứ tự. B3: `TerminalPaneScreen`, `TerminalSurface` (zoom lưu `ViewPrefs.termFonts`), `DirectInput` + `ImeDiff`, `StickyMods`, `ReadPage`, `TerminalActions` qua `MachineCommands` |
| `feature/actions` | MC-B5: `StopController`, `MenuAnswerer` (undo 3 s rồi gửi, chỉ từ cú bấm), `DangerController` (chưa có app lock thì dialog), host composable cho dialog |
| `feature/prompts` | MC-B9: saved prompts (cap `prompts`, `prompts.save` / `delete`), strip + sheet qua `ComposerSlots.prompts`, giữ `kind` + `extra` cho G4 |
| `feature/queue` | MC-B6: `QueueFlow` (phase ready / sending / pendingUndo / snoozed / stale), trả lời qua `MenuAnswerer`, `ws.reply` + `DangerController`, `ws.snooze` undo 5 s; api `QueueRoute`, `QueueEntry.{count,OpenButton,Nudge}`; kit `OrreryNote`, `OrreryPill`, `SwipeActionBox` |
| `feature/pipeline`, `feature/machinestate` | MC-E2: board G8 (`ws.merge`), trạng thái máy max 6 project (`ws.handoff`), dữ liệu qua `remote/command/RemoteFetch` (`host.peek` cho máy không live) |
| `feature/viewers` | MC-C1: `ExplorerRoute`, `FileRoute`, `ViewerMenuRoute` (map `tools` để C2-C4 đăng ký), tokenizer thuần + `CodeView` `LazyColumn`, `ViewerApi` qua `MachineCommands` (`watch` đếm tham chiếu), sửa file có xung đột `base` |
| `feature/monitor` | MC-B7 Quỹ đạo: `MonitorEntry.Tab / Detail / TimelineStrip` (workspace host), domain thuần (parse, filter, timeline G9, activity); `core/prefs/ViewPrefsRepository` 1 instance `graph.viewPrefs` (`files/view_prefs.json` cùng format Flutter) |
