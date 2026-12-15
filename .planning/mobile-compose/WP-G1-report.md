# WP MC-G1 report (xong 2026-12-16)

Làm tuần tự trong main tree, chưa commit. Đường dẫn dưới `apps/android/app/src/main/kotlin/dev/ccm/orrery/remote/`.

Trạng thái: `:app:testDebugUnitTest :app:verifyRoborazziDebug` xanh, 1516 test, 0 fail. Chưa thử emulator / máy bay thật (test mô phỏng 10 phút offline bằng fake link).

## Hành vi

- Gửi chat khi link chưa Ready (hoặc `ws.send` trả `offline`) và text không dính danger rule: lưu vào Room `outbox`, composer được xoá, toast "Đã xếp hàng". Text dính danger rule không bao giờ vào hàng (giữ đường cũ "Chưa gửi" + Gửi lại). Chỉ text (D13), không queue menu / phím / quyền.
- `OutboxFlusher` chạy ở app (`AppGraph.outbox.start()` trong `startHost`), không cần mở màn chat. Với mỗi máy có hàng: khi link Ready, theo thứ tự `created_at`, mỗi pane:
  - quá 30 phút: không gửi, giữ lại để chủ nhân sửa / huỷ;
  - kiểm lại role (`canChat`, text bắt đầu `!` cần `canFull`), thiếu thì giữ;
  - turn marker (= `inbox.since`, không có thì `menu.since`, không thì 0) khớp lúc xếp hàng thì gửi `ws.send`, thành công thì xoá;
  - khác marker: đánh `Held`, không gửi, chặn các tin sau trong cùng pane, hỏi chủ nhân ("Vẫn gửi" / Sửa / Huỷ);
  - lỗi `offline`: dừng, giữ nguyên; lỗi khác: `Failed` (nút "Gửi lại");
  - gửi + xoá nằm trong `NonCancellable` để không gửi trùng khi dữ liệu đổi giữa chừng.
- Dọn hàng cũ hơn 24 giờ lúc start. Max 10 tin / pane (`Full` thì toast, rơi về bubble "Chưa gửi").
- UI: `PendingList` trong composer (slot `pending` mới trong `ComposerSlots`): thẻ "Đang chờ gửi" / giữ / lỗi / hết hạn / thiếu quyền, nút Sửa (đưa text về ô soạn, xoá khỏi hàng), Huỷ, Vẫn gửi / Gửi lại.

## DB

- `OrreryDb` v3, bảng `outbox` (`id` autoincrement, `machine_id`, `pane_key`, `marker`, `text`, `created_at`, `state`) + index `(machine_id, pane_key)`, `MIGRATION_2_3` trong `core/db/OutboxDb.kt`, schema export `app/schemas/.../3.json`.
- Test migration: tạo file DB v2 thật (SQLite), mở bằng Room với `MIGRATION_1_2, MIGRATION_2_3`, kiểm cache + draft còn nguyên và outbox dùng được (Room tự validate schema sau migrate); test đối chiếu SQL migration với `3.json`.

## File mới

- `core/db/OutboxDb.kt`.
- `feature/outbox/`: `api/OutboxEntryPoint.kt`, `domain/OutboxModel.kt`, `data/{OutboxStore,OutboxSource}.kt`, `engine/OutboxFlusher.kt`, `ui/{OutboxViewModel,PendingList}.kt`, `di/OutboxModule.kt`.
- `res/values{,-vi}/strings_outbox.xml`.
- Test `feature/outbox/`: `OutboxModelTest` (10), `OutboxFlusherTest` (9), `OutboxChatTest` (6), `OutboxRoomTest` (2), `OutboxMigrationTest` (2), `OutboxUiTest` (3 VM + 2 UI + 3 shot). Ảnh `outbox_{light,dark}_en`, `outbox_light_vi`.

## File sửa

- `core/db/OrreryDb.kt` (v3), `core/di/AppGraph.kt` (`outbox`, start), `feature/chat/ui/ChatViewModel.kt` (tham số `queue`, `queueOffline`, `movedToOutbox`), `ChatComposer.kt` + `ChatSendScreen.kt` (slot `pending`), `feature/chat/di/ChatEntries.kt`.
- `feature/drafts/RoomDraftStoreTest.kt` (version / migrations list 3).

## Còn treo

- Chưa thử máy bay thật / emulator; chỉ mới có test fake link.
- Chỉ máy đang kết nối (launch machine) được flush; máy khác chỉ flush khi chủ nhân mở nó (host chỉ `startAll` 1 máy).
- Hết hạn 30 phút chưa có thông báo đẩy; thẻ chỉ hiện khi mở lại chat.
- Chat home (`ChatHomeSend`) chưa có đường xếp hàng, chỉ composer của màn chat đầy đủ.
