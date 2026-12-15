# WP MC-A5 report: remote/store, cache, caps, role

Trạng thái: xong, `:app:testDebugUnitTest` xanh (95 test, 0 fail; 39 test mới của WP này). Build `-Porrery.skipRust=true`, debug.

## File

Tạo mới (main, package `dev.ccm.orrery.remote.remote.*`):

- `store/JsonValues.kt`: helper đọc `JsonElement` (`asObject`, `asArray`, `asString`, `asNumber`, `asLong`, `asWholeLong`, `isTrue`, `orNull`, `orJsonNull`).
- `store/JsonPatch.kt`: RFC 6902 (`add`, `remove`, `replace`, `move`, `copy`, `test`, `-`, `~0` `~1`), trả `PatchResult.Ok` / `PatchResult.Failed`, không throw.
- `store/MonitorReducer.kt`: port `monitor_reducer.dart`, `ACTIVITY_CAP = 500`.
- `store/SizeNotes.kt`: `SnapshotTrim`, `SizeLimit`.
- `store/ChatLast.kt`: `ChatLast`, `ChatLastEvent`, `nextChatLast`, `chatEnabledOf`, `CHAT_PROTO`.
- `store/LiveSet.kt`: `liveMachineIds`, `LiveDiff`, `diffLive`.
- `store/MachineView.kt`: `MachineView`, `ConfirmAsk`, `StoreState`, `StoreEffect`, `Step`.
- `store/MachineReducer.kt`: reducer thuần (event -> state mới + effect).
- `store/MachineStore.kt`: shell coroutine (StateFlow, timer confirm, debounce save, `resync`, `ws.get`).
- `cache/CacheEntry.kt`, `cache/MachineCache.kt`.
- `caps/DesktopCaps.kt`: `MAX_DESKTOP_CAPS`, `desktopCaps`, `hasDesktopCap`, `QUEUE_CAP`, `QUEUE_SNOOZE_MINUTES`.
- `role/DeviceRole.kt`.

Test: `store/{StoreHarness,JsonPatchTest,MachineStoreEventsTest,MachineStoreWorkspaceTest,SizeNotesAndChatLastTest}.kt`, `cache/MachineCacheTest.kt`, `role/DeviceRoleTest.kt`.

Không sửa contract chung (`RemoteContracts.kt`, `LinkState.kt`, `CacheBlobStore.kt`, `AppClock.kt`). Không thêm string UI.

## Thiết kế

- Reducer thuần `MachineReducer.reduce(StoreState, event, nowMillis): Step` tách khỏi shell. Effect: `Resync`, `WsGet`, `Save`, `ArmConfirm(cid)`. Cờ `resyncPending` / `wsGetPending` nằm trong `StoreState` để test được.
- `MachineStore.handleEvent` đồng bộ (giống Dart, test đọc `view.value` ngay), khoá `synchronized`, effect chạy ngoài khoá. `resync` / `ws.get` chạy `CoroutineStart.UNDISPATCHED` để commander được gọi ngay như `unawaited(...)` của Dart. `accept(event)` = `handleEvent` trên `workDispatcher` (mặc định `Dispatchers.Default`): RemoteHost nên gọi `accept` hoặc collect event trên background.
- `MachineView` là data class, `revision` đặt đầu tiên để `equals` (StateFlow conflation) dừng sớm, không so sâu cả snapshot.
- Role: `MachineStore.role: StateFlow<DeviceRole>` cập nhật cùng lúc với `view` (thay `machineRoleProvider`).

## Hiệu năng

- Dart deep copy cả workspace mỗi `ws.patch`. Kotlin dùng `JsonElement` bất biến + path copy: chỉ copy các node trên đường đi tới chỗ sửa, nhánh khác dùng chung (test `assertSame`).
- `events`: 1 batch copy map gốc 1 lần + mỗi list bị chạm 1 lần (`SnapshotEditor`), cắt `activity` 1 lần cuối batch, không copy cả snapshot mỗi event.
- `MachineCache` encode / parse JSON trên dispatcher riêng, `Mutex` theo máy (FIFO) để save cùng máy theo thứ tự, lần cuối thắng.

## Khác Dart

- JSON Patch có thêm `move` / `copy` / `test` theo RFC. Case Dart `move /rev from /rev` (Dart fail vì không hỗ trợ `move`) theo RFC là no-op hợp lệ, nên test đổi thành `move /rev/x from /rev` (from là prefix của path) + thêm op lạ `nope`.
- `confirm.ask` có `detail` / `ok` / `cancel` không phải chuỗi: Dart throw `TypeError`, Kotlin bỏ qua field (dùng default).
- `CacheEntry` tails decode bằng `java.util.Base64` (strict); chuỗi sai bị bỏ như Dart.
- Thời gian là `Long` millis (`AppClock`), không có `DateTime`.
- `test` op so sánh `JsonElement` theo nội dung text: `1` khác `1.0`.
- Không port: test widget (banner limit / trimmed, composer lock, run card, `monitor_wp31_test` toàn widget, provider), `integration_test` (cần gateway giả, thuộc MC-A3/A4).

## Việc tiếp

- `.code_index/android.md` chưa cập nhật (WP chỉ sửa trong `apps/android`); lead thêm dòng cho `remote/{store,cache,caps,role}`.
- Room `CacheBlobStore` (MC-A2) cắm vào `MachineCache(blobs)`.
