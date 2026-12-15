# WP MC-D5 report (xong 2026-12-16)

Làm thẳng trong main tree (chưa commit). Đường dẫn dưới `apps/android/app/src/main/kotlin/dev/ccm/orrery/remote/` trừ khi ghi khác.

Trạng thái: `:app:testDebugUnitTest :app:verifyRoborazziDebug` xanh, 1319 test, 0 fail (WP này thêm 31). Chưa thử chia sẻ thật từ app khác trên thiết bị.

## File mới

- `feature/share/domain/ShareModel.kt` (phân loại SEND text / url / ảnh png-jpeg / file text, tìm + che secret, cắt 32 KB, ghép fence), `SharePanes.kt` (pane agent của máy có chat, root = project của tab hoặc cwd).
- `feature/share/data/ShareIntentReader.kt` (đọc `ACTION_SEND` ngoài main thread, cap ảnh 8 MB / file 1 MB / text 1M ký tự), `ShareSource.kt` (`RemoteShareSource`: máy chưa revoke + trạng thái link + view; `connect` giữ live set cũ, `restore`, `focus`).
- `feature/share/api/ShareInbox.kt` (`ShareRoute(token)`, giữ nội dung theo token, không đi qua NavKey).
- `feature/share/ui/ShareViewModel.kt`, `ShareScreen.kt` (xem trước, công tắc bỏ secret, chọn máy online, chọn pane, nút Chèn).
- `feature/share/di/ShareModule.kt`, `ShareEntries.kt`.
- `feature/media/api/MediaUpload.kt` (cổng api để share upload ảnh mà không import chéo `media.domain`).
- Test `src/test/.../feature/share/`: `ShareModelTest` (9), `ShareViewModelTest` (14), `ShareScreensTest` (5), `ShareScreenshotTest` (3), `ShareFakes.kt`.
- Ảnh Roborazzi: `share_page_{light,dark}_en`, `share_page_light_vi`.

## File sửa

- `feature/media/di/MediaModule.kt`: implement `MediaUpload` (cap `fsput`, `MediaFlow`).
- `core/di/AppGraph.kt` (`share`), `core/nav/AppNav.kt` (theo dõi `inbox.pending`, `shareEntries`).
- `MainActivity.kt`: `takeShare` ở `onCreate` / `onNewIntent`.
- `AndroidManifest.xml`: intent-filter `SEND` `text/*`, `image/*`.

## Quyết định / khác Flutter

- Chèn = ghi `ChatDrafts` rồi thay route bằng `ChatRoute` (không tự gửi). Toast "đã chèn" hiện ngay trước khi rời màn.
- Kết nối mọi máy khi mở màn (như `openMachines.enter`), rời mà chưa chèn thì trả live set cũ; chọn máy thì `focus` giữ máy đó live.
- Ảnh chỉ jpeg / png (như Flutter). Lỗi đọc / quá lớn / không hỗ trợ hiện ngay trong màn share (Flutter hiện toast).
- Nội dung share mất nếu process bị kill khi đang ở màn share (giống Flutter).

## Còn treo

- Chưa giữ share tới khi mở khoá app: chờ MC-F2 (lock gate), `ShareInbox.pending` đã sẵn để chặn.
- Chưa có nhãn máy trùng tên (`machineLabels`) trong danh sách máy.
- Chưa test ShareIntentReader trên thiết bị (cần `ContentResolver` thật).
