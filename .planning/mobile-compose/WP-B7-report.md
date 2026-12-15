# WP MC-B7 report: feature/monitor (Quỹ đạo)

Trạng thái: xong. `./gradlew -Porrery.skipRust=true :app:testDebugUnitTest :app:verifyRoborazziDebug :app:assembleDebug` xanh (328 test toàn app, 0 fail; 78 test là của WP này). Debug only, không commit.

## File

Main (`apps/android/app/src/main/kotlin/dev/ccm/orrery/remote/`):

- `feature/monitor/api/MonitorApi.kt`: `MonitorRoute(machineId, terminalId)` (NavKey) và `interface MonitorEntry { Tab(machineId, onOpenPane, modifier, topBar), Detail(machineId, terminalId, onBack, onOpenPane, modifier), TimelineStrip(machineId, terminalId, modifier) }`.
- `feature/monitor/domain/`: `MonitorModel` (parseMonitor, railOfStatus, baseName), `MonitorFilter` (filter, flatten, groupByState, filterCounts), `MissionFilter`, `SubagentTimeline` (G9), `SessionActivity`, `Elapsed` (shortElapsed, compactCount, megabytes, clockText), `IsoTime`, `JsonRead`, `MonitorSource` (interface + `MonitorInput`, `RenameOutcome`), `MonitorFeed` (parse chỉ khi snapshot đổi, chạy trên dispatcher nền), `MonitorScreenState`.
- `feature/monitor/data/RemoteMonitorSource.kt`: nối `MachineStore.view` + `MachineConnection.states/rtt` thành `MonitorInput`; `rename` gửi `terminal.alias` qua `session.request` (interface hẹp, không có command layer chung).
- `feature/monitor/ui/`: `MonitorScreen` (+ `SizeNotice`), `SessionCards` (card + row + `SinceText`), `SessionDetailScreen`, `SessionDetailParts` (head, facts, context bar, subagents, activity), `SubagentTimelineStrip` (+ `TimelineBars`), `MissionFilterRow`, `MonitorViewModel`, `SessionDetailViewModel`, `RenameFlow`, `MonitorTabContent`, `MonitorLabels`.
- `feature/monitor/di/MonitorModule.kt`: `MonitorModule : MonitorEntry` (ViewModel factory theo máy) + `EntryProviderScope.monitorEntries(entry, onBack, onOpenPane)`.
- `core/kit/Bars.kt` (mới, generic): `OrreryProgressBar`, `OrreryTrackBar`, `OrreryDivider`.
- `core/prefs/{ViewPrefs,ViewPrefsStore,ViewPrefsRepository}.kt` (mới): `ViewPrefs`/`ViewMode` port 1:1 từ `view_prefs.dart`, `FileViewPrefsStore`, `ViewPrefsRepository`.
- `res/values{,-vi}/strings_monitor.xml`: 3 key (`mon_expand`, `mon_collapse`, `mon_branch`). Mọi chuỗi còn lại dùng lại key `strings_arb.xml`.

Test (`app/src/test/kotlin/dev/ccm/orrery/`): `feature/monitor/{MonitorFixtures,FakeMonitorSource,MonitorModelTest,MonitorFilterTest,SubagentTimelineTest,SessionActivityTest,ElapsedTest,MonitorViewModelTest,MonitorUiTest,MonitorScreenshotTest}.kt`, `core/prefs/ViewPrefsTest.kt`, `core/kit/KitBarsScreenshotTest.kt`.
Ảnh Roborazzi (`app/src/test/screenshots/`): `monitor_tab_{light,dark}_en`, `monitor_tab_light_vi`, `monitor_grouped_dark_en`, `monitor_detail_light_en`, `monitor_timeline_light_en`, `kit_bars_{light,dark}_en`.

## Hành vi

- Tab: top bar (tên máy + `LinkPill` + nút đổi view mode), `SizeNotice` (limit có nút Thử lại; trimmed chỉ 1 dòng), hàng filter (All / Running / Waiting / Idle kèm count), danh sách card; chế độ Alternate ẩn filter và gom theo trạng thái (header "TRẠNG THÁI, n" + 1 card chứa các row). Tap vào card mở chi tiết, long press mở hộp đổi tên.
- Chi tiết: head (agent, project, branch, "Since HH:mm", máy), facts (waiting for, tool, context bar 3 màu theo 65 / 85, model + tokens), cây subagent theo depth, 12 activity gần nhất (kind bad = đỏ), nút "Open terminal" gọi `onOpenPane(terminalId)`.
- `MonitorEntry.Tab` tự giữ trạng thái chi tiết bên trong (BackHandler) nên host chỉ cần `onOpenPane`. Host muốn route riêng dùng `MonitorRoute` + `monitorEntries`.
- Chưa có snapshot: shimmer (`LoadingState`); offline / terminal mà vẫn chưa có snapshot: empty state như Flutter.
- Đổi tên: role chưa `Full` thì toast `role_need_full`, không mở hộp; lỗi role từ desktop toast `err_role_denied`, lỗi khác toast `kit_error_title`.
- `SinceText` cập nhật mỗi 20 giây (`rememberNowMillis`); timeline mở ra thì đếm mỗi 1 giây khi còn subagent đang chạy.
- Parse snapshot chạy ngoài main thread, bỏ qua khi snapshot không đổi (so identity), nên patch workspace không kích parse lại.

## Khác Flutter

