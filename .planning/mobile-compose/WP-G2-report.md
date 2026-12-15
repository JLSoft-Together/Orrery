# WP MC-G2 report (xong 2026-12-16)

Làm thẳng trong main tree (chưa commit). Đường dẫn dưới `apps/android/app/src/main/kotlin/dev/ccm/orrery/remote/`.

Trạng thái: `:app:testDebugUnitTest :app:verifyRoborazziDebug` xanh, 1338 test, 0 fail (WP này thêm 19). Không có màn mới nên không có ảnh Roborazzi mới. Chưa thử kill / restart trên thiết bị; test "restart" dùng keeper mới trên cùng store.

## File mới

- `core/db/DraftDb.kt`: `ChatDraftEntity` (khoá `machine_id` + `pane_key`), `ChatDraftDao`, `MIGRATION_1_2`.
- `feature/drafts/api/DraftsEntry.kt` (cổng cho chat), `domain/DraftKeeper.kt` (debounce 300 ms, flush, hold / delivered / failed, prune 30 ngày), `data/RoomDraftStore.kt`, `di/DraftsModule.kt`.
- Schema Room: `app/schemas/dev.ccm.orrery.remote.core.db.OrreryDb/2.json` (sinh khi build).
- Test: `feature/drafts/DraftKeeperTest` (9), `RoomDraftStoreTest` (3, Room in-memory qua Robolectric), `feature/chat/ui/ChatViewModelDraftTest` (4), `ChatComposerDraftTest` (3).

## File sửa

- `core/db/OrreryDb.kt`: version 2, thêm entity + `chatDrafts()`, `MIGRATIONS = [MIGRATION_1_2]`.
- `feature/chat/ui/ChatViewModel.kt`: tham số `drafts: DraftsEntry?`; `restoredDraft()`, `draftChanged()`, `flushDraft()`; `submit` gọi `hold` trước `accepted()`, `delivered` khi `ws.send` ack, `failed` khi lỗi.
- `feature/chat/ui/ChatComposer.kt`: tham số `restored`, `onDraft`.
- `feature/chat/ui/ChatSendScreen.kt`: nạp draft cũ, báo thay đổi (chỉ sau khi nạp xong), flush ở `ON_STOP`.
- `feature/chat/di/ChatEntries.kt`, `core/di/AppGraph.kt` (`drafts`).

## Quyết định

- Draft lưu theo (machine, pane), debounce 300 ms, flush khi app xuống nền; ô trống thì xoá.
- Gửi: giữ draft trong Room tới khi desktop ack (`ws.send` Ok); lỗi thì giữ lại, mở lại chat sẽ khôi phục.
- Nội dung đưa từ share / review / crash (`ChatDrafts` trong RAM) vẫn thắng draft cũ khi ô còn trống.

## Còn treo

- Chưa có test migration 1 -> 2 bằng `MigrationTestHelper` (cần androidTest / máy thật); chỉ kiểm version và cặp version.
- Tin gửi lỗi nằm trong outbox RAM, draft còn lưu nên có thể thấy cả hai (outbox bền thuộc MC-G1).
- Chưa xoá draft khi quên máy (`forget`); prune 30 ngày sẽ dọn.
