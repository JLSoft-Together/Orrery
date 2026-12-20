# Review commit 526005be (MAC-FIX-B6)

Chỉ đọc, không build. Phạm vi: watcher (RepoLocation, FSEventsRepoWatcher, RepoWatcher, 2 model Watch), LocaleSync, KitMenuCard, ChangesView.

Kết luận: không có HIGH. 3 MED, 5 LOW. Thứ tự Stop/Invalidate/Release và refcount hub đúng.

## Đã kiểm, ổn

- Stop, Invalidate, Release chạy trên đúng `queue` của hub (`close` chỉ gọi từ `attach`/`detach`/`rootChanged`, đều trên queue). Release đúng 1 lần (`ref = nil` trước Stop). Nhánh Start thất bại: Invalidate + Release, không Stop, đúng.
- Context: `retain`/`release` đều nil, `info = passUnretained`. Không có cặp retain/release để lệch. Vòng đời `RepoStream` giữ bởi `hub.streams` + `withExtendedLifetime` enqueue sau Stop, nên callback đã xếp hàng trước Stop vẫn thấy object sống; guard `alive` chặn xử lý.
- Callback sau stop: không thể chạy sau block `withExtendedLifetime` (serial queue, Invalidate chặn callback mới).
- `RepoWatchHub` state (`pending`, `owners`, `streams`, `stream.subs`) chỉ chạm trong queue, trừ `nextId` có `idLock`. `counts()` dùng `queue.sync`. Không race dữ liệu.
- Đua subscribe/unsubscribe: `pending.insert` enqueue trước khi handle trả về, `detach` enqueue sau, nên thứ tự đúng. Huỷ trước khi resolve xong: `attach` thấy `pending.remove` nil thì bỏ. 2 model cùng repo: chung 1 stream theo `loc.top`, `subs` theo id, stream đóng khi `subs` rỗng. Đúng.
- `git rev-parse`: chạy trên `DispatchQueue.global`, không trên main. Có timeout 5s (`terminate` qua SIGTERM, ném `timedOut`), cap output 16 KB, stdin null, `GIT_TERMINAL_PROMPT=0`.
- `watchPaths` đúng với repo thường, worktree (gitDir trong commonDir ngoài top), submodule.
- Không có comment mới trong code; không có `·` hay em dash trong dòng thêm; `confirm.busy` có đủ en + vi; mọi file trong commit ≤ 400 dòng (lớn nhất `ChangesModel.swift` 256).
- `ChangesView` bỏ `.task`: lần mở đầu vẫn load, vì `onAppear` gọi `setVisible(true)` (visible mặc định false) rồi tạo `loadTask` gọi `load()`. Ổn. `stopWatch` huỷ `loadTask` đúng.

## MED

1. `apps/mac/Sources/OrreryBridge/Git/FSEventsRepoWatcher.swift:74` (`rootChanged`): sau `WatchRoot` hub đóng stream, xoá `owners`, gọi `fire` 1 lần, nhưng `ChangesModel+Watch.swift:20` và `GitLogModel+Watch.swift:19` giữ `watchHandle != nil` nên không bao giờ subscribe lại. Watcher chết im lặng cho tới khi tab ẩn rồi hiện lại. Sửa: sau `close(top)` hub tự `resolve` + `attach` lại các sub (giữ `onChange`), hoặc `RepoWatchHandle` có cờ `invalidated` để model gọi `stopWatch` + `startWatch` khi nhận fire.
2. `apps/mac/Sources/OrreryBridge/Git/FSEventsRepoWatcher.swift:46` / `:60` (`subscribe` / `attach`): stream mở bằng `SinceNow` sau khi `resolve` xong (tối đa 5s), model đã `load()` ngay lúc `setVisible`. Thay đổi trong khoảng này bị mất, UI cũ tới event kế tiếp. Sửa: gọi `onChange` 1 lần ngay sau `attach` thành công (debounce), hoặc model reload khi watcher báo attached.
3. `apps/mac/Sources/Router/AppModel+Locale.swift:39` (`takeRetry`): `retries` không bao giờ reset. Sau 3 lần fail cộng dồn cả phiên (kể cả cách nhau hàng giờ) thì không retry nữa, locale lệch core. Sửa: reset `retries = 0` khi call thành công (nhánh `guard case .failure` tại dòng 31) và khi `push` với code mới.

## LOW

4. `apps/mac/Sources/OrreryBridge/Git/FSEventsRepoWatcher.swift:46` (`subscribe` khi `resolve` trả nil, hoặc timeout 5s): handle vẫn trả về non-nil, `watching == true` nhưng không bao giờ có event (repo `git init` sau, safe.directory lỗi, git tạm lỗi). Sửa: hub báo thất bại qua handle (hoặc `onChange` + cờ) để model retry có giới hạn; tối thiểu ghi log.
5. `apps/mac/Sources/OrreryBridge/Git/FSEventsRepoWatcher.swift:96` (`RepoStream`) / `:25` (`RepoWatchHub`): không có `deinit` gọi `stop()`. Hiện an toàn vì handle giữ hub, nhưng nếu sau này `RepoStream` bị thả mà chưa `stop()` thì FSEvents giữ `info` unretained trỏ vào object đã free (use-after-free). Sửa: `deinit { stop() }` cho `RepoStream` (hoặc hub `deinit` đóng mọi stream).
6. `apps/mac/Sources/Router/AppModel+Locale.swift:27` (`push`, task): chuỗi A, B, A. Task A cũ (đã cancel) báo failure, `sent == "A"` khớp với lần push thứ 3 nên đặt `sent = nil, failed = true` dù task 3 là hiện hành. Hệ quả: 1 retry thừa. Sửa: tăng `generation` mỗi `push`, task chỉ ghi `sent`/`failed` khi `generation` còn khớp.
7. `apps/mac/Sources/Router/AppModel+Locale.swift:30` (`hub.call`): `slot.wait()` trong `FfiChannels.call` không có timeout và `Task.detached` không nhận cancel, nên `await prev?.value` ở dòng 28 có thể treo cả chuỗi push nếu core không bao giờ ready. Sửa: bọc `call` bằng timeout max 10s (`withTaskGroup` race) rồi tính là failure.
8. `apps/mac/Sources/OrreryUI/Kit/MenuCard.swift:52` (`.onAppear { focused = true }`): card giành focus vô điều kiện. Hiện chỉ dùng trong popover (`MenuPopover.swift:9`) nên ổn; nếu nhúng inline cạnh ô nhập sẽ cướp focus. Esc (dòng 56) trả `.ignored` khi `dismiss == nil`, đúng. Sửa: thêm tham số `autofocus` (mặc định true cho popover) hoặc ghi chú trong `.code_index/`.

## Ghi chú nhỏ (không tính vào 20)

- `FSEventsRepoWatcher.swift:48` `counts()` dùng `queue.sync`: gọi từ trong callback `onChange` (chạy trên queue của hub) sẽ deadlock. Hiện chỉ test dùng.
- `RepoWatchFilter.gitKeep` không có `MERGE_HEAD`, `rebase-merge`, `CHERRY_PICK_HEAD`: trạng thái merge/rebase chỉ cập nhật khi `index`/`HEAD` đổi. Không phải hồi quy của commit này.
- `watch(root:)` gọi `FileManager.fileExists` trên caller (main); chậm nếu root ở volume mạng.