- `mission_page.dart`: chỉ port phần thuần (`MissionFilter`, `matchesMission` trên `MissionPane`) và `MissionFilterRow`. `MissionBody` ghép `PaneGrid` / `PaneInfo` / `openSession` / `showTabActions` của workspace nên để MC-B1 ghép (hàng filter đã có, grid thì MC-B1 gắn dưới).
- ViewPrefs lưu cùng file `files/view_prefs.json` với Flutter (path_provider `getApplicationSupportDirectory` = `filesDir`), cùng JSON, nên prefs sống qua update tại chỗ. Không dùng DataStore.
- `parseMonitor`: khi terminal không có main agent, Dart walk `null` hai lần nên subagent mồ côi bị nhân đôi; Kotlin chỉ walk một lần và có `visited` chống vòng lặp parent. Gom project theo cwd vẫn giữ hành vi Dart (tên lấy từ cwd của session xử lý sau cùng).
- Menu "More > Rename" ở chi tiết thành nút bút chì trực tiếp (kit chưa có popup menu).
- `SizeNotice` limit dùng `NoticeCard` kit (không còn khung tự vẽ), trailing là nút Ghost.
- Không có `AnimatedRename` / `AnimatedItems`; chuyển cảnh chỉ còn `quietSize` ở filter + strip.
- Thêm trạng thái shimmer lúc chờ snapshot (Dart hiện empty state ngay).
- Timeline: `SubagentTimelineStrip` nhận `snapshot` + `nowMillis`; `MonitorEntry.TimelineStrip(machineId, terminalId)` tự lấy snapshot.

## Test

- Pure JUnit: model (14), filter + mission (5), timeline (6, gồm test Dart `pipeline_model_test` G9), activity (6), elapsed / iso (4), ViewPrefs + file Flutter format + repository (8), ViewModel với fake source (10).
- Robolectric Compose (17 trong `MonitorUiTest`, port `monitor_wp31_test`): card + tool line + count, filter chip chọn, hiển thị đúng khi filter, view mode gom nhóm và ẩn filter, nút toggle, tap / long press, limit (có / không có bytes) + retry, trimmed, empty, loading, chi tiết (facts, SUB-AGENTS, activity, open terminal), chi tiết đang chờ, session không còn, timeline đóng / mở / rỗng, `MissionFilterRow`.
- Roborazzi: 7 ảnh monitor + 2 ảnh kit bars, `verifyRoborazziDebug` xanh.
- Không port: test "removed session slides out" (không còn AnimatedItems), `ui_screens_test` mission (cần PaneGrid).

## Chưa verify / rủi ro

- Chưa nhìn ảnh Roborazzi bằng mắt (hook giới hạn đọc ảnh của phiên); mới chắc về assertion text / tag. Lead nên xem 7 ảnh `monitor_*` một lần.
- Hộp `NameDialog` (kit) treo `waitForIdle` trong Robolectric (cursor blink của text field). Chưa có test UI cho hộp đổi tên; logic đổi tên được test ở `MonitorViewModelTest`. Nên xử ở kit (MC-A1).
- Chưa thử trên emulator / máy thật; không bật emulator, không có ảnh tạm cần xoá.
- Chưa có timeout "chờ snapshot quá lâu thì lỗi + Thử lại" (chỉ shimmer rồi empty khi offline).
- `host.machines.all` đọc 1 lần để lấy tên máy; đổi tên máy lúc đang mở tab thì tên cũ tới lần vào lại.

## Shared-file edits cho lead (merge tay)

`core/di/AppGraph.kt` (7 dòng):

```
import dev.ccm.orrery.remote.core.prefs.FileViewPrefsStore
import dev.ccm.orrery.remote.core.prefs.ViewPrefsRepository
import dev.ccm.orrery.remote.feature.monitor.api.MonitorEntry
import dev.ccm.orrery.remote.feature.monitor.di.MonitorModule
...
val viewPrefs: ViewPrefsRepository by lazy { ViewPrefsRepository(FileViewPrefsStore(appContext.filesDir, io), appScope) }
val monitor: MonitorEntry by lazy { MonitorModule(host, viewPrefs) }
```

Không sửa `AppNav` / manifest. Việc lead / MC-B1 cần làm:

- Workspace shell tab "Quỹ đạo": `graph.monitor.Tab(machineId, onOpenPane = { terminalId -> ... }, topBar = false nếu shell có top bar riêng)`.
- Pane terminal (MC-B3) dùng `graph.monitor.TimelineStrip(machineId, terminalId)` như `SubagentTimelineStrip` của Flutter.
- Nếu muốn route riêng: `monitorEntries(graph.monitor, onBack = navigator::back, onOpenPane = ...)` trong `entryProvider` của `AppNav`.
- `graph.viewPrefs` là instance duy nhất của `ViewPrefsRepository`: MC-B1 (`toggleWorkspace`) và MC-F1 (language / theme / followDesktop) phải dùng chung instance này, không tạo thêm (nhiều instance cùng ghi `view_prefs.json` sẽ đè nhau).
- Dòng cho `.code_index/android.md`: `feature/monitor` (Quỹ đạo: `MonitorEntry` api, `MonitorModule`, domain thuần parseMonitor / timeline / activity), `core/prefs/ViewPrefs*` (file `files/view_prefs.json` cùng format Flutter), `core/kit/Bars.kt` (progress / track / divider).
