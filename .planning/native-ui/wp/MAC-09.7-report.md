# MAC-09.7 report: snapshot L4 nửa mac

## Làm được

- Target test mới `SceneSnapshotTests` (`apps/mac/Tests/SceneSnapshotTests/`): `SceneHarness.swift` (ma trận + chụp + so), `DataSceneTests.swift`, `MonitorSceneTests.swift`, `GitSceneTests.swift`. 13 test, 13 scene.
- Ma trận theo SPEC-09 5.3 và `scenes.json`: 3 theme core (orrery-light, orrery-dark, galaxy), locale vi mọi scene, en chỉ scene `longText`, width 1280x800 (scale 1 để ảnh nhỏ, không phụ thuộc màn retina). Tên ảnh `<scene>--<theme>--<locale>--<width>.png`.
- Fixture có sẵn, không mạng, không app thật: `SettingsFixtures`, `RunFixtures`, `DiskFixtures`, `AgentToolsFixtures` qua `FakeChannels`; `SampleData.snapshot` / `peers` / `localQuestions`; git log và diff dựng lại gọn từ `GitLogSnapshotTests` / `GitDiffSnapshotTests` (không import chéo được giữa 2 test target, trùng ~40 dòng fixture, test cũ giữ nguyên).
- Hook `apps/e2e-native`: `scenes.json` thêm cờ `mac: true` / `platforms: ["mac"]` + set `mac`; `lib/shots.mjs` `expandMatrix({platform})` lọc theo nền tảng, `baselineDirFor('mac')` trỏ `apps/mac/Tests/SceneSnapshotTests/baseline` (spec ghi `OrreryUITests/__Snapshots__`, đổi vì target đó không có dep snapshot); `lib/shots-mac.mjs` `captureMac` chạy `swift test --filter SceneSnapshotTests` với env, gom PNG vào `out/shots/captured`; `shots.mjs` mac không cần `--exe`, dùng lại cổng pixel 0,3% + ui-compare >= 97 của win.
- Test node: `node --test apps/e2e-native/lib` 25/25 xanh (thêm 1 test mac; 3 lệnh CLI cũ ghim `--platform win` cho ổn định trên mac).

## Scene đã có (13) và còn thiếu

Có: `dialog-palette`, `dialog-jump`, `settings-general`, `settings-remote`, `devices`, `disk`, `prompts`, `git-log`, `git-diff`, `rail`, `inbox`, `orbit-grid`, `orbit-board`.

Thiếu view / fixture mac (chưa chụp):
- `usage`: `UsageModel` tính ngày theo hôm nay, baseline đổi mỗi ngày; cần clock tiêm vào.
- `history` / recap: `HistoryModel` dùng `Date()`, cùng lý do.
- `workspace canvas` (`shell-workspace`): `WorkspaceView` cần `PaneContent` + `AppModel`, chưa có fixture nhẹ.
- `terminal`: `HubTerminalView` (SwiftTerm), chưa có cách chụp ổn định.
- `shell-empty`, `shell-monitor`, `shell-files`: cần app shell + `seed` (win chưa cài `seed` nên cũng chưa chụp).
- `files`, `changes pane`: `FilesModel` / `ChangesModel` cần `FileSource` / `GitSource` giả.
- Width 375 / 2560 và theme cũ (xcode-light, dracula): chưa làm (mac desktop, ngoài bộ nhỏ).
- Một vài thứ trang trí: scene palette / jump có dải trên nền hơi sáng hơn do `kitSurface` + padding, ảnh nhất quán giữa các lần chạy nên không ảnh hưởng so.

## Dung lượng

66 ảnh, 6,6 MB (`du -sh` thư mục `baseline`, max 174 KB / ảnh). Cộng thêm vào repo ~6,6 MB, dưới mức 30 MB, không cần LFS lúc này. Nếu mở thêm width / theme cũ thì tính lại (ước lượng 5 theme x 2 locale ~ x1,7).

## Lệnh

- Ghi baseline (Swift thuần): `cd apps/mac && ORRERY_SNAP_RECORD=1 swift test --filter SceneSnapshotTests`
- So (Swift thuần, thiếu baseline thì FAIL): `cd apps/mac && swift test --filter SceneSnapshotTests`
- Qua `shots.mjs` (pixel + ui-compare, report `apps/e2e-native/out/shots/report.json`): `node apps/e2e-native/shots.mjs list --platform mac`, `node apps/e2e-native/shots.mjs check --platform mac [--scene a,b] [--theme x] [--locale vi]`, `node apps/e2e-native/shots.mjs record --platform mac`
- Cần `node scripts/mac-core.mjs` trước nếu `OrreryCore.xcframework` cũ so với Rust.

## Kết quả test

- `swift test --filter SceneSnapshotTests` (record) 13/13, rồi lần 2 không record: 13/13 so khớp baseline (ổn định, kể cả scene có text giờ tương đối "4m", "9m").
- `node apps/e2e-native/shots.mjs check --platform mac --scene rail,disk,dialog-jump --theme orrery-dark`: pass 5, fail 0.
- Kiểm bằng mắt 2 ảnh (inbox, dialog-jump dark vi): đúng nội dung, tiếng Việt hiển thị đúng. `img-sheet.mjs` không ra file trên máy này nên không gộp sheet.
- Chạy đủ `swift test --filter SnapshotTests` (bộ cũ + SceneSnapshotTests): 0 failure.

## Hook Sources

Không sửa file nào trong `apps/mac/Sources`. `Package.swift`: thêm 1 target test `SceneSnapshotTests` (deps Feature* + SnapshotTesting, `exclude: ["baseline"]`), không đổi dependency.

## Chờ chủ nhân

1. Duyệt lô baseline đầu (66 ảnh, SPEC 5.5) trước khi coi là chuẩn.
2. Câu treo c (LFS): tạm không cần ở mức 6,6 MB.
3. Cần clock tiêm vào `UsageModel` / `HistoryModel` nếu muốn thêm scene usage / history (sửa Sources, ngoài phạm vi lần này).
