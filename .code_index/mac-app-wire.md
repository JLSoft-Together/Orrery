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

## Mirror workspace + ws_wake (MAC-WIRE-LOG)
- Contract: mirror của host-core (`workspace/service/model.rs`) chỉ nạp từ pref `ccm.workspace.panes` = `{panes:[{key,preset,kind,cwd?,parked?}], tabs:[{key,root,focus}], active}` (cùng shape web, `core-vm::workspace::persist::SavedWorkspace`). Pane có `parked:true` thì mirror để state `parked`, `WorkspaceService::wake` mới trả key.
- Ghi: `CoreContexts.savedWorkspace(railContext)` dựng JSON từ cùng rail context (tab = group, root = chuỗi split, `kind` = term / changes / file / log, `parked` lấy từ `TerminalRegistry.isParked`); `pushCoreContexts` gọi `workspaceMirror.submit` (`Router/WorkspaceMirrorWriter.swift`: debounce 400 ms, gộp burst, bỏ qua JSON không đổi, ghi lỗi thì thử lại ở lần submit sau). `FfiPaneWake.save(panesJson:)` -> ffi `ws_save_panes` -> `facade::ws_save_panes` -> `WorkspaceService::save_panes` (từ chối JSON không có mảng `panes`, ghi pref qua `ServiceIo::set_pref`, refresh mirror).
- Rail context `CoreRailPane.state` giờ = `parked` / `running` theo `CorePaneFacts.parked` (mặc định false).
- `onWake` của AppModel (`wakePane`) giữ nguyên: Enter ở pane parked -> `wsWake` -> mirror chuyển starting. Mac hiện KHÔNG tự đặt pane vào parked (mọi PTY vẫn spawn như cũ), nên `ws_wake` trả `[]` cho tới khi có nguồn parked (vd lazy spawn khi restore); đường pref + wake đã thông và có test.
- Test: `AppShellTests/WorkspaceMirrorTests` (shape JSON, parked, debounce / retry), `host-core` `save_panes_makes_a_parked_pane_wakeable_and_rejects_bad_json`, `ffi-swift` `saved_parked_pane_is_woken_through_the_facade`.

## Parked thật + History Resume + input nợ (MAC-WIRE-2)
- Parked lazy: SwiftUI chỉ dựng view cho tab active của mỗi group, nên tab inactive vốn chưa spawn PTY. Giờ được báo đúng: `AppModel.openLayout` (`AppModel+Workspace.swift`) gọi `terminals.deferSpawn(TerminalWiring.deferredTabIds(groups:))` (tab terminal local, không active). `TerminalRegistry.isParked` = `deferred` hoặc view parked, nên rail context + mirror `ccm.workspace.panes` ghi `parked:true` cho pane đó, `ws_wake` có key thật.
- Mở tab deferred (kích hoạt / focus): `view(for:)` gọi `materialize` -> bỏ `deferred`, thêm `woken` (syncParked không re-park khi core còn báo parked), `onWake` async -> `wakePane` -> `pushCoreContexts()` + ffi wake. Đóng tab xoá `deferred` + `woken`. Pane đang hiện không đổi hành vi spawn.
- Chưa có: ws_wake từ remote (phone / MCP) không có tín hiệu tới Swift (service mirror tách khỏi core-vm rail), nên pane deferred chỉ spawn khi owner mở / focus tab. Cần event host-core -> Swift.
- `onHistory` (Ctrl+R) vẫn không gắn: chưa có picker cmdhist (channel `ccm:cmdhist-*` chưa có ffi, UI picker là WP-08.P5.14).
- Resume History: `Router/AppModel+HistoryResume.swift` (`HistoryResumePlan.plan`, `AppModel.resumeHistory`) gắn `history.resume` trong `wireAppHooks`. Provider từ `session(ref)?.provider` / `ResumeProvider(row.model)`, nil thì toast: `claude --resume <id>` / `codex resume <id>`, cwd = `row.cwd`, mở shell pane có `command` (đã qua `AgentCommand.isSafe`). Đã có pane cùng id thì activate, không mở thêm. Core `history_resume_state` chặn (no id / no folder / running) thì không làm gì.
- Terminal input: link hover Cmd đổi con trỏ pointingHand (`HubTerminalView.syncLinkCursor`, trả iBeam khi hết link). Cmd+V ở pane agent (không shell) khi clipboard có ảnh (png / tiff, không phải file URL) gửi 0x16 (`TermKeys.agentImagePaste`, giống `imagePasteKey` web claude mac / codex); không có ảnh thì SwiftTerm paste chữ như cũ. Chưa có khay attachment.
- Test: `AppShellTests/ParkedLazyTests`, `FeatureTerminalTests/DeferredSpawnTests`.

## Locale cho core (MAC-B6)

- `Router/AppModel+Locale.swift::pushLocale()` gọi `ccm:locale` với `HostL10n.localeCode` (`en` / `vi`, `system` thì theo ngôn ngữ máy). Gọi lúc `startCore()` và mỗi khi `settings.onLanguage`. Win làm tương tự ở `apps/win/src/vm/notify_sync.rs::push_locale` và `core_source.rs`.
- MAC-FIX-B6: mọi lần gửi đi qua `LocaleSync` (cùng file, `AppModel.localeSync`): nhớ `sent` để bỏ gửi trùng, Task mới huỷ + chờ Task cũ nên core nhận đúng thứ tự, lỗi `call` ghi `Logger` (category `locale`) rồi xoá `sent` + `failed`. `startCore()` gọi `startLocaleSync()` (nghe `NSLocale.currentLocaleDidChangeNotification`, chỉ đẩy khi ngôn ngữ là `.system`). Mỗi frame core gọi `retryLocaleIfFailed()` (max 3 lần) thay cho hook reconnect (mac chưa có).
- `presentConfirm` khi đã có overlay: hiện toast `confirm.busy` 3s thay vì im lặng.
