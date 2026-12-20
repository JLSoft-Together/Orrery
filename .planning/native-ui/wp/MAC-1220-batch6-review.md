# MAC 1220 batch 6 review (commit 97989b3a)

Phạm vi: watcher FSEvents, popover menu, `ccm:locale`, FIX-B5. Chỉ đọc, không build.

Kết quả kiểm sạch: không có comment mới trong code, không có "·" hoặc em dash trong chuỗi i18n, key i18n bị xoá (`launch.template.prompt*`, `ws.agentChoice.*`) không còn tham chiếu, 3 key mới đủ en + vi và đều được dùng, không còn tham chiếu `AgentChoice` trong Sources (chỉ tên test `testAgentChoicePersists`), file Swift lớn nhất trong commit 290 dòng, `AppModel.swift` 290 dòng (dưới 300), `GIT_OPTIONAL_LOCKS=0` nên `git status` không ghi `.git/index` và không tự kích vòng lặp.

## HIGH

Không có.

## MED

1. `OrreryBridge/Git/RepoWatcher.swift:127-169` (watch): root lấy từ `tab.cwd`, không phải top-level repo. Cwd là thư mục con của repo thì event `.git/index`, `.git/HEAD` nằm ngoài root, `RepoWatchFilter.relevant` bỏ hết, commit / stage từ CLI không refresh. Sửa: model resolve `git rev-parse --show-toplevel` (ProcessGitSource.topLevel đã có) rồi mới `watcher.watch`.
2. `RepoWatcher.swift:13`: worktree có `.git` là file, `index` / `HEAD` thật nằm ở `<main>/.git/worktrees/<name>/`, ngoài root nên không bắt được. Orrery dùng worktree nhiều. Sửa: đọc `git rev-parse --git-dir`, watch thêm đường dẫn đó (stream thứ 2 hoặc mảng path trong cùng stream).
3. `RepoWatcher.swift:162-168`: cancel chạy trên thread bất kỳ, `retained.release()` có thể giải phóng `Box` khi callback FSEvents đang chạy dở trên `queue` (use-after-free). Sửa: sau `FSEventStreamInvalidate` + `Release`, gọi `queue.async { retained.release() }` để release sau khi mọi block đã xả.
4. `RepoWatcher.swift:5`: `skipDirs` thiếu nhiều thư mục sinh file liên tục (`.build`, `Pods`, `.venv`, `venv`, `__pycache__`, `.dart_tool`, `.cache`, `.swiftpm`, `coverage`, `out`). Build chạy là `load()` (git status + numstat) mỗi 2s (maxDelay). Sửa: thêm vào set, hoặc lọc bằng `git check-ignore` cache theo thư mục cấp 1.
5. `ChangesModel+Watch.swift:202` và `GitLogModel+Watch.swift:241`: không kiểm repo có phải git. `tab.cwd` = `~` hoặc thư mục lớn không phải repo thì mở 1 stream FileEvents cả cây, đốt CPU. Sửa: chỉ `watch` khi `rev-parse` thành công (liên quan mục 1).
6. `Router/AppModel+Locale.swift:9-12`: `Task` không lưu, không thứ tự. Đổi ngôn ngữ nhanh vi -> en -> vi có thể về core ngược thứ tự. Lỗi `call` bị nuốt (`_ =`), core chưa sẵn lúc `startCore` thì mất locale tới lần đổi tiếp theo. Sửa: giữ `localeTask`, cancel cái cũ trước khi tạo; nếu `.failure` thì retry 1 lần sau khi core ready; nhớ `lastPushed` để bỏ gọi trùng.
7. `Router/AppModel+Locale.swift:10`: ngôn ngữ `.system` mà user đổi ngôn ngữ OS lúc app chạy thì core không biết (`HostL10n.localeCode` đọc một lần). Sửa: observe `NSLocale.currentLocaleDidChangeNotification` rồi `pushLocale()` (dedupe bằng `lastPushed`).

## LOW

