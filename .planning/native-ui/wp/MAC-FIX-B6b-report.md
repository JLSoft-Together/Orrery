# MAC-FIX-B6b report

Gói: sửa review `MAC-1220-fixb6-review.md` (3 MED + LOW).

## MED

1. Watcher chết im sau `RootChanged`: `RepoWatchHub.rootChanged` đóng stream rồi tự resolve + attach lại mọi sub (giữ `onChange`, hub lưu `roots[id]`). Attach lại fail (root mất): handle `isActive == false` và `onChange` 1 lần để model load báo lỗi. `FSEventsRepoWatcher.swift` (`rootChanged`, `resolveAndAttach`, `attach`).
2. Mất thay đổi trong lúc resolve (stream `SinceNow`): sau mỗi attach thành công debouncer `poke()` 1 lần, model reload 1 lần.
3. `LocaleSync.retries` reset khi call thành công, và khi push mới không phải retry (`retryPush`). `AppModel+Locale.swift`.

## LOW

- Resolve fail lần đầu: `RepoWatchHandle.isActive == false` (cờ `WatchFlag` dùng chung hub). `ChangesModel.watching` / `GitLogModel.watching` = `isActive`; `startWatch` huỷ handle inactive rồi watch lại ở lần hiện kế tiếp (chỉ sửa `GitLogModel+Watch.swift`, không đụng `GitLogModel.swift` / `+Detail`).
- `RepoStream.deinit { stop() }` (stop idempotent, `ref = nil` trước release nên không double release).
- Generation counter trong `LocaleSync.push`: kết quả push cũ (A, B, A) bị bỏ.
- Timeout: mới `OrreryBridge/AsyncTimeout.swift::raceTimeout`, `LocaleSync.callTimeout` 5s, quá hạn tính failure; chuỗi push không treo.
- `gitKeep` thêm `MERGE_HEAD`, `CHERRY_PICK_HEAD`, `REBASE_HEAD`, `rebase-merge`, `rebase-apply`.
- Không làm: mục 8 MenuCard autofocus (ngoài phạm vi gói).

## Test mới

- `RepoWatcherTests`: attach tự fire 1 lần, resolve fail thì inactive, `rootChanged` re-attach vẫn watch (stream 1, sub 1, thay đổi file vẫn tick), root mất thì inactive + signal, `RepoStream` deinit không stop an toàn, `raceTimeout` (nhanh / treo), `gitKeep` merge / rebase.
- `LocalePushTests`: reset retry budget, push A, B, A, call treo timeout rồi push sau không bị chặn.

## Kết quả

Build + full suite (scratch riêng): 1642 test pass, 0 fail, không ghi baseline snapshot. `mac-arch-check`: 25 violations (max 25). `index-check`: ok. Scratch đã xoá. `AppModel.swift` 291 dòng. Không commit.
