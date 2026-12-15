# WP MC-B1 report: feature/workspace (shell 4 tab, pane grid, actions, open pane)

Trạng thái: code + test xong. `./gradlew -Porrery.skipRust=true :app:testDebugUnitTest :app:verifyRoborazziDebug :app:assembleDebug` xanh, 497 test (toàn app), 0 fail. Chưa commit.

## File

Mới (dưới `apps/android/app/src/main/kotlin/dev/ccm/orrery/remote/`):
- `remote/command/`: `ConnFailure.kt` (port `link_message.dart`), `MachineCommands.kt` (`MachineCommands`, `SessionCommands`, `HostCommands`, `CommandResult`, `CommandError`), `CommandText.kt` (error code -> `UiText`), `CommandRunner.kt` (run / launch + toast, retry khi lỗi kết nối, `requireFull`). Đây là lớp lệnh dùng chung cho MC-B5 và các WP sau.
- `core/i18n/UiText.kt` (chuỗi res + args, lồng được), `core/kit/OrreryNavSuite.kt` (`NavigationSuiteScaffold` theo token, badge + dot), `core/kit/ToastEffect.kt` (collect `ToastMessage` -> snackbar, nút Retry).
- `remote/link/LinkReasonText.kt` (`LinkReason.labelRes()`), `remote/link/CalmLink.kt` (CalmTracker chuyển từ `feature/home/domain`).
- `feature/chat/api/ChatRoute.kt`; `feature/terminal/api/TerminalRoute.kt` dùng bản của B2 (`machineId, paneKey, sessionId?`).
- `feature/workspace/api/`: `WorkspaceRoute` (giữ), `OpenPaneRoute`, `WorkspaceSlots` (slot monitor / inbox / settings + `settingsDot`).
- `feature/workspace/domain/`: `WorkspaceModel` (Rail, LayoutNode, PaneInfo, TabInfo, ProjectInfo, WorkspaceModel), `PaneFacts`, `InboxRows`, `PaneViews` (preview, MissionFilter, chip label, resolve tab / pane, projectChoices), `PaneActions` (action menu, fields ws.*, OpenPaneForm, paneTarget), `Elapsed`.
- `feature/workspace/data/`: `WorkspaceSource`, `RemoteWorkspaceSource`, `WorkspacePrefs` (DataStore, chỉ lưu tab cuối mỗi máy).
- `feature/workspace/ui/`: `WorkspaceViewModel` (~190 dòng), `WorkspaceUiBuilder`, `WorkspaceUi`, `WorkspaceScreen`, `WorkspaceShell`, `WorkspaceTab`, `TabStrip`, `SinglePane`, `MissionGrid`, `PaneCards`, `PaneActionsSheet`, `PanePicker`, `WorkspaceListDetail`, `WorkspaceSkeleton`, `ConnectionParts` (OfflineNotice + GateScreen), `ConfirmAskDialog`, `OpenPaneScreen`, `OpenPaneViewModel`.
- `feature/workspace/di/`: `WorkspaceModule`, `WorkspaceEntries` (viết lại), `RoutePlaceholders` (entry tạm cho `TerminalRoute`, `ChatRoute`, màn `ComingSoon`).
- `res/values{,-vi}/strings_workspace.xml` (4 key). Các string còn lại dùng lại từ `strings_arb.xml`.

Sửa:
- `core/kit/OrreryToast.kt` (thêm `OrreryToastContent` + nút action), `core/kit/ListRow.kt` (`danger`, `enabled`), `core/kit/Overlays.kt` (`OrreryDialog(dismissible)`), `core/kit/LinkWidgets.kt` (`reasonLabel` dùng `labelRes`).
- Home: `HomeModel.kt`, `HomeViewModel.kt` đổi import CalmTracker; test `HomeDomainTest`, `HomeFixtures` đổi import.
- `gradle/libs.versions.toml` + `app/build.gradle.kts`: thêm `material3-adaptive-navigation-suite` (theo BOM).
- `res/values{,-vi}/strings_home.xml`: bỏ `workspace_placeholder_body`.

Xoá: `feature/workspace/ui/WorkspacePlaceholder.kt`, `feature/workspace/data/PlaceholderSource.kt`.

Test mới: `workspace/domain/{WorkspaceModelTest,PaneViewsTest,PaneActionsTest}`, `remote/command/CommandTest`, `workspace/ui/{WorkspaceViewModelTest,WorkspaceTabTest,WorkspaceShellTest}`, `core/kit/KitNavScreenshotTest`. Roborazzi: `workspace_{grid_light,grid_dark,single_light,offline_light,loading_light,actions_light}_en`, `workspace_grid_light_vi`, `workspace_tablet_light_en`, `kit_nav_{light,dark}_en`, `kit_toast_light_en`.

## Hành vi

