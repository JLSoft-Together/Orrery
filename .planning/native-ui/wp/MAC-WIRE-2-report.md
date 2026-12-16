# MAC-WIRE-2: nối callback còn hở (terminal, parked, History Resume)

## Đã làm

### 1. Callback terminal 03.10M-b
- `onOpenFile`, `setParked`, `onWake`: đã gắn từ MAC-WIRE (`Router/AppModel+Terminal.swift`); lần này `wakePane` gọi thêm `pushCoreContexts()` trước khi gọi ffi wake để rail context + mirror đổi sang running ngay.
- `onHistory` (Ctrl+R): không gắn, ghi treo (xem dưới). Không có code chết thêm.

### 2. Pane parked thật
- Cơ chế: SwiftUI chỉ dựng view cho tab active của mỗi group (`WorkspaceView`), nên tab inactive vốn chưa spawn PTY nhưng bị báo `running`. Giờ báo đúng, spawn không đổi.
- `TerminalWiring.deferredTabIds(groups:)`: tab terminal local, mode terminal, không active trong group. `AppModel.openLayout` (`AppModel+Workspace.swift`, dùng cho khôi phục lúc mở app và mở layout đã lưu) gọi `terminals.deferSpawn(...)`.
- `TerminalRegistry`: `deferred`, `deferSpawn`, `deferredIds`, `isParked` = deferred hoặc view parked, `materialize` (gọi trong `view(for:)` khi view tạo lần đầu): bỏ deferred, thêm `woken` (để `syncParked` không re-park khi core còn báo parked), `onWake` async. `close` xoá `deferred` + `woken`.
- Luồng: restore -> rail context `state: parked` -> `WorkspaceMirrorWriter` ghi `ccm.workspace.panes` có `parked:true` -> `ws_wake` thấy pane thật. Owner mở / focus tab -> view tạo -> `onWake` -> `wakePane` -> push context (pane running) + `wsWake`.
- Pane đang hiện (active) không đổi hành vi spawn.

### 3. History Resume (P11.9)
- `Router/AppModel+HistoryResume.swift`: `HistoryResumePlan` (`command(provider:sessionId:)`, `plan(...)`), `AppModel.resumeHistory`, `wireHistoryResume` (gọi trong `wireAppHooks`).
- Provider lấy từ `session(ref)?.provider` (mặc định claude): `claude --resume <id>` hoặc `codex resume <id>`, mở shell pane với `command`, cwd = `row.cwd`, qua `AgentCommand.isSafe`. Đã có pane cùng id thì activate. Core `history_resume_state` chặn (no id / no folder / running) thì không mở.
- HIS-006..010: không làm (xem treo).

### 4. Nợ 03.10M-b
- Cursor tay khi hover link (Cmd): `HubTerminalView.syncLinkCursor` (`linkCursor`), trả iBeam khi hết link.
- Paste ảnh: Cmd+V ở pane agent (không shell) khi clipboard có png / tiff (không phải file URL) gửi `0x16` (`TermKeys.agentImagePaste`, theo `imagePasteKey` web cho claude mac / codex). Không có ảnh thì SwiftTerm paste chữ như cũ. Khay attachment chưa có.

## Test thật
- `node scripts/mac-core.mjs`: up to date (không đổi ffi / Rust, nên không chạy cargo).
- `swift test` đủ bộ (scratch build riêng): mọi target của mình xanh. Test mới: `AppShellTests/ParkedLazyTests` 4 (deferredTabIds, facts + rail + savedWorkspace parked, resume plan, resume mở pane + reuse), `FeatureTerminalTests/DeferredSpawnTests` 3 (materialize / close, Cmd+V ảnh, hasImage).
- Lỗi thấy ở lần chạy đủ bộ: `FeatureWorkspaceTests.SplitHintTests.testHintOnlyForSubsetAndSkipped` (`CanvasFoldZoomTests.swift:206`), thuộc agent canvas, không liên quan.
- Không chạy app thật, không chụp ảnh. Đã xoá thư mục scratch build.
- `node scripts/index-check.mjs`: còn 1 lỗi của agent khác (`mac-git-diff.md` trỏ `MAC-P7.7b-P7.9-report.md` chưa có). `_meta.md` vượt 8 KB nên cắt 3 dòng cũ nhất.

## Treo
1. `onHistory` / Ctrl+R: cần picker cmdhist (channel `ccm:cmdhist-*` chưa có ffi, UI là WP-08.P5.14 `HistoryPicker`). Ctrl+R vẫn đi vào shell.
2. `ws_wake` từ remote (phone / MCP) không có tín hiệu tới Swift (mirror service tách khỏi rail core-vm), nên pane deferred chỉ spawn khi owner mở / focus. Cần event host-core -> Swift.
3. Active tab khi chưa ở trang workspace lúc mở app không được tính deferred (vẫn báo running tới khi trang workspace dựng).
4. HIS-006 (TimelineChart), HIS-007, HIS-008 / 009 (prompt search), HIS-010 (AwayView): chưa làm, mỗi mục cần UI mới + feed.
5. Paste ảnh: chưa có khay attachment, chưa gửi ảnh cho pane shell (web chèn đường dẫn); mở file ở dòng / cột chưa có.
6. Cần duyệt tay trên app: con trỏ tay khi Cmd+hover link, Cmd+V ảnh vào pane claude.

## Danh sách file đã sửa (main stage)
- `apps/mac/Sources/FeatureTerminal/{TerminalRegistry,TermKeys,HubTerminalView,HubTerminalView+Input}.swift`
- `apps/mac/Sources/Router/{AppModel+Terminal,AppModel+Workspace}.swift`
- `apps/mac/Sources/Router/AppModel+HistoryResume.swift` (mới)
- `apps/mac/Package.swift` (AppShellTests thêm dep `FeatureDisk`, `FeatureTerminal`)
- `apps/mac/Tests/AppShellTests/ParkedLazyTests.swift` (mới), `apps/mac/Tests/FeatureTerminalTests/DeferredSpawnTests.swift` (mới)
- `.code_index/mac-app-wire.md`, `.code_index/_meta.md`
- `.planning/native-ui/wp/MAC-WIRE-2-report.md`
