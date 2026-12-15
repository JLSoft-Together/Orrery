# WP MC-A7 report: feature/home (danh sách máy)

Trạng thái: xong code + test, chờ lead nối `onPair`. Build `-Porrery.skipRust=true`, debug.

## File

Tạo mới (repo-relative, dưới `apps/android/app/src/main/kotlin/dev/ccm/orrery/remote/`):

- `feature/home/domain/`: `MachineGrouping.kt` (groupMachines, switchableMachines), `MachineLabels.kt` (machineLabels, osOfHello, pairedDateText, clockText), `PaneTally.kt` (tallyOf, inboxWaitingOf), `MachineMenu.kt`, `CalmLink.kt` (CalmTracker, grace 3 s), `HomeModel.kt` (buildHomeModel), `MachineSwitch.kt` (nextMachineId, othersWaiting, buildSwitchRows).
- `feature/home/data/`: `HomeSource.kt` (interface để test), `RemoteHomeSource.kt` (RemoteHost + MachineRepository + LastMachineStore, đồng thời là `MachineSwitcher`).
- `feature/home/api/`: `SwitchRow.kt` (+ `MachineSwitcher`), `MachineSwitchUi.kt` (`MachineSwitchChip`, `MachineSwitchSheet`), `HomeRoute.kt` giữ nguyên.
- `feature/home/ui/`: `HomeViewModel.kt` (~110 dòng), `HomeScreen.kt`, `MachineCard.kt`, `HomeParts.kt`, `HomeSheets.kt`.
- `feature/home/di/`: `HomeModule.kt`, `HomeEntries.kt` (viết lại).
- `feature/workspace/{api,data,ui,di}/`: `WorkspaceRoute`, `PlaceholderSource`, `WorkspacePlaceholder`, `WorkspaceEntries` (placeholder: tên máy, LinkPill, ConnectionBanner, machine switch chip + sheet).
- `core/kit/Badges.kt` (`OrreryIconTile`, `LinkDot`, `CountBadge`), `core/kit/NowTicker.kt` (`rememberNowMillis`).
- `res/values{,-vi}/strings_home.xml` (3 key: `home_reconnect`, `home_debug_menu`, `workspace_placeholder_body`).

Sửa: `core/di/AppGraph.kt` (thêm `home: HomeModule`), `core/nav/AppNav.kt` (`workspaceEntries`, `onPair = {}`), `res/values{,-vi}/strings.xml` (bỏ `home_ffi_*`).

Xoá: `HomeScreen` cũ (FFI card + spike row). Terminal spike chỉ còn trong menu "Công cụ phát triển" khi `BuildConfig.DEBUG`.

Xoá thêm trong worktree (file cũ của spike migrator, main tree đã xoá nhưng `rsync` seed không xoá): `feature/migration/api/MigrationSpikeRoute.kt`, `domain/MigrationReport.kt`, `ui/MigrationSpikeScreen.kt`, `ui/MigrationSpikeViewModel.kt`, `androidTest/.../LegacyStoreDeviceTest.kt`, `test/.../MigrationPlannerTest.kt`. Lead bỏ qua các dòng xoá này khi gộp.

## Hành vi

- First frame: `HomeViewModel` đọc `machines.flow` (đã load trong boot) + facts từ `store.view` (cache khôi phục bởi `startAll`). `Loading` chỉ là skeleton `SkeletonRows` đúng cỡ thẻ trong lúc `load()` chưa xong. Subline thẻ ẩn tới khi có workspace (tránh nhấp nháy "No panes" khi bundle chưa tạo).
- Calm connection: `CalmTracker` giữ pill cũ (nếu từng Ready) hoặc ẩn pill trong 3 s đầu của Discovering / Handshaking / Reconnecting; hết 3 s mới hiện, kèm `ConnectionBanner` (countdown tới lần thử kế + "Retry now" = `connection.retryNow()`). Offline, Idle, Revoked, ProtoTooOld hiện ngay. Deadline đẩy qua `tick` trong VM (một job, huỷ khi state mới).
- Tap thẻ: `source.open` (ghi `lastMachine`, `host.setLive(setOf(id))` trừ máy revoked) chạy nền, điều hướng `WorkspaceRoute(id)` ngay, không chờ.
- Menu mỗi máy (bottom sheet, nút ba chấm hoặc long press = rename): Rename (`NameDialog`, rỗng = xoá alias), Reconnect (Idle thì `setLive(live + id)`, còn lại `retryNow`; ẩn khi Ready / Revoked / ProtoTooOld), Forget (`ConfirmDialog` danger, `host.forget`).
- Nhóm: giữ nguyên Flutter (primary + duplicates, union-find theo id và mkey, ready rồi alive rồi mới nhất thắng). Duplicates có nút "Remove N old copies" confirm rồi `forget` từng máy + toast `clean_old_done`.
- All waiting strip: tổng `inboxWaiting` của các máy `switchableMachines`, tính từ workspace JSON (inbox mode theo `inbox.reason`, ngoài inbox mode theo rail asked / failed / attention waiting), nhóm menu / permission / question / clash / error.
- Machine switch: `MachineSwitchChip` + `MachineSwitchSheet` nằm ở `feature/home/api` để workspace dùng qua `graph.home.switcher.rows(current)`. Placeholder workspace đã gắn thử.

