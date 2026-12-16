# mac app wire (MAC-WIRE)

Report: `.planning/native-ui/wp/MAC-WIRE-report.md`. Nối phần mac đã làm nhưng chưa gắn: terminal, tips, dialog, INB-010.

## Terminal
- `Router/AppModel+Terminal.swift`: `AppModel.wireAppHooks()` (thay `wireTerminalHooks()` trong `start()`, gọi lại nó rồi gắn `onOpenFile`, `observeParked`, `observeTips`). `TerminalWiring` (thuần, public): `parkedTabIds(rows:tabs:paneKey:)` (rail row `state == "parked"` -> tab id), `fileRoute(path:root:exists:)` (`.files` khi nằm trong `toolCwd`, `.reveal` Finder, `.none`).
- `onOpenFile`: `AppModel.openTerminalFile` -> `openPaletteFile` (pane Files) hoặc reveal Finder. Dòng / cột chưa dùng.
- `setParked`: `AppModel.syncParked` chạy lại khi `core.railRows` / `marksRevision` / `workspace.layout.groups` đổi (`withObservationTracking`), gọi `TerminalRegistry.syncParked(_, tabs:)`. Registry giữ `woken`: Enter ở pane parked gọi `wake` (bỏ parked cục bộ, rồi `onWake`), tới khi core hết báo parked.
- `onWake` của AppModel: không gắn (chưa có ffi wake pane). `onHistory`: không gắn (chưa có history picker Ctrl+R cho pane, `HistoryView` là trang session), nên `HubTerminalView.onHistory` nil và Ctrl+R đi thẳng vào shell.
- `KeyRouter.terminalReserved` (`AppShell/Menu/KeyMonitor.swift`): khi `terminalFocused`, Cmd+F, Cmd+Up, Cmd+Down luôn `.pass` (trước cả `matched` rebind và menu chord).
- `CoreLifecycle.requestQuit` gọi `HotBytes.shared.shutdown()` sau `before()` (cả nhánh `.now` và `.later`, trước khi `host.shutdown()`).

## Tips (UPD-005)
- `Router/AppModel+Tips.swift`: `TipSource` (`.key` / `.mouse`), `TipRouting` (`action(for:)` newShell -> newTab, splitRight -> split, closeTab -> closePane, needsYou -> attention; `focusAction`; `source(of: NSEvent.EventType?)`).
- Phím: `KeyMonitor.make` + `MenuTarget.make` (chỉ khi `NSApp.currentEvent` là keyDown) gọi `app.perform(_, via: .key)` -> `settings.tips.key`. Chuột: `RootView.hooks` newShell / splitRight / closeTab và rail inbox gọi `via: .mouse` -> `settings.tips.mouse`. Tab / focus: `observeTipFocus` theo dõi `focusedGroupId` + `focusedTab.id`, phân loại theo `NSApp.currentEvent` lúc đổi.
- Hiện tip: `observeTipText` theo `settings.tips.current` -> `presentTip` chờ `toast == nil` (max 8 s), `showToast(ToastItem(.info ...))` 10 s, nút `tips.gotIt`; hết 10 s thì `tips.dismiss()`. Pref `ccm.tips` (`off`) chặn ở `TipsModel` / `TipsBridge`.

## Dialog Update / What's new / Shortcuts
- `FeatureSettings/SettingsDialogs.swift`: `SettingsDialogLayer` public; vẽ ở `RootView` (`.overlay { SettingsDialogLayer(model: app.settings) }`), bỏ khỏi `SettingsView`. `MenuTarget` mở dialog rồi `reveal(window)` cửa sổ chính. `KeyContext.modalOpen` tính cả `settings.dialog != nil`. Không dùng `AppOverlay` (enum 300 dòng của `AppModel.swift`, không còn chỗ).

## INB-010
- `CommandId.answerNext` (Ctrl+Option+Q, icon inbox, `cmd.answerNext`, menu View sau Needs you) -> `performTool` -> `AppModel.jumpToNextAnswerable` (`inbox.nextAnswerable(after: selectedId)`, `select`, `openSession` nếu `canOpenPane`). Terminal focus: phím không Cmd nên `.pass`.

Test: `AppShellTests/TerminalWireTests` (routing phím terminal, INB-010, tips gate qua `AppModel`, parked / file route).
