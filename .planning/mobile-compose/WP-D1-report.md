# WP MC-D1 report (xong 2026-12-16)

Làm tuần tự trong main tree, chưa commit. Đường dẫn dưới `apps/android/app/src/main/kotlin/dev/ccm/orrery/remote/`.

Trạng thái: `:app:testDebugUnitTest :app:verifyRoborazziDebug` xanh, 1573 test (gồm cả MC-D2), 0 fail. Chưa thử máy thật / Firebase thật.

## Hành vi (port `push/{push_service,push_seal,push_config,push_gateway,push_background,remote_host_push,push_providers,push_notice,push_menu,push_pause,waiting_record,waiting_update}.dart`)

- `PushConfig` từ event `push.config` của từng máy (kiểm regex như Flutter), lưu `push.configs` trong `SecureKv`; key cũ Flutter giữ nguyên (`push.enabled`, `push.configs`, `push.unregister`, `push.mute`, `push.content`, `push.sealOk`, `push.pausedUntil`, `push.waiting.v1`).
- `FirebasePushGateway`: `FirebaseApp.initializeApp` lúc chạy từ config (không plugin google-services, không `google-services.json`). Config đang dùng chép thêm vào SharedPreferences `orrery_push_boot` (chỉ apiKey / appId / senderId / projectId, không phải secret) để `App.onCreate` dựng lại FirebaseApp trước khi `FirebaseMessagingService` nhận tin lúc app bị kill.
- Chỉ 1 project Firebase một lúc: máy dùng project khác = `foreign`, không register (như Flutter).
- `PushService` (engine, chạy tuần tự trên 1 dispatcher): `setEnabled` mở Firebase, xin `POST_NOTIFICATIONS` (API 33+, `NotificationPermission` qua ActivityResult), lấy token, `push.register` mọi máy có session; tắt thì `push.unregister`, máy offline vào hàng `push.unregister` gửi khi nối lại, xoá token. Token refresh -> register lại. Field register: `token`, `platform`, `locale`, `mute`, `pauseUntil`, `content`, `seal: 2`, `sealOk`.
- `OrreryMessagingService.onMessageReceived` -> `PushInbox.handle` (chờ boot `ready`, max 9 s): ghi waiting (`push.waiting.v1` + WaitingStore), `clear` xoá thông báo của máy, giải mã `e` qua Rust `push_open` (`RemoteFfi.openPush`, khoá máy + khoá desktop `mkey`), lỗi / thiếu khoá -> chữ cố định theo kind; hiện lỗi -> thử bản chữ cố định; `sealOk` = on / off theo kết quả.
- Nhiều máy: tiêu đề có `"<máy>: "` khi có từ 2 máy chưa thu hồi trở lên (như Flutter).
- Foreground + session của máy đang mở -> không hiện (trừ `open`, `apk`, `clash`, `crash`). Tin hệ thống đã tự hiện lúc nền (`notification` payload) không hiện trùng.
- Tap thông báo / nút: `PendingIntent` vào `MainActivity` với `push_payload` + `push_action` -> `PushEntry.links` (link `orrery-remote://m/...`, menu `?menu=&i=`, `?stop=1`). Điều hướng theo link thuộc MC-D3.
- Settings: slot mới `SettingsExtras.push` = `PushSettings` (switch chính, 3 nhóm waiting / done / error, Include content, tạm dừng 1 giờ); chưa set up / foreign hiện dòng gợi ý; lỗi quyền / unavailable hiện ghi chú đỏ.

## Bảo mật

- Không log token, khoá, nội dung giải mã. Khoá máy chỉ đọc từ `KeyStore` (SecureKv), không rời máy. Nội dung push do desktop che + max 120 ký tự (ngoại lệ 8); phone không thêm gì.
- Không thêm `google-services.json`, không plugin gms.

## File mới

- `feature/push/api/PushEntry.kt` (+ `PushOwner`); `domain/{PushConfig,PushMenu,PushNotice,PushWaiting,PushSeal,PushModel,NoticeSpec}.kt`; `engine/{PushService,PushInbox,PushPause,PushedWaiting}.kt`; `data/{FirebasePushGateway,RemoteHostPush,AndroidPushTexts,NotificationPermission,OrreryMessagingService,AndroidPushNotifier}.kt`; `ui/{PushSettings,PushViewModel,PausePrompt}.kt`; `di/PushModule.kt`.
- `res/drawable/ic_stat_orrery.xml` (chép từ Flutter), màu `notification_accent`.
- Test `feature/push/`: `PushDomainTest` (8, có vector thật `push_seal_v2.json` qua Rust host lib), `PushServiceTest` (6), `PushInboxTest` (6), `AndroidPushNotifierTest` (2), `PushUiTest` (3 + 4 shot). Ảnh `push_settings_{dark_en,light_vi}`, `push_settings_paused_light_en`, `push_not_set_up_dark_en`.

## File sửa

- `libs.versions.toml`, `app/build.gradle.kts` (firebase-messaging 26.0.1, không BOM).
- `AndroidManifest.xml` (`POST_NOTIFICATIONS`, service `MESSAGING_EVENT`).
- `App.kt` (`PushOwner`, `FirebaseBoot.restore`), `MainActivity.kt` (attach quyền, tap intent, onResume refresh quyền), `core/di/AppGraph.kt` (`push`, start trong `startHost`, slot settings).
- `feature/settings/api/SettingsApi.kt` (`push` slot), `SettingsScreen.kt`, `SettingsModule.kt` (truyền machineId).

## Còn treo

- Chưa thử Firebase thật, chưa thử app bị kill nhận push, chưa thử update tại chỗ từ Flutter (token mới cần register lại: đã register khi session Ready).
- Sleep digest / quiet theo giờ ngủ (MC-D4) chưa có: `quiet` luôn false.
- APK tap (`k=apk`) nối vào MC-E3; deep link điều hướng thuộc MC-D3.
- `showStopped` (thông báo "đã dừng" sau nút Stop) chưa port, cần màn terminal xử lý `?stop=1` (MC-D3).
