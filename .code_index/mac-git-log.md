# mac Git Log: bảng commit + graph + filter + chi tiết + diff (MAC-P7.12)

Report: `.planning/native-ui/wp/MAC-P7.12-report.md`. Logic thuần là core-vm `git_refs::LogState` (reducer, golden đã xanh) + `graph::extend_graph` + `query::to_query`; exec git là core-desk `preview::log` (đọc, không ghi). Swift chỉ giữ state hiển thị và vẽ.

## ffi-swift (file mới, không đụng core-vm)
- `apps/core/crates/ffi-swift/src/git_log_ffi.rs`: object `GitLogFfi` bọc `LogState` (`start`, `reload`, `refresh_if_moved`, `set_cwd`, `dispose`, `load_more`, `select`, `set_filters(patch_json)`, `debounce_fired`, `reveal`, `changes_updated`, `on_refs`, `on_page`, `on_commit`; mỗi lệnh trả mảng `LogCmd` JSON), `state_json` (flags, filters, detail, mode graph/flat, authors, head, refs, count, lanes), `rows_json(from, to)` (commit + labels đã parse + `GraphRow`).
- Hàm rời: `git_log_run(cmd_json)` (chạy Refs / Page / Commit qua `core_desk::preview::log`, trả reply JSON), `git_log_contains`, `git_log_diff(root, hash, path, whitespace, orig)` (context full).
- `Cargo.toml` thêm `core-desk`; `lib.rs` chỉ thêm `mod` + `pub use`. Test: `cargo test -p ffi-swift git_log` (4, repo git thật trong tmp).

## Bridge
- `OrreryBridge/Git/GitLogCore.swift`: `GitLogEngine` (bọc `GitLogFfi`, tz + now tự thêm), `GitLogCmd.parse`, `GitLogSnapshot`, `GitLogRow`, `GitGraphRow`, `GitLogFilters` (+ `clearPatch`), `GitCommitDetail` / `GitCommitFile`, `GitCommitDiff`, `GitLogEngine.{run, contains, diff}` (static, gọi từ `Task.detached`).

## FeatureGit/Log
- `GitLogModel.swift`: `@Observable`, `drive(cmds)` chạy Refs / Page / Commit nền rồi nạp reply lại reducer; debounce 250 ms là `Task.sleep`; `sync()` đổi snapshot, tải full rows khi page đầu, chỉ đuôi khi append (`needFull`). `rowAppeared(hash)` load more khi còn 40 dòng cuối.
- `GitLogModel+Detail.swift`: chọn file (`wantPath` giữ khi đổi commit), tải diff (`GitLogEngine.diff` rồi `DiffCore.inline` / `split`, token chống stale), expand fold, layout inline / split (key `ccm.mac.log.v1.layout`), bước file / commit / block, `openCommit` (full diff), `findBranches`, copy, menu commit (copy hash, copy message, show diff) và menu file. `LogFileTree` dựng cây file.
- `GitLogFilterBar.swift`: text + regex + match case, KitSelect branch / user / date (+ from / to khi custom), menu paths (NSOpenPanel, `GitLogPaths.relative`), clear, refresh, note ngoài repo.
- `GitLogTable.swift`: `KitTable` (NSTableView) cột main (graph + merge + label + subject) / author / date, id `kit.table.git.log`, chọn, double click mở diff, menu chuột phải, load more, error / empty / shimmer. `GraphCellLayout.swift`: hình học lane (`x`, `width`, `segments` dedupe, tối đa 30 lane) + `GitGraphCell` (`Canvas`, màu `model1..8`).
- `GitLogSide.swift`: files (`KitOutline`) + chi tiết commit; `GitLogDiffPanel.swift`: header (file prev / next, block, commit mới / cũ, layout, expand, hide) + `DiffView` / `SplitDiffView` của P7.5 (không revert); `GitLogView.swift`: 3 vùng (bảng + diff dưới, side phải) với `SplitDivider` + `LogRowDivider`, độ rộng / tỷ lệ lưu ở `ccm.mac.log.v1.*`; `GitLogMetrics.swift`.
- Đã gắn Router (MAC-WIRE-LOG): `PaneSource.log` + `SavedKind.log` (`FeatureWorkspace/Model/{WorkspaceLayout,SavedLayout}.swift`, icon `.branch`), `Router/AppModel+GitLog.swift` (`logModel(for:)` cache theo tab, `logModel(tabId:)`, `repoStatusLoaded(repo)`, `refreshOpenLogs()`), `Router/ToolModelCache.swift` (changes / files / logs theo tab, `drop(tabId)` gọi `stop()` của log), case `.log` trong `PaneContent` (`RootView.swift`).
- Lệnh mở: `CommandId.gitLog` (Cmd+Shift+L, `cmd.gitLog`) xử lý trong `AppModel+Pages.performTool` bằng `openTool(.log, cwd: toolCwd)` (palette tự có vì lấy từ `CommandId.allCases`; menu View có mục); menu "..." của pane (`WorkspaceView.menu`); nút "Log" trong thanh ChangesView (`ChangesContext.openLog`). Tab title `log.tab`, dedupe theo (source, cwd) như Changes / Files.
- Refresh không polling: `ChangesModel.onLoaded(repo)` (sau mỗi `load()`: mở pane, refresh, stage, commit) gọi `repoStatusLoaded` rồi `GitLogModel.refreshIfMoved()` của mọi pane log cùng repo; `appBecameActive` gọi `refreshOpenLogs()`. `refreshIfMoved` của core chỉ reload khi HEAD / refs đổi. Không dùng `changes_updated` của `GitLogFfi` (`refreshIfMoved` đủ).

