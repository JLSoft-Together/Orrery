# mac Git Log: bảng commit + graph + filter + chi tiết + diff (MAC-P7.12)

Report: `.planning/native-ui/wp/MAC-P7.12-report.md`. Logic thuần là core-vm `git_refs::LogState` (reducer, golden đã xanh) + `graph::extend_graph` + `query::to_query`; exec git là core-desk `preview::log` (đọc, không ghi). Swift chỉ giữ state hiển thị và vẽ.

## ffi-swift (file mới, không đụng core-vm)
- `apps/core/crates/ffi-swift/src/git_log_ffi.rs`: object `GitLogFfi` bọc `LogState` (`start`, `reload`, `refresh_if_moved`, `set_cwd`, `dispose`, `load_more`, `select`, `set_filters(patch_json)`, `debounce_fired`, `reveal`, `changes_updated`, `on_refs`, `on_page`, `on_commit`; mỗi lệnh trả mảng `LogCmd` JSON), `state_json` (flags, filters, detail, mode graph/flat, authors, head, refs, count, lanes), `rows_json(from, to)` (commit + labels đã parse + `GraphRow`).
- Hàm rời: `git_log_run(cmd_json)` (chạy Refs / Page / Commit qua `core_desk::preview::log`, trả reply JSON), `git_log_contains`, `git_log_diff(root, hash, path, whitespace, orig)` (context full).
- Test: `cargo test -p ffi-swift git_log`.

## Bridge
- `OrreryBridge/Git/GitLogCore.swift`: `GitLogEngine` (bọc `GitLogFfi`, tz + now tự thêm), `GitLogCmd.parse`, `GitLogSnapshot`, `GitLogRow`, `GitGraphRow`, `GitLogFilters` (+ `clearPatch`), `GitCommitDetail` / `GitCommitFile`, `GitCommitDiff`, `GitLogEngine.{run, contains, diff}` (static, gọi từ `Task.detached`).

## FeatureGit/Log
- `GitLogModel.swift`: `@Observable`, `drive(cmds)` chạy Refs / Page / Commit nền rồi nạp reply lại reducer; debounce 250 ms là `Task.sleep`; `sync()` đổi snapshot, tải full rows khi page đầu, chỉ đuôi khi append (`needFull`). `rowAppeared(hash)` load more khi còn 40 dòng cuối.
- `GitLogModel+Detail.swift`: chọn file (`wantPath` giữ khi đổi commit), tải diff (`GitLogEngine.diff` rồi `DiffCore.inline` / `split`, token chống stale), expand fold, layout inline / split (key `ccm.mac.log.v1.layout`), bước file / commit / block, `openCommit` (full diff), `findBranches`, copy, menu commit (copy hash, copy message, show diff) và menu file. `LogFileTree` dựng cây file.
- `GitLogFilterBar.swift`: text + regex + match case, KitSelect branch / user / date (+ from / to khi custom), menu paths (NSOpenPanel, `GitLogPaths.relative`), clear, refresh, note ngoài repo.
- `GitLogTable.swift`: `KitTable` (NSTableView) cột main (graph + merge + label + subject) / author / date, id `kit.table.git.log`, chọn, double click mở diff, menu chuột phải, load more, error / empty / shimmer. `GraphCellLayout.swift`: hình học lane (`x`, `width`, `segments` dedupe, tối đa 30 lane) + `GitGraphCell` (`Canvas`, màu `model1..8`).
- `GitLogSide.swift`: files (`KitOutline`) + chi tiết commit; `GitLogDiffPanel.swift`: header (file prev / next, block, commit mới / cũ, layout, expand, hide) + `DiffView` / `SplitDiffView` của P7.5 (không revert); `GitLogView.swift`: 3 vùng (bảng + diff dưới, side phải) với `SplitDivider` + `LogRowDivider`, độ rộng / tỷ lệ lưu ở `ccm.mac.log.v1.*`; `GitLogMetrics.swift`.
- Đã gắn Router (MAC-WIRE-LOG): `PaneSource.log` + `SavedKind.log` (`FeatureWorkspace/Model/{WorkspaceLayout,SavedLayout}.swift`, icon `.branch`), `Router/AppModel+GitLog.swift` (`logModel(for:)` cache theo tab, `logModel(tabId:)`, `repoStatusLoaded(repo)`, `refreshOpenLogs()`), `Router/ToolModelCache.swift` (changes / files / logs theo tab, `drop(tabId)` gọi `stop()` của log), case `.log` trong `PaneContent` (`RootView.swift`).
- Lệnh mở: `CommandId.gitLog` (Cmd+Shift+L) qua `AppModel+Pages.performTool` + `openTool(.log, cwd: toolCwd)`; menu "..." của pane; nút "Log" trong ChangesView. Tab title `log.tab`, dedupe theo (source, cwd).
- Refresh không polling: `ChangesModel.onLoaded(repo)` gọi `repoStatusLoaded` rồi `GitLogModel.refreshIfMoved()` của mọi pane log cùng repo; `appBecameActive` gọi `refreshOpenLogs()`. `refreshIfMoved` chỉ reload khi HEAD / refs đổi.

