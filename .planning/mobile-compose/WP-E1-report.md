# WP MC-E1 report (xong 2026-12-16)

Làm thẳng trong main tree (chưa commit). Đường dẫn dưới `apps/android/app/src/main/kotlin/dev/ccm/orrery/remote/`.

Trạng thái: `:app:testDebugUnitTest :app:verifyRoborazziDebug` xanh, 1404 test, 0 fail (WP này thêm 31). Chưa thử với desktop thật (`qa.devices` / `qa.shot` / `qa.act`).

## File mới

- `feature/testdev/api/TestDevRoute.kt` (`TestDevRoute`, cổng `ActionAuth`).
- `feature/testdev/domain/TestDevModel.kt` (5 action, thiết bị, bản build, `actionEnabled`, `actionFields`, `TestShot` jpeg RAM max 400 KiB kiểm magic `FFD8`, map lỗi), `TestDevReply.kt` (Done / Pending / Cancelled / lỗi).
- `feature/testdev/data/TestDevSource.kt` (`RemoteTestDevSource`: `MachineCommands`, events, view).
- `feature/testdev/ui/TestDevViewModel.kt`, `TestDevScreen.kt`, `DeviceCard.kt`, `ShotViewer.kt` (zoom 1x-5x).
- `feature/testdev/di/TestDevModule.kt`, `TestDevEntries.kt`.
- Test `src/test/.../feature/testdev/`: `TestDevModelTest` (7), `TestDevViewModelTest` (12), `TestDevScreensTest` (10), `TestDevScreenshotTest` (3), `TestDevFakes.kt`.
- Ảnh Roborazzi: `testdev_page_{light,dark}_en`, `testdev_page_light_vi`.

## File sửa

- `feature/viewers/di/ViewersEntries.kt` (`ViewerTool.TestDev` -> `TestDevRoute`, mục chỉ hiện khi desktop có cap `qadev`), `core/di/AppGraph.kt` (`testDev`), `core/nav/AppNav.kt` (`testDevEntries`).

## Quyết định

- `qa.shot` timeout 25 s, `qa.act` timeout 70 s; ảnh chỉ giữ trong RAM (map theo thiết bị, chụp mới thay ảnh cũ), không ghi đĩa.
- Điều khiển chỉ khi `qa.devices.full` và role phone full; mỗi thiết bị một lệnh một lúc (busy đặt đồng bộ).
- Clear / Reinstall gọi `ActionAuth.authorize()` trước khi gửi; từ chối thì toast "Chưa xác nhận trên điện thoại"; desktop trả confirm thì toast "chờ xác nhận trên máy tính".
- Nút "Run log" mở `RunLogRoute` của MC-C4 với `cwd` của bản build.

## Còn treo

- `ActionAuth` mặc định luôn cho qua: chờ MC-F2 (BiometricPrompt + mã máy) để cắm xác thực thật ở `TestDevModule` / `AppGraph`.
- Deep link / push mở thẳng màn máy test (MC-D3).
- Chưa thử với adb thật, chưa đo ảnh chụp lớn trên máy yếu.
- Roborazzi ảnh testdev dùng TimeZone UTC cố định trong harness.
