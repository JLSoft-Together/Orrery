# WP MC-F2 report (xong 2026-12-16)

Làm tuần tự trong main tree, chưa commit. Đường dẫn dưới `apps/android/app/src/main/kotlin/dev/ccm/orrery/remote/`.

Trạng thái: `:app:testDebugUnitTest :app:verifyRoborazziDebug` xanh, 1541 test, 0 fail. Chưa thử emulator / máy thật (BiometricPrompt chỉ test qua fake `DeviceAuth`).

## Hành vi (port `security/{app_lock,device_auth,lock_gate,lock_settings_page,privacy_screen}.dart`)

- `AppLock` (domain, thuần Kotlin): mặc định bật, timeout 1 giờ; key `applock.enabled` (`"0"` = tắt, giá trị khác kể cả `"true"` của migrator = bật) + `applock.timeout` (`everyOpen` / `minutes15` / `hour1` / `hours4`) trong `SecureKv` (cùng key Flutter, migrator D2 đã chép).
- Thời gian đã mở = max(đồng hồ tường, `SystemClock.elapsedRealtime`): chỉnh giờ lùi không kéo dài phiên mở.
- Timer timeout chạy coroutine; `appPaused` / `appResumed` theo `ProcessLifecycleOwner` (AppGraph); `everyOpen` khoá khi ra nền; quay lại mà còn khoá thì hỏi ngay. Pause trong lúc đang hỏi (màn mã máy của hệ thống) không khoá trừ `everyOpen`, giống Flutter.
- Nhiều chỗ hỏi cùng lúc dùng chung 1 prompt (`busy`).
- `BiometricDeviceAuth`: `androidx.biometric` 1.1.0, `BIOMETRIC_WEAK or DEVICE_CREDENTIAL`, chờ activity `RESUMED` rồi mới hiện; map lỗi như Flutter (không có khoá màn hình -> `NotAvailable`, huỷ / timeout -> `Cancelled`, còn lại `Failed`). `MainActivity` đổi sang `FragmentActivity`.
- `LockGate` bọc `AppNav`: khoá (hoặc chưa load) -> `LockScreen` che toàn bộ, nội dung vẫn sống (alpha 0 + xoá semantics + chặn chạm), tự hỏi khi hiện; app không ở foreground mà có khoá -> `LockCover`.
- `FLAG_SECURE` bật khi khoá app bật; API 33+ thêm `setRecentsScreenshotEnabled(false)` (recents che).
- Không có khoá màn hình: nút "Mở cài đặt bảo mật" + "Tắt khoá app" có xác nhận (chỉ tắt được khi máy thật sự không có khoá).
- Settings: slot `SettingsExtras.security` = `LockControls` (switch + segmented thời gian), đổi gì cũng hỏi xác thực trước; lỗi hiện dòng ghi chú đỏ dưới nhóm (thay toast).
- Host: `RemoteHost.setLocked(enabled && locked)` lúc boot (trước `startAll`) và theo mọi lần đổi.

## Cắm vào chỗ đang chờ F2

- MC-E1: `TestDevModule(host, ActionAuth { lock.authorizeNow() })` (wipe / reinstall hỏi xác thực thật; `NotAvailable` cho qua như Flutter).
- MC-D5: `AppNav` chỉ mở `ShareRoute` khi `lock.shut == false`; share tới lúc đang khoá được giữ tới khi mở khoá; share tới mà phiên đã quá timeout thì khoá ngay (`lockIfExpired`).
- MC-B5: `DangerController(graph.dangerAuth)` cho Chat / Queue / Terminal (VM nhận `danger` qua constructor) -> danger hỏi qua `lock.confirm()` thay dialog trong app.

## File mới

- `feature/lock/api/LockEntry.kt`; `domain/{LockModel,AppLock}.kt`; `data/{BiometricDeviceAuth,ActivityRef,PrivacyWindow}.kt`; `ui/{LockScreen,LockGate,LockControls,LockSettingsViewModel}.kt`; `di/LockModule.kt`.
- `res/values-v28/themes.xml`, `res/values-night-v28/themes.xml` (giữ theme Material cho API 28+).
- Test `feature/lock/`: `AppLockTest` (13), `LockUiTest` (`LockGateTest` 5 + shot 7). Ảnh `lock_screen_{dark,light}_en`, `lock_missing_dark_en`, `lock_settings_{light,dark}_en`, `lock_screen_light_vi`, `lock_settings_light_vi`.

## File sửa

- `gradle/libs.versions.toml`, `app/build.gradle.kts` (biometric 1.1.0, fragment 1.8.9).
- `res/values{,-night}/themes.xml`: parent AppCompat cho API 26-27 (dialog vân tay của biometric 1.1.0 dưới API 28 cần theme AppCompat).
- `MainActivity.kt` (FragmentActivity, `lock.attach`, `lock.Gate`), `core/di/AppGraph.kt` (`lock`, load lúc boot, foreground, host locked, `dangerAuth`, extras settings, ActionAuth), `core/nav/AppNav.kt` (giữ share).
- `feature/{chat,queue,terminal}/di/*Entries.kt`, `QueueViewModel.kt`, `TerminalPaneViewModel.kt` (tham số `danger`).

## Còn treo

- Chưa chạy trên máy thật: BiometricPrompt, `FLAG_SECURE`, dialog vân tay API 26-27.
- Deep link giữ tới khi mở khoá thuộc MC-D3 (dùng `LockEntry.shut` y như share).
- Queue `retry` hỏi xác thực (`authorizeNow` trong `queue_driver.dart`) chưa port.
- Danger nay luôn hỏi khoá thiết bị (kể cả khi khoá app tắt), giống Flutter `confirmDanger`; dialog trong app của B5 không còn hiện trong app thật.