8. `FeatureGit/Log/GitLogModel+Watch.swift:244`: log chỉ cần `.git/HEAD` + `refs`, nhưng dùng cùng filter nên sửa file làm việc nào cũng gọi `refreshIfMoved`. Sửa: thêm tham số `scope: .gitOnly` cho `RepoWatchFilter`.
9. `ChangesModel+Watch.swift:196` + `Views/ChangesView.swift:44-46`: mỗi lần quay lại tab `setVisible(true)` chạy `load()` rồi `.task { await model.load() }` chạy thêm lần nữa, 2 load liền, Task đầu không lưu. Sửa: bỏ `.task` khi `loadedOnce`, hoặc để `setVisible` chỉ khởi động watch và để `.task` tự load.
10. `ChangesModel+Watch.swift:196`: `Task { await load() }` không giữ handle, đóng model vẫn chạy tiếp tới khi xong. Sửa: lưu vào `watchTask` hoặc `loadTask` rồi cancel trong `stopWatch`.
11. `GitLogView.swift:22-23` và `ChangesView.swift:45-46`: pane ẩn trong group (opacity 0 / tab nền) có thể không gọi `onDisappear`, vẫn giữ watcher. Sửa: để workspace báo `setVisible` theo tab active thay vì tin `onAppear`.
12. `RepoWatcher.swift:149`: thiếu `kFSEventStreamCreateFlagWatchRoot`. Repo bị đổi tên / xoá / unmount thì stream chết im lặng, model vẫn `watching == true`. Sửa: thêm cờ WatchRoot, thấy `RootChanged` thì cancel và `onChange` 1 lần để `load` báo lỗi.
13. `Router/ToolModelCache.swift:11` + `AppModel+Tools.swift:50`, `AppModel+GitLog.swift:9`: N model cùng repo = N stream + N debouncer (ChangesModel + GitLogModel cho 1 repo = 2 stream). Sửa: watcher dùng chung theo root có đếm tham chiếu.
14. `RepoWatcher.swift:46-74`: `ManualRepoWatcher` (hàng test) nằm trong target production `OrreryBridge`. Sửa: chuyển sang test support target.
15. `OrreryUI/Kit/MenuPopover.swift:10-12`: `open = false; entry.run()` chạy ngay khi popover đang đóng. Entry mở overlay / panel (NSOpenPanel, rename) có thể bị popover animation chen. Sửa: `DispatchQueue.main.async { entry.run() }` hoặc `Task { @MainActor in }` sau khi đóng.
16. `OrreryUI/Kit/MenuCard.swift:21-26`: menu popover không có điều hướng phím mũi tên / Enter (Esc đóng popover mặc định thì có), từng hàng chỉ có hover. Sửa: `@FocusState` + `.onKeyPress(.upArrow/.downArrow/.return)` hoặc `focusable` cho `KitMenuRow`.
17. `FeatureWorkspace/Views/PaneHead.swift:51`: `hiddenAction .menu` vẫn gọi `KitMenu.pop` (NSMenu) trong khi chỗ khác đã chuyển popover. Sửa: bỏ nhánh này hoặc đồng nhất qua `menuOpen`.
18. `OrreryUI/Kit/Tabs.swift:61-62`: `onTapGesture` + `simultaneousGesture(count: 2)` kích cả hai khi double click, `onTap` (activate) chạy 2 lần rồi `onDoubleTap` (activate + `renamingTabId`). Hiện vô hại vì activate idempotent, nhưng thứ tự hai callback không đảm bảo. Sửa: bỏ `onTapGesture`, dùng `ExclusiveGesture(TapGesture(count: 2), TapGesture())`, hoặc giữ nguyên và ghi test hai callback không phụ thuộc thứ tự.
19. `FeatureWorkspace/Model/TabName.swift:28-39`: `resetTabName` khi `autoTitle == nil` (layout cũ có `renamed` nhưng chưa có `autoTitle`, hoặc tab shell không có title tự động) chỉ bỏ cờ `renamed`, title tuỳ chỉnh vẫn ở lại, menu "Đặt lại tên" như không làm gì. Sửa: không hiện `.resetName` khi `autoTitle == nil` (`renamed` trong `TabMenuContext` = `renamed && autoTitle != nil`).
20. `Router/AppModel+CloseFlow.swift:15-18`: `presentConfirm` im lặng bỏ qua khi đã có overlay khác, user bấm đóng nhiều tab mà không có phản hồi. Sửa: trả `Bool`, hoặc xếp hàng 1 request chờ.
21. `FeatureLaunch/Model/LaunchTemplate.swift:64`: migrate `"manual"` -> `"default"` chỉ trong `clean`; chỉ có hiệu lực nếu mọi đường đọc UserDefaults đi qua `clean`. Sửa: xác nhận `LaunchTemplateStore.load` gọi `clean(list)` rồi ghi lại (bump key `.v2` nếu muốn dọn dữ liệu cũ), thêm test load bản `"manual"` cũ.
22. `Router/AppModel+Launch.swift:23-26`: `LaunchRecent.record` ghi UserDefaults nhưng `NewSessionModel.recentPaths` (nếu còn bản đã mở) không cập nhật, 2 nguồn. Sửa: để `recent` đọc lại từ `defaults` mỗi lần mở sheet (đang tạo model mới mỗi lần `showNewSession` nên chỉ cần test khẳng định).

## Ghi chú không phải lỗi

- Callback FSEvents chạy trên queue `utility`, chỉ `yield` vào `AsyncStream` (thread-safe), phần còn lại về main actor qua `Task`: đúng thread.
- Debounce 0.4s, maxDelay 2s, `cancel()` dọn work item đúng; không retain cycle (`RepoWatchHandle` chỉ giữ closure, model giữ handle, closure không giữ model).
- `TermFit.computed` đã đóng gói bằng lock: ổn.