- First frame: workspace lấy từ `MachineView` (cache khôi phục, `fromCache` / `stale`) nên vẽ ngay thành Content. Chưa có workspace: skeleton shimmer đúng cỡ (tab strip, chip, thẻ 292dp hoặc lưới 168dp). Quá 10s chưa có workspace và link chưa Ready: `UiState.Error` -> `ErrorState` + Retry tại chỗ (retry = `retryNow` + `resync` + đặt lại đồng hồ).
- Calm connection: `CalmTracker` (grace 3s) cho `OfflineNotice`; kit `ConnectionBanner` + 2 dòng caption (data từ HH:mm, "Data is Xm old"). Revoked / ProtoTooOld thay cả màn bằng `GateScreen` (Remove computer = `forget`, Back).
- Shell: `NavigationSuiteScaffold` (bottom bar điện thoại, rail tablet): Workspace, Monitor (badge needs), Inbox (badge inboxRows), Settings (dot). Tab giữ state qua `SaveableStateProvider`. Quỹ đạo wire `graph.monitor.Tab(...)`; Inbox / Settings là `ComingSoon` (EmptyState).
- Workspace tab: header (MachineSwitchChip + sheet từ home api, đổi chế độ grid / single bằng `graph.viewPrefs.toggleWorkspace`, nút +, menu More -> Reopen), TabStrip (dot waiting, nhớ tab cuối mỗi máy), single mode (chip + `HorizontalPager` + pull-to-refresh `ws.get`), grid mode (filter chip All / Needs / Running / Done / Idle + `LazyVerticalGrid`).
- Tablet (>= 720dp): list pane (PaneRow) + detail (PaneCard lớn), ẩn nút đổi chế độ.
- Tap pane: agent claude / codex trên máy `chatEnabled` -> `ChatRoute`, còn lại `TerminalRoute(machineId, paneKey, sessionId)`. `OnOpenTerminal` từ Monitor tra pane theo terminalId, không thấy thì toast `v_not_in_workspace`.
- Pane actions (long press): rename tab, rename session, move (sheet chọn tab), reopen, compact (ConfirmDialog), close (ConfirmDialog danger). Role không Full: item mờ + `role_need_full`; VM cũng chặn (`requireFull` toast).
- Open pane: chọn project (favorites + tab), preset Claude / Codex / Shell, prompt + switch submit (chỉ khi có prompt, ẩn với shell), gửi `ws.open`, thành công toast `pane_opened` rồi đóng.
- `confirm.ask`: dialog không đóng được, đếm ngược 60s, trả lời qua `store.answerConfirm`, lỗi toast.
- Lỗi lệnh: toast, lỗi kết nối nói tên máy (`conn_*`), có nút Retry trừ PeerSilent.

## Khác Flutter

- Không port: `MachineScope` enter / leave (live set do Home `switchTo` lo), swipe đổi máy, `ClipListener`, `ChatHomePage` khi `chatEnabled` (MC-B4a; shell 4 tab vẫn dùng cho mọi máy), `TabPage` + `SplitView` terminal (MC-B3, hiện chỉ route placeholder).
- OfflineNotice dùng kit `ConnectionBanner` (có reason + countdown) nên không có dòng "Reconnecting..." riêng khi countdown về 0.
- Lỗi tải quá 10s là `ErrorState` đầy vùng nội dung, Flutter chỉ hiện "loading" mãi.
- Inbox badge = số `InboxRow` (`buildInboxRows` đã port, MC-D4 dùng lại được); `PaneInfo` chỉ giữ `inboxReason` + `inboxSince`, chưa có `menu` / `InboxInfo.file/peer`.
- Chế độ grid dùng `ViewPrefsRepository` chung (file `view_prefs.json`); tab cuối lưu DataStore riêng `workspace_prefs`.
- `NameDialog` vẫn không test được bước gõ trong Robolectric (lưu ý từ A7), chỉ test mở menu + các bước confirm.
- Không dùng `NavigableListDetailPaneScaffold`: split theo bề rộng >= 720dp trong `WorkspaceTab` (không thêm dependency adaptive-navigation).
- Roborazzi chưa xem bằng mắt (hook giới hạn ảnh); chỉ `verifyRoborazziDebug` so với ảnh vừa ghi.

## Dòng lead cần nối (đã có trong worktree)

- `core/di/AppGraph.kt`: import `feature.workspace.di.WorkspaceModule` và thêm sau `home`:
  `val workspace: WorkspaceModule by lazy { WorkspaceModule(host, machines, viewPrefs, appContext, io) }`
- `core/nav/AppNav.kt`: trong `entryProvider` thay `workspaceEntries(graph, navigator)` bằng `workspaceEntries(graph, navigator, slots = workspaceSlots(graph))` + `routePlaceholderEntries(navigator)` (xoá dòng này khi MC-B3 / B4 đăng ký `TerminalRoute` / `ChatRoute`); thêm hàm cuối file:
  `private fun workspaceSlots(graph: AppGraph) = WorkspaceSlots(monitor = { id, open -> graph.monitor.Tab(id, open, topBar = true) }, inbox = { ComingSoon(stringResource(R.string.inbox), onBack = null) }, settings = { ComingSoon(stringResource(R.string.settings_title), onBack = null) })` cùng các import tương ứng. `onStates` của `workspaceEntries` vẫn mặc định `{}` (MC-E2).
- Home: chỉ đổi import `CalmTracker` / `CALM_GRACE_MILLIS` sang `remote.link`.

## Emulator

Chưa verify được workspace trên emulator. Đã làm: AVD Medium_Phone_API_37.0, cài APK debug (`dev.ccm.orrery.remote.dev`), chạy `fake_gateway`, mở deep link `orrery-remote://pair?q=...` (đổi lan thành `10.0.2.2:<port>` vì 127.0.0.1 bị từ chối "không cùng Wi-Fi"). App chạy bình thường tới sheet "Pair with Fake Desktop?", nhưng bấm Pair 3 lần (2 gateway khác nhau) đều báo "Connection lost while pairing", nên chưa vào được workspace thật. Chưa tìm nguyên nhân (nghi gateway giả chỉ dùng được trong test harness hoặc emulator chậm do swiftshader). Cần chủ nhân hoặc lead thử máy thật / pair qua relay. Đã tắt gateway + emulator, xoá ảnh / dump tạm (không chụp ảnh nào).