## Dòng lead cần nối

`core/nav/AppNav.kt`: `homeEntries(graph, navigator, onPair = {})` thay `{}` bằng `{ navigator.go(PairingRoute) }`. Hai callback còn lại mặc định `{}`: `onStates` (MachinesStatePage, MC-E2) và `onOpenInbox` (AllInbox, MC-D4); `workspaceEntries(graph, navigator, onStates = {})` cũng cần `onStates` thật.

## Test

- `HomeDomainTest` (26): port `multi_machine_test` + `home_wp29_test` (grouping, labels, osOfHello, switch rows, nextMachineId, othersWaiting) + tally / inbox waiting / menu / CalmTracker / buildHomeModel.
- `HomeViewModelTest` (9): Loading rồi Loaded, load lỗi, empty, open + navigate, menu action tới source, forgetAll, calm 3 s (Ready giữ pill, 3.1 s mới hiện Reconnecting + banner), recover trong grace không nháy, cold start ẩn pill. Virtual time.
- `HomeScreenTest` (12, Robolectric): tap thẻ, empty -> pair, loading, menu liệt kê rename / reconnect / forget, forget cần confirm (cancel không gọi), reconnect ẩn khi Ready, countdown "Reconnecting in 9s, attempt 3" + Retry now, strip, clean old, pair + states tile, debug menu.
- `MachineSwitchTest` (2): chip + sheet.
- Roborazzi 6 ảnh `app/src/test/screenshots/home_{empty,machines,loading}_{light,dark}_en.png` + `home_machines_light_vi.png`.
- Konsist `LayerRulesTest`, `DesignSystemRulesTest`, `StringsParityTest` xanh.

## Chưa verify / khác Flutter

- `NameDialog` (kit) làm Compose test Robolectric không idle (60 s timeout) nên không test được bước gõ tên + lưu qua UI; rename chỉ phủ ở mức VM (`HomeViewModelTest`) và menu hiện đúng dòng. Cần test `NameDialog` riêng ở WP kit hoặc device test.

- Chưa xem ảnh Roborazzi bằng mắt (hook giới hạn đọc ảnh); chỉ `verifyRoborazziDebug` so với ảnh vừa ghi.
- Không port: swipe-to-dismiss để forget (thay bằng menu + long press), `UpdateBanner`, `PushTile`, `lock` settings action (chờ MC-F2 / MC-F3 / push), `menu_action.dart` (thuộc MC-B5) và `link_source.dart` (deep link, MC-D3).
- Chưa có push waiting override (`pushWaitingOverrideProvider`): số waiting chỉ từ workspace cache.
- Strip đếm theo cache workspace, chưa trừ các câu đã trả lời trong phiên (`answeredProvider`, thuộc MC-D4).
- Flutter đặt `activeMachine` + `openMachines` để suy ra live set; ở đây tap máy gọi `setLive(setOf(id))` (một máy live). Workspace WP quyết định có giữ thêm máy khác không.
- `RemoteHomeSource` chưa có test với `RemoteHost` thật (chỉ fake `HomeSource`).
- Kit thêm: `OrreryIconTile`, `LinkDot`, `CountBadge`, `rememberNowMillis`.