## Test id
`kit.pane.git.log`, `.git.log.table`, `.git.log.side`, `.git.log.details`, `.git.log.diff`, `.git.log.error`, `.git.log.fatal`; `kit.table.git.log` (+ `.row.<hash>`), `kit.outline.git.log.files`, `kit.row.git.log.file.<path>`; `kit.input.git.log.text|from|to`; `kit.select.git.log.branch|user|date`; `kit.chip.git.log.regex|matchCase`; `kit.menu.git.log.paths`; button `git.log.clear|refresh|preview|retry|copyHash|copyEmail|contains`, `git.log.diff.back|prevFile|nextFile|newer|older|expand|hide`.

## Test
`FeatureGitTests/GitLogTests` (hình học graph, cây file, path, metrics, parse cmd, model trên repo git thật: load / filter / branch / select / diff / full / split / root commit / contains / menu / path filter / lỗi / không ghi repo), `GitLogSnapshotTests` (`git.log` dark + light, `graph`).

## Watcher git (MAC-B6)

- `OrreryBridge/Git/RepoWatcher.swift`: core Rust không có watcher qua FFI (win có `apps/win/src/vm/watch.rs` riêng, không dùng chung được), nên mac có bản Swift. `RepoWatchFilter.relevant` (cùng luật win: `.git` chỉ `index` / `HEAD` / `refs`, bỏ `.git/objects`, `index.lock`, `target`, `node_modules`, `build`, `dist`, `.gradle`, `.next`, `.idea`, `DerivedData`), `TickDebouncer` (400 ms, max 2 s), `FSEventsRepoWatcher` (1 stream FSEvents file-level, root không tồn tại trả nil), `ManualRepoWatcher` / `NoRepoWatcher` cho test và fixture, `RepoWatchHandle` (hủy khi deinit).
- `ChangesModel(watcher:)` + `ChangesModel+Watch.swift`: `setVisible(true)` (onAppear) bật watch và reload nếu đã load 1 lần, `setVisible(false)` (onDisappear / `ToolModelCache.drop`) tắt watch + hủy `numstatTask`; `deinit` hủy `numstatTask` + `watchTask`. Tick gọi `load()` (git đọc dùng `GIT_OPTIONAL_LOCKS=0` nên không tự ghi `.git/index` gây vòng lặp).
- `GitLogModel(watcher:)` + `GitLogModel+Watch.swift`: lệnh `.watch` / `.unwatch` của engine Rust (`GitLogCmd.root`) giờ được thực thi; tick gọi `refreshIfMoved()`; ẩn view tắt watch, hiện lại thì `refreshIfMoved()`.
- `Router/ToolModelCache.watcher` (mặc định `FSEventsRepoWatcher`) truyền vào cả 2 model.
