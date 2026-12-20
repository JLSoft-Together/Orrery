# MAC-FIX-B6 report

Gói: sửa review đợt 6 (`MAC-1220-batch6-review.md`). Đã kiểm lại từng mục bằng code trước khi sửa; mọi mục MED đúng.

## MED

1-2, 5. Root watcher (đúng: root cũ là `tab.cwd`, worktree `.git` là file nên `index` / `HEAD` nằm ngoài root).
- Mới `OrreryBridge/Git/RepoLocation.swift`: `RepoLocation.resolve(root)` chạy 1 lệnh `git rev-parse --show-toplevel --absolute-git-dir --git-common-dir`, realpath cả 3. Trả nil khi rev-parse fail (không phải repo), top-level là `/` hoặc `$HOME`.
- `watchPaths`: top-level + git-dir / common-dir khi nằm ngoài top (worktree: `<main>/.git` chứa cả `worktrees/<name>/index|HEAD` và `refs`).
- `RepoWatchFilter.relevant(_:in:)`: git-dir nhận `index`, `HEAD`, `refs`, `packed-refs`; common-dir (khác git-dir) chỉ `refs`, `packed-refs` (không nhận index của worktree khác); trong top bỏ `.git` và `skipDirs`.
- Resolve chạy trên `DispatchQueue.global(.utility)`, không chặn main. Không phải repo thì không mở stream nào.

3. Use-after-free (đúng). Mới `OrreryBridge/Git/FSEventsRepoWatcher.swift`: `RepoWatchHub` có 1 serial queue cho attach, callback FSEvents, debounce, stop. `RepoStream.stop()` (Stop + Invalidate + Release) chạy trên đúng queue callback, object được giữ sống thêm 1 block `queue.async` sau khi xả, callback kiểm `alive`. Cancel trước khi resolve xong thì không mở stream (`pending`).

4. `skipDirs` thêm `.build`, `Pods`, `.venv`, `venv`, `__pycache__`, `.dart_tool`, `.swiftpm`, `.cache`, `.turbo`, `coverage`, `out`. Không làm `git check-ignore`: phải chạy process theo lô trên queue event, thêm trễ và độ phức tạp; `skipDirs` đã phủ thư mục sinh file nhiều.

6-7. Locale (đúng). `Router/AppModel+Locale.swift`: `LocaleSync` (giữ ở `AppModel.localeSync`, AppModel.swift 291 dòng)
- nhớ `sent`, bỏ gửi trùng;
- Task mới huỷ + chờ Task cũ, core nhận đúng thứ tự, giá trị cuối thắng;
- lỗi `call` ghi `Logger` category `locale`, xoá `sent`, đặt `failed`;
- gửi lại khi core sẵn sàng: mỗi frame core gọi `retryLocaleIfFailed()` (max 3 lần). Mac chưa có hook reconnect riêng;
- `startLocaleSync()` (gọi trong `startCore`) nghe `NSLocale.currentLocaleDidChangeNotification`, chỉ đẩy khi ngôn ngữ là `.system`.

## LOW

