# mac scene snapshot (WP-09.7 mac)

Test target `SceneSnapshotTests` (`apps/mac/Tests/SceneSnapshotTests/`), baseline ảnh ở `baseline/` cùng thư mục, tên `<scene>--<theme>--<locale>--<width>.png`.

| File | Việc |
|---|---|
| `SceneHarness.swift` | `SceneSpec` (thêm `themes` ghi đè danh sách theme, `settle` giây chờ layout), `SceneHarness.run`: 3 theme core x locale (vi mọi scene, en chỉ `longText`), host `NSHostingView` 1280x800 scale 1, chụp bằng `cacheDisplay` ra PNG; so bằng `Snapshotting.image(precision 0.997, perceptualPrecision 0.98).diffing` |
| `DataSceneTests.swift` | settings-general / settings-remote, devices, disk, prompts, dialog-palette, dialog-jump (fixture `SettingsFixtures` / `RunFixtures` / `DiskFixtures` / `AgentToolsFixtures` qua `FakeChannels`) |
| `MonitorSceneTests.swift` | rail, inbox, orbit-grid, orbit-board (`SampleData.snapshot` + `peers`) |
| `UsageHistorySceneTests.swift` | usage (1280 3 theme, 375 + 2560 dark), history (1280 3 theme, 375 dark); clock tiêm: `UsageModel.clock`, `HistoryModel.update(now:)`, múi giờ UTC; fixture `CoreUsage` + feed qua `MonitorState.apply` |
| `WorkspaceSceneTests.swift` | terminal (HubTerminalView chưa spawn, `feed(byteArray:)` byte cố định, nhét vào `TerminalRegistry.views`), files (`SampleFileSource`), changes (`SampleGitSource`), workspace-canvas 3 pane (1280 3 theme, 375 + 2560 dark), shell-empty (AppRailView + RailView + WorkspaceView rỗng, `AgeClock` cố định) |
| `GitSceneTests.swift` | git-log (`GitLogView` fixture 5 dòng), git-diff (`DiffView` inline) |

Env: `ORRERY_SNAP_RECORD=1` ghi baseline; `ORRERY_SCENES_OUT=<dir>` chỉ chụp ra dir (không so), do `shots.mjs` đặt; `ORRERY_SCENES_ONLY=<tên,tên>`; `ORRERY_SCENES_LOCALES=vi,en`.
Không chạy env nào = so với baseline, thiếu baseline thì FAIL.

Node: `scenes.json` thêm cờ `mac: true` (scene mac có) và `platforms: ["mac"]` (scene chỉ mac, win bỏ qua), set `mac`; `apps/e2e-native/shots.mjs record|check --platform mac` gọi `lib/shots-mac.mjs` (`swift test --filter SceneSnapshotTests`, gom PNG vào `out/shots/captured`) rồi dùng lại cổng pixel 0,3% + ui-compare của win.

B17A (`WorkspaceSceneTests`): `shell(stop:clip:)` ghép AppRailView + RailView + card; shell-monitor = OrbitView grid (baseline đã ghi, 3 theme vi 1280); shell-workspace / shell-files dùng `clip: false` (CardFrame test, không `clipShape`) vì `shellCard` clip bo góc làm NSView SwiftTerm không vào `cacheDisplay` (terminal ra trống); 2 scene này chưa ghi baseline (build bị chặn), cần ghi + xem lại terminal có chữ.

Chưa phủ: theme cũ. Pane terminal trong shell-workspace / shell-files vẫn trống (NSView SwiftTerm không vào ảnh kể cả không clip); nội dung terminal kiểm ở scene `terminal--*`. Scene width 375: usage header tràn (Segmented không co), cần xem khi duyệt.

Liên kết: `.planning/native-ui/wp/MAC-09.7-report.md`, `e2e-map.md`, test cũ cùng nhóm `OrreryUISnapshotTests`, `FeatureGitTests/GitLogSnapshotTests`.
