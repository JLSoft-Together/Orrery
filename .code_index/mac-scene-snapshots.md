# mac scene snapshot (WP-09.7 mac)

Test target `SceneSnapshotTests` (`apps/mac/Tests/SceneSnapshotTests/`), baseline ảnh ở `baseline/` cùng thư mục, tên `<scene>--<theme>--<locale>--<width>.png`.

| File | Việc |
|---|---|
| `SceneHarness.swift` | `SceneSpec`, `SceneHarness.run`: 3 theme core x locale (vi mọi scene, en chỉ `longText`), host `NSHostingView` 1280x800 scale 1, chụp bằng `cacheDisplay` ra PNG; so bằng `Snapshotting.image(precision 0.997, perceptualPrecision 0.98).diffing` |
| `DataSceneTests.swift` | settings-general / settings-remote, devices, disk, prompts, dialog-palette, dialog-jump (fixture `SettingsFixtures` / `RunFixtures` / `DiskFixtures` / `AgentToolsFixtures` qua `FakeChannels`) |
| `MonitorSceneTests.swift` | rail, inbox, orbit-grid, orbit-board (`SampleData.snapshot` + `peers`) |
| `GitSceneTests.swift` | git-log (`GitLogView` fixture 5 dòng), git-diff (`DiffView` inline) |

Env: `ORRERY_SNAP_RECORD=1` ghi baseline; `ORRERY_SCENES_OUT=<dir>` chỉ chụp ra dir (không so), do `shots.mjs` đặt; `ORRERY_SCENES_ONLY=<tên,tên>`; `ORRERY_SCENES_LOCALES=vi,en`.
Không chạy env nào = so với baseline, thiếu baseline thì FAIL.

Node: `scenes.json` thêm cờ `mac: true` (scene mac có) và `platforms: ["mac"]` (scene chỉ mac, win bỏ qua), set `mac`; `apps/e2e-native/shots.mjs record|check --platform mac` gọi `lib/shots-mac.mjs` (`swift test --filter SceneSnapshotTests`, gom PNG vào `out/shots/captured`) rồi dùng lại cổng pixel 0,3% + ui-compare của win.

Chưa phủ (chưa có view / fixture không phụ thuộc giờ): usage (ngày tính theo hôm nay), history / recap (HistoryModel dùng `Date()`), workspace canvas (cần PaneContent + terminal), terminal (SwiftTerm), shell-empty / shell-monitor / shell-workspace / shell-files (cần app shell + seed), files (FilesModel cần FileSource), changes pane.

Liên kết: `.planning/native-ui/wp/MAC-09.7-report.md`, `e2e-map.md`, test cũ cùng nhóm `OrreryUISnapshotTests`, `FeatureGitTests/GitLogSnapshotTests`.
