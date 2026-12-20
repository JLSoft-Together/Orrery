# MAC-B6 report

Gói: watcher git, dọn `Size`, `KitMenu.pop` sang popover, `KitSwitch` trong Settings, `ccm:locale` từ mac.

## 1. Watcher git cho Changes + Git Log

- Core Rust không có watcher git qua FFI. Win có `apps/win/src/vm/watch.rs` nhưng là code riêng của app win (crate `notify`), không dùng chung được. Log engine của core (`core-vm/src/git_refs/log_state.rs`) chỉ phát lệnh `Watch` / `Unwatch`, host tự thực thi. Mac trước đó bỏ qua 2 lệnh này.
- Mới `OrreryBridge/Git/RepoWatcher.swift`:
  - `RepoWatchFilter.relevant`: cùng luật win. `.git` chỉ nhận `index`, `HEAD`, `refs`; bỏ `.git/objects`, `index.lock`, `.git/logs`, và thư mục nhiễu (`target`, `node_modules`, `build`, `dist`, `.gradle`, `.next`, `.idea`, `DerivedData`).
  - `TickDebouncer`: 400 ms, max 2 s khi sự kiện liên tục.
  - `FSEventsRepoWatcher`: 1 stream FSEvents file-level trên thư mục repo, không polling. Root không tồn tại trả nil.
  - `ManualRepoWatcher`, `NoRepoWatcher` (test, mặc định của model); `RepoWatchHandle` tự hủy khi deinit.
- `ChangesModel(watcher:)` + `ChangesModel+Watch.swift`: `setVisible(true)` bật watch, reload nếu đã load 1 lần; `setVisible(false)` tắt watch và hủy `numstatTask`; `deinit` hủy `numstatTask` + `watchTask` (mục LOW review đợt 5). View gọi qua `onAppear` / `onDisappear`; `ToolModelCache.drop` gọi `setVisible(false)`.
- `GitLogModel(watcher:)` + `GitLogModel+Watch.swift`: thực thi `.watch` / `.unwatch` của engine (thêm `GitLogCmd.root`), tick gọi `refreshIfMoved()`, ẩn view tắt watch, `stop()` tắt hẳn.
- Router: `ToolModelCache.watcher` (mặc định `FSEventsRepoWatcher`) truyền vào 2 model qua `AppModel+Tools` / `AppModel+GitLog`.
- Không vòng lặp: git đọc của mac chạy `GIT_OPTIONAL_LOCKS=0` nên `status` không tự ghi `.git/index`.

## 2. Dọn `Size`

Xoá 19 hằng không còn caller (rg kiểm `Size.<tên>` toàn `Sources` + `Tests`): `rail`, `tabMax`, `palette`, `readable`, `promptMin`, `dialog`, `changesList`, `codeRow`, `settings`, `settingsNav`, `textArea`, `timelineLabel`, `toast`, `pageNav`, `settingsSearch`, `settingsLarge`, `treeRow`, `settingsNavWide`, `settingsContentMax`.
Giữ `paletteList` (360): 2 caller (`Select`, `LayoutsDialog`), `Dim` không có giá trị tương ứng. `Radius.dialog` giữ nguyên (khác `Size.dialog`).

## 3. `KitMenu.pop` sang popover

Mới `OrreryUI/Kit/MenuPopover.swift`: `.kitMenuPopover(isPresented:entries:)` mở `KitMenuCard` trong `.popover`.

Chuyển sang popover:
- `KitMenuButton`, `MenuButton` (`Popover.swift`), `MenuField` (`Dialog.swift`)
- `CardMoreButton` (`BoardCardParts.swift`)
- nút `...` và chip clash trong `PaneHead.swift`
- nút `...` của tab trong `WorkspaceView.swift` (`GroupView.moreTabId`)

Giữ NSMenu:
- `KitMenu.pop` chỉ còn ở `PaneHead.hiddenAction` `.menu` (nằm trong `accessibilityActions`, không có view để neo popover).
- Chuột phải: `.kitContextMenu` (menu ngữ cảnh hệ thống của SwiftUI) giữ nguyên.

## 4. `KitSwitch` trong Settings

Settings đã dùng `KitSwitch` ở mọi trang. Chỗ cuối còn `KitToggle` (switch hệ thống) là `ShortcutsDialog` (key hints), đã đổi sang `KitSwitch`. `KitSwitch` giữ accessibility label + value + trait toggle.

## 5. `ccm:locale`

Win gửi `ccm:locale` với `"en"` / `"vi"` lúc boot core (`core_source.rs`) và khi pref đổi (`notify_sync.rs::push_locale`). Mac: `Router/AppModel+Locale.swift::pushLocale()` gửi `HostL10n.localeCode` (system thì theo ngôn ngữ máy), gọi trong `startCore()` và trong `settings.onLanguage`. `AppModel.swift` vẫn 300 dòng.

## Test mới

- `OrreryBridgeTests/RepoWatcherTests.swift`: filter (bỏ `.git/objects`, lock, noise), debounce (burst 1 lần, max delay, cancel), FSEvents thật trên thư mục tạm (file work tick, `.git/objects` không tick, `.git/index` tick, hủy handle dừng tick).
- `FeatureGitTests/RepoWatchTests.swift`: Changes chỉ watch khi hiện, tick reload chỉ khi hiện, lần hiện đầu không load đôi, model bị bỏ thì watcher nhả, ẩn hủy numstat; Git Log bật watch theo lệnh engine (repo git thật), ẩn / hiện / `stop` điều khiển watcher, `GitLogCmd.parse` giữ `root`.
- `AppShellTests/LocalePushTests.swift`: gửi `vi` / `en`, đổi ngôn ngữ trong Settings gửi lại, `system` ra `en` hoặc `vi`.

## Kiểm

- `node scripts/mac-arch-check.mjs`: 25 vi phạm (giới hạn 25, không có vi phạm mới từ gói này).
- `node scripts/index-check.mjs`: ok.
- `swift build --build-tests` xanh, `swift test --no-parallel` toàn bộ xanh (khoảng 1338 test, 0 lỗi) trên scratch `build-b6`.
- Không đổi Rust, không build lại core.
- Snapshot: không test snapshot nào đỏ, không ghi baseline, không có mục "chờ chủ nhân duyệt".
- Lưu ý khi viết watcher: `URL.resolvingSymlinksInPath` đổi `/private/var` thành `/var` làm FSEvents không khớp path; đã dùng `realpath`.
- Không chụp ảnh nào khi test, không có ảnh tạm cần xoá.

## Ghi chú

- `.popover` trên macOS có viền + mũi tên hệ thống quanh `KitMenuCard` (cùng kiểu các popover Orca khác); nếu chủ nhân muốn menu không mũi tên thì cần NSPopover/panel riêng.
- Không đụng các file bị cấm (FIX-B5). `Tabs.swift` có sửa từ gói khác, không phải của gói này.
