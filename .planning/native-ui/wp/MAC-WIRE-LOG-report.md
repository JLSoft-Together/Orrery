## MAC-WIRE-LOG (Log git gắn app + ws_wake có đường thật)

### A. View Log gắn Router
- `PaneSource.log`, `SavedKind.log` (lưu / khôi phục tương thích cũ: layout cũ không có `log` vẫn decode), icon `.branch`, mô tả overview `ws.overview.log` (`FeatureWorkspace/Model/{WorkspaceLayout,SavedLayout,WorkspaceModel,PaneOverview}.swift`).
- `Router/AppModel+GitLog.swift`: `logModel(for:)` (cache theo tab, `openCurrent` mở file ở Files pane), `logModel(tabId:)`, `repoStatusLoaded`, `refreshOpenLogs`. `Router/ToolModelCache.swift` gom changes / files / logs theo tab (thay 2 dict trong AppModel, `AppModel.swift` về đúng 300 dòng); `drop(tabId)` gọi `GitLogModel.stop()`.
- `PaneContent` case `.log` dựng `GitLogView(model:)` (`RootView.swift`). Rail core: kind `log`, preset `log`.
- Lệnh mở: `CommandId.gitLog` Cmd+Shift+L (`OrreryUI/Keys/Shortcuts.swift`, `cmd.gitLog`), xử lý ở `AppModel+Pages.performTool` (cwd = `toolCwd`, project của pane focus); palette tự có (`CommandId.allCases`); menu View (`MainMenu.swift`); menu "..." của pane (`WorkspaceView`); nút "Log" ở thanh ChangesView (`ChangesContext.openLog`).
- Refresh không polling: `ChangesModel.onLoaded(repo)` sau mỗi `load()` gọi `refreshIfMoved()` của mọi pane Log cùng repo; `appBecameActive` gọi `refreshOpenLogs()`. Core chỉ reload khi HEAD / refs đổi.
- i18n en + vi: `cmd.gitLog`, `log.tab`, `ws.overview.log`, `changes.openLog`, `changes.openLog.help`.

### B. ws_wake có tác dụng
- Contract: mirror host-core chỉ nạp từ pref `ccm.workspace.panes` ({panes, tabs, active}, pane `parked:true` -> state parked). Mac giờ ghi pref này.
- Rust: `WorkspaceService::save_panes` (`host-core/.../pane_life.rs`, từ chối JSON không có mảng `panes`, ghi qua `ServiceIo::set_pref`, refresh mirror), `facade::ws_save_panes`, ffi `ws_save_panes` (`ffi-swift/src/ws_wake.rs`). Không đụng core-vm.
- Swift: `CoreContexts.savedWorkspace(rail)` (cùng nguồn rail context), `CoreRailPane.state` = parked / running theo `CorePaneFacts.parked` (`TerminalRegistry.isParked`), `Router/WorkspaceMirrorWriter.swift` (debounce 400 ms, gộp burst, bỏ qua JSON không đổi, ghi lỗi thì thử lại lần submit sau), `FfiPaneWake.save(panesJson:)`. `pushCoreContexts` gọi `workspaceMirror.submit`. Spawn PTY của TerminalRegistry không đổi.

### Giới hạn
- Mac chưa có nguồn đặt pane vào `parked` (mọi PTY vẫn spawn như cũ), nên `ws_wake` vẫn trả `[]` trong app thật cho tới khi có lazy spawn / restore parked. Đường pref -> mirror -> wake đã thông, có test.
- Pref `ccm.workspace.panes` trong data dir chung với app web / Tauri sẽ bị mac ghi đè nếu cùng `CCM_DATA_DIR`.
- Chưa chạy app thật, chưa có snapshot / E2E cho mở Log (theo ràng buộc không chạy app 4317).

### Test
- `cargo test -p host-core --lib save_panes` 1 xanh; `workspace::service` 62 xanh; `cargo test -p ffi-swift --lib ws_wake` 2 xanh (mới `saved_parked_pane_is_woken_through_the_facade`).
- `node scripts/mac-core.mjs` xong; `swift test` đủ bộ: 0 failure. Mới: `LogPaneLayoutTests` 3, `GitLogWiringTests` 5, `WorkspaceMirrorTests` 4.