- 9-10. Load đôi: `ChangesView` bỏ `.task { load }`; `setVisible(true)` luôn tạo `loadTask` (huỷ cái cũ), `stopWatch` + `deinit` huỷ `loadTask`. Mỗi lần hiện load đúng 1 lần.
- 12. Thêm `kFSEventStreamCreateFlagWatchRoot`: `RootChanged` thì đóng stream, gọi `onChange` mỗi subscriber 1 lần (load báo lỗi), không crash. `MustScanSubDirs` tính là có thay đổi.
- 13. Dùng chung 1 stream cho mọi model cùng top-level (hub đếm subscriber, mỗi subscriber 1 debouncer). `ToolModelCache` giữ 1 `FSEventsRepoWatcher` nên Changes + Log cùng repo còn 1 stream.
- 14. `ManualRepoWatcher` chuyển sang `Tests/FeatureGitTests/ManualRepoWatcher.swift` (chỉ test FeatureGit dùng).
- 15. Popover: đóng rồi mới chạy entry qua `KitMenuDeferred.run` (`DispatchQueue.main.async`).
- 16. `KitMenuCard` focusable: mũi tên lên / xuống (`MenuCursor.step`, bỏ hàng disabled, vòng), Return chạy hàng đang chọn, Esc gọi `dismiss`. Hover và phím dùng chung 1 `cursor`.
- 18. `Tabs.swift:61-62`: không sửa. `onTap` = `activate(tab.id)` (idempotent), `onDoubleTap` = `activate` + `renamingTabId`; thứ tự 2 callback không đổi kết quả. Đổi sang `ExclusiveGesture` sẽ làm tap đơn trễ chờ double click.
- 19. `resetTabName` khi `autoTitle == nil`: lấy `TabName.automatic(tab)` (shell không lệnh: `ws.shellTitle`; Changes / Files / Log: `<tool>.tab` theo tên thư mục; session: giữ, `retitle` lần refresh sau đặt lại vì `renamed` đã bỏ).
- 20. `presentConfirm` bị bỏ qua thì hiện toast `confirm.busy` 3s (en "Finish the open dialog first", vi "Hãy xử lý hộp thoại đang mở trước").
- Không làm (ngoài phạm vi gói): 8 (scope gitOnly), 11, 17, 21, 22.

## Test mới / sửa

- `OrreryBridgeTests/RepoLocationTests.swift`: resolve thư mục con ra top-level, worktree thật (`git worktree add`) ra git-dir `worktrees/<name>` + common-dir, thư mục không phải git / `/` / `$HOME` ra nil; hub: watch thư mục con vẫn tick khi sửa file ngoài thư mục con và khi `git add`; worktree `git add` tick; non-git không mở stream; 2 subscriber cùng repo dùng 1 stream; cancel trước resolve không để lại gì; xoá root thì đóng stream + gọi onChange.
- `RepoWatcherTests.swift`: thêm `skipDirs` mới, filter worktree, `watchPaths`; test FSEvents cũ dùng repo git thật.
- `FeatureGitTests/RepoWatchTests.swift`: mỗi lần hiện load đúng 1 lần, ẩn huỷ `loadTask`.
- `AppShellTests/LocalePushTests.swift`: không gửi trùng, đổi nhanh vi / en / vi giá trị cuối thắng, lỗi xoá `sent` + retry 1 lần, retry có max, đổi locale hệ thống chỉ đẩy khi `.system`.
- `OrreryUITests/MenuCursorTests.swift`, `FeatureWorkspaceTests/P513TabFlowTests.swift` (reset khi thiếu `autoTitle`), `AppShellTests/FixB4Tests.swift` (toast `confirm.busy`).

## Kiểm

- `swift build --build-tests` xanh trên scratch riêng `build-fixb6`, không warning mới ở file đã sửa.
- `swift test --skip-build --no-parallel` toàn bộ: 1358 test case pass, 0 fail. Không snapshot nào đỏ, không ghi baseline.
- `node scripts/mac-arch-check.mjs`: 25 vi phạm (giới hạn 25, không tăng).
- `node scripts/index-check.mjs`: ok (chuyển 4 dòng cũ `_meta.md` sang `archive/_meta-2026-12.md` để dưới 8 KB).
- `npm run qa -- --no-native`: 4/6 pass (không có typecheck / vitest / cargo nào liên quan); 2 fail là `lint-ui-strings` (5) và `lint-feedback` (11 own-timer) fail ở file có sẵn, không có file nào của gói này. Không chạy bước native của qa vì nó dùng `.build` mặc định (gate khác đang dùng); swift test đã chạy trên scratch riêng.
- Đã xoá scratch `build-fixb6`. Không chụp ảnh, không chạy app thật, không commit.