## Test id
Tiền tố `kit.pane.git.log`, `kit.table.git.log`, `kit.outline.git.log.files`, `kit.input|select|chip|menu.git.log.*`, button `git.log.*` (clear, refresh, retry, copy, diff.back / prevFile / nextFile / newer / older / expand / hide).

## Test
`FeatureGitTests/GitLogTests` (hình học graph, cây file, path, metrics, parse cmd, model trên repo git thật: load / filter / branch / select / diff / full / split / root commit / contains / menu / path filter / lỗi / không ghi repo), `GitLogSnapshotTests` (`git.log` dark + light, `graph`).

## Watcher git (MAC-B6)

- Core Rust không có watcher qua FFI (win `apps/win/src/vm/watch.rs` riêng), mac có bản Swift; `TickDebouncer` 400 ms, max 2 s; `RepoWatchHandle` hủy khi deinit.
- `ChangesModel(watcher:)` + `ChangesModel+Watch.swift`: `setVisible(false)` (onDisappear / `ToolModelCache.drop`) tắt watch + hủy `numstatTask`. Tick gọi `load()` (git đọc dùng `GIT_OPTIONAL_LOCKS=0` nên không tự ghi `.git/index` gây vòng lặp).
- `GitLogModel(watcher:)` + `GitLogModel+Watch.swift`: lệnh `.watch` / `.unwatch` của engine Rust (`GitLogCmd.root`) giờ được thực thi; tick gọi `refreshIfMoved()`; ẩn view tắt watch, hiện lại thì `refreshIfMoved()`.
- `Router/ToolModelCache.watcher` (mặc định `FSEventsRepoWatcher`) truyền vào cả 2 model.

## Watcher git sau MAC-FIX-B6

- File: `RepoWatcher.swift` (filter, handle, protocol, `NoRepoWatcher`, `TickDebouncer`), `RepoLocation.swift`, `FSEventsRepoWatcher.swift` (watcher + `RepoWatchHub` + `RepoStream`). `ManualRepoWatcher` chuyển sang `Tests/FeatureGitTests/ManualRepoWatcher.swift`.
- `RepoLocation.resolve(root)`: 1 lệnh `git rev-parse --show-toplevel --absolute-git-dir --git-common-dir` trên queue nền, realpath cả 3; nil khi không phải repo, top là `/` hoặc `$HOME`.
- `watchPaths`: top + git-dir / common-dir nếu nằm ngoài top (worktree: `index` / `HEAD` ở `<main>/.git/worktrees/<name>`, `refs` ở `<main>/.git`).
- Filter: git-dir nhận `index`, `HEAD`, `refs`, `packed-refs`; common-dir chỉ `refs`, `packed-refs`; top bỏ `.git` + `skipDirs` (thêm `.build`, `Pods`, `.venv`, `venv`, `__pycache__`, `.dart_tool`, `.swiftpm`, `.cache`, `.turbo`, `coverage`, `out`). Không dùng `git check-ignore` (process theo lô trên queue event, thêm trễ; `skipDirs` đủ).
- `RepoWatchHub`: 1 serial queue cho attach, callback, debounce, stop; 1 stream mỗi top-level (đếm subscriber). Stop + Invalidate + Release trên đúng queue callback, `RepoStream` sống thêm 1 block `queue.async`, callback kiểm `alive`: không use-after-free.
- `WatchRoot`: `RootChanged` thì đóng stream + `onChange` 1 lần. `watch()` trả handle ngay, cancel trước khi resolve xong thì không mở stream.
- `ChangesModel.setVisible(true)` tạo `loadTask` (huỷ cũ), `stopWatch` huỷ; `ChangesView` bỏ `.task { load }`: mỗi lần hiện load 1 lần.

## Watcher git sau MAC-FIX-B6b

- `RootChanged`: hub đóng stream rồi tự resolve + attach lại mọi sub (giữ `onChange`, lưu `roots[id]`). Attach thành công thì debounce poke 1 lần (bù thay đổi trong lúc resolve, stream mở `SinceNow`). Root mất / resolve fail: `RepoWatchHandle.isActive == false` + `onChange` 1 lần (khi re-attach).
- `RepoWatchHandle.isActive` (cờ `WatchFlag` dùng chung hub); `ChangesModel.watching` / `GitLogModel.watching` = `isActive`; `startWatch` huỷ handle inactive rồi watch lại ở lần hiện kế tiếp.
- `RepoStream.deinit` gọi `stop()` (idempotent). `gitKeep` thêm `MERGE_HEAD`, `CHERRY_PICK_HEAD`, `REBASE_HEAD`, `rebase-merge`, `rebase-apply`.
- `OrreryBridge/AsyncTimeout.swift::raceTimeout(limit, fallback, op)`: op chạy `Task.detached`, quá hạn trả fallback (op không nhận cancel vẫn bị bỏ rơi, không treo caller).
- `LocaleSync`: `callTimeout` 5s (timeout tính failure), `generation` chống kết quả của push cũ (A, B, A), `retries` reset khi call thành công và khi push mới không phải retry.
