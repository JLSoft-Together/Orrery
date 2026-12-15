# WP MC-E3 report (xong 2026-12-16)

Làm tuần tự trong main tree, chưa commit. Đường dẫn dưới `apps/android/app/src/main/kotlin/dev/ccm/orrery/remote/`.

Trạng thái: `:app:testDebugUnitTest :app:verifyRoborazziDebug` xanh, 1585 test, 0 fail. Chưa thử máy thật / desktop thật.

## Hành vi (port `install/{apk_offer,apk_flow,apk_io,apk_relay,apk_relay_link,apk_install_host,apk_install_sheet}.dart`, Kotlin `ApkInstaller`)

- `ApkOffer.parse`: `size` 1 B .. 1 GiB, `sha256` 64 hex thường, `exp` > 0; URL chỉ `http://<IP LAN riêng 10/172.16-31/192.168>:<port>`, không userinfo, max 3, bỏ trùng; `ticket` 16-64 ký tự `[A-Za-z0-9_-]`; cần ít nhất 1 URL hoặc ticket; app / variant / version / notes được làm sạch ký tự điều khiển và cắt độ dài như Flutter.
- `ApkInstallFlow` (engine, thuần JDK): hết hạn (grace 2 phút) -> `Expired`; chưa có quyền cài -> `NeedPermission`; dọn thư mục `cache/apk_offer`, kiểm chỗ trống (size + 16 MB); thử từng URL LAN (OkHttp, connect 5 s, đọc idle 15 s, không redirect, không proxy), 401/403/404/410 -> `Expired`, chạm được mà lỗi khác -> `Interrupted`, không tới được + có ticket -> relay, không có ticket -> `Lan`; ghi file + SHA-256 song song, vượt size -> `Size`, thiếu -> `Interrupted`, sai SHA -> xoá file, `Sha`; Huỷ khi đang tải xoá file.
- Relay: `apk.chunk` `{ticket, offset}` 256 KiB, timeout 20 s / chunk, kiểm `offset`, `total`, `eof`, base64; lỗi `invalid` / `expired` / `used` -> `Expired`, `offline` -> `Relay`. Máy chưa nối thì tự `connect` và chờ Ready max 25 s, xong ngắt lại nếu máy không nằm trong live set.
- Cài: `PackageInstaller` session (`MODE_FULL_INSTALL`, ghi `base.apk`, commit với `PendingIntent` vào `ApkInstallReceiver`; `STATUS_PENDING_USER_ACTION` mở màn xác nhận của hệ thống). Chỉ cài file nằm đúng trong `cache/apk_offer`. Xoá file sau commit. Không còn `FileProvider` cho APK.
- Màn: bottom sheet `ApkInstallSheet` (tên, variant, size MB, version, notes, đường Wi-Fi / relay, progress, trạng thái, nút Tải và cài / Thử lại / Mở cài đặt / Huỷ / Đóng); quay lại từ cài đặt "nguồn không rõ" mà vẫn đang chờ quyền thì tự chạy tiếp.
- Vào từ push: tap / nút Install của thông báo `k=apk` -> `ApkInstallEntry.offer` (offer trong payload, hoặc giải mã `e` nếu là thông báo hệ thống tự hiện). Mở app từ thông báo FCM hệ thống (`google.message_id`) cũng đi đường này. Sheet không hiện khi app đang khoá (giữ tới khi mở khoá).
- Dọn file APK cũ hơn 1 giờ khi host start.

## File mới

- `feature/apkinstall/api/ApkInstallEntry.kt`, `domain/ApkOffer.kt`, `engine/ApkInstallFlow.kt`, `data/{ApkSources,AndroidApkInstaller}.kt` (gồm `ApkInstallReceiver`), `ui/{ApkInstallSheet,ApkInstallController}.kt`, `di/ApkInstallModule.kt`.
- Test `feature/apkinstall/`: `ApkInstallFlowTest` (7), `ApkInstallUiTest` (1 + 4 shot). Ảnh `apk_idle_dark_en`, `apk_downloading_light_en`, `apk_failed_dark_en`, `apk_idle_light_vi`.

## File sửa

- `AndroidManifest.xml` (`REQUEST_INSTALL_PACKAGES`, receiver), `core/di/AppGraph.kt` (`apkInstall`, sweep), `MainActivity.kt` (Host sheet theo `lock.shut`, intent FCM), `feature/push/{api/PushEntry,di/PushModule}.kt` (`offerData`, apk tap).

## Còn treo

- Chưa cài thật qua PackageInstaller trên máy; Android 14+ có thể chặn mở màn xác nhận từ receiver khi app ở nền (chủ nhân vừa bấm nên thường ở foreground).
- MC-F3 (update) dùng lại `ApkInstallFlow` + `AndroidApkInstaller`.
- Mở sheet từ màn khác (không qua push, vd Run pane G16 gửi offer qua phiên) chưa có đường vào; `ApkInstallEntry.offer` đã sẵn.
