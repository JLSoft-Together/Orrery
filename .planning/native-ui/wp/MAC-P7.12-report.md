## MAC-P7.12 (Log mac: bảng, graph, filter, menu commit, chi tiết, diff)

### Đã làm
- ffi-swift (file mới, không sửa core-vm): `apps/core/crates/ffi-swift/src/git_log_ffi.rs`. Object `GitLogFfi` bọc `LogState` của core-vm (reducer đã có golden), hàm `git_log_run` / `git_log_contains` / `git_log_diff` chạy git qua `core_desk::preview::log` (chỉ đọc). `lib.rs` chỉ thêm `mod` + `pub use`; `Cargo.toml` thêm `core-desk`; `Cargo.lock` thêm 1 dòng.
- Bridge: `OrreryBridge/Git/GitLogCore.swift` (`GitLogEngine`, kiểu Codable của snapshot / row / detail / filters).
- FeatureGit/Log (8 file): `GitLogModel`, `GitLogModel+Detail`, `GitLogFilterBar`, `GitLogTable`, `GraphCellLayout` (+ `GitGraphCell` Canvas), `GitLogSide`, `GitLogDiffPanel`, `GitLogView`, `GitLogMetrics`.
- Kit: `Icon.chevronLeft`; `KitTable` cuộn tới dòng khi selection đổi bằng code (stepCommit).
- i18n: 82 key `log.*` (en + vi) trong `Localizable.xcstrings`.
- Index: `.code_index/mac-git-log.md`, dòng `lookup-native.md`, dòng `_meta.md`.
- Package.swift: `FeatureGitTests` thêm `OrreryUI` + `SnapshotTesting`, `exclude: ["__Snapshots__"]`.

### Quyết định
- Dùng `LogState` thay vì viết lại: Swift chỉ chạy các `LogCmd` (Refs / Page / Commit) trên `Task.detached` rồi nạp reply lại; debounce 250 ms là `Task.sleep`. Stale run, LRU detail, flat / graph mode, authors đều từ core.
- Bảng là `KitTable` (NSTableView) mọi cỡ, không dùng LazyVStack.
- Diff dùng `DiffCore` + `DiffView` / `SplitDiffView` của P7.5, `canRevert = false` (Log chỉ đọc).
- Màu graph lấy `tokens.model1..8`.

### Lệch spec / treo
- Chưa gắn Router: cần `PaneSource.log` (FeatureWorkspace), `AppModel.logModel(for:)`, case `.log` trong `PaneContent` (RootView), lệnh mở. File dùng chung đang do MAC-WIRE sửa nên không đụng; `GitLogView(model:)` đã sẵn. Vì vậy chưa mở được trong app Debug, E: git-log / git-log-diff chưa chạy.
- Chưa có watch tự refresh khi repo đổi (cmd `Watch` bỏ qua); có nút refresh + `model.refreshIfMoved()` / `changesUpdated` để nối với WP-08.P7.13 / WP-10.
- Chưa có: refs tree + toolbar (P7.13), phím tắt J / K / Cmd+C / Alt+mũi tên trên bảng, F7, session chips (CommitChips), undo commit, PrPanel.
- Trường date custom là ô chữ `YYYY-MM-DD` (không có date picker).
- Ảnh snapshot cần chủ nhân duyệt (C32): xem danh sách bên dưới.

### Test
- `cargo test -p ffi-swift git_log`: 4 xanh (repo git thật trong tmp: load + graph, filter flat + debounce, diff + contains, repo hỏng); `git_diff` 5 xanh.
- Swift (chạy trong package tạm gồm OrreryFFI / Bridge / UI / FeatureGit vì `swift test` cả package đang gãy ở `FeatureRun/DevicesConnect.swift:57` của agent Devices: `DevResult` không conform `Error`): `GitLogLayoutTests` 9, `GitLogModelTests` 13 (repo git thật: load, filter, branch, select, preview diff, full + split, root commit, contains, menu, path filter, repo hỏng, không ghi repo), `GitLogSnapshotTests` 2; cùng `DiffCoreTests`, `ChangesModelTests`, `GitWriteFlowTests`, `OrreryUITests`, `OrreryUISnapshotTests` (gồm KitTable sau khi đổi autoresizing) xanh.
- Chưa chạy `swift test` đủ bộ package thật vì lỗi trên; chạy lại khi FeatureRun build được.

### Snapshot mới cần duyệt (C32)
`apps/mac/Tests/FeatureGitTests/__Snapshots__/GitLogSnapshotTests/`: `testGitLog.orrery-dark.png`, `testGitLog.orrery-light.png` (`git.log`), `testGraphCellDark.graph.png`. Đã tự đọc lại: bảng + graph + label + filter 2 hàng + side files / chi tiết đúng bố cục; cây file ở snapshot đang thu gọn (`.task` mở cây chạy sau frame chụp).

### Đổi file dùng chung
- `OrreryUI/Kit/KitTable.swift`: `uniformColumnAutoresizingStyle` (cột main co giãn khi có cột rộng cố định) và cuộn tới dòng khi selection đổi bằng code mà dòng chưa hiện.
- `OrreryUI/Kit/Icon.swift`: `chevronLeft`. `Package.swift`: dòng `FeatureGitTests`. `Localizable.xcstrings`: 82 key `log.*` thêm cuối.
