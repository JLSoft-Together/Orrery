# WP MC-D2 report (xong 2026-12-16)

Làm tuần tự trong main tree, chưa commit, cùng lượt chạy test với MC-D1: `:app:testDebugUnitTest :app:verifyRoborazziDebug` xanh, 1573 test, 0 fail. Đường dẫn dưới `apps/android/app/src/main/kotlin/dev/ccm/orrery/remote/`.

## Hành vi (port `push/{local_notifier,push_present,push_notice,push_menu,push_pause,pause_prompt}.dart`, Kotlin `WaitingStore`, `WaitingPushReceiver`, `OrreryWidgetProvider`, `OrreryTileService`)

- Kênh: `attention` (high), `attention_quiet` (low, không âm), `alerts` (high, clash / crash), `running` (low, không badge). Tên kênh lấy từ strings arb.
- `noticeSpec` (domain, thuần) chọn kênh, ongoing, timeout (running 6 giờ, stopped 1 phút), chronometer từ `t0`, nút: Stop (running có pane), Install (apk), tối đa 3 nút menu (`menu:<i>`), Open (done có pane).
- Tag `<machine>:<pane|kind>` (clash / crash luôn theo kind, mỗi máy 1 thông báo cảnh báo); `setGroup("orrery:<machine>")` + summary mỗi máy -> gom nhóm theo máy. `clearMachine` xoá thông báo của máy, giữ kênh running.
- `VISIBILITY_PRIVATE`: màn khoá không lộ nội dung.
- Clash / crash / open / apk luôn hiện kể cả khi tạm dừng hay đang mở session.
- Tạm dừng 1 giờ: `PushPause` (key `push.pausedUntil`), register lại với `mute` = cả 3 nhóm + `pauseUntil`, hết giờ tự bật lại; dialog xác nhận trong Settings, và nhấn giữ QS tile (`QS_TILE_PREFERENCES`) mở `PausePrompt` (tạm dừng / bật lại).
- `WaitingStore` (SharedPreferences `orrery_waiting`, cùng key Flutter): bỏ cập nhật cũ hơn, max 999, 2 nhãn x 24 ký tự; cũ quá 30 phút thì widget / tile hiện "Mở app để cập nhật"; alarm làm mới lúc hết hạn / hết tạm dừng.
- Widget Glance 1.2.0 (`WaitingWidget` + `WaitingWidgetReceiver`): số đang chờ, 2 nhãn, giờ, dòng tạm dừng; chạm mở app. Màu qua `@color/widget_*` (sáng / tối).
- QS tile `OrreryTileService`: active khi có session chờ, subtitle số chờ / tạm dừng đến / mở app.
- `WaitingPushReceiver` (c2dm RECEIVE) cập nhật widget cả khi hệ thống tự hiện thông báo.

## File mới

- `feature/notify/api/NotifyEntry.kt`, `domain/WaitingState.kt`, `data/{WaitingStore,WaitingWidget,OrreryTileService}.kt` (tile + `WaitingPushReceiver`), `di/NotifyModule.kt`.
- `feature/push/data/AndroidPushNotifier.kt`, `feature/push/domain/NoticeSpec.kt`, `feature/push/ui/PausePrompt.kt` (đếm chung D1).
- `res/values{,-vi}/strings_notify.xml` (7 key tile / widget, chép từ Flutter), `res/xml/widget_info.xml`, màu `widget_*` trong `values{,-night}/colors.xml`.
- Test: `feature/notify/WaitingStateTest` (3), `AndroidPushNotifierTest` (2: kênh / tag / nút / nhóm / clear, WaitingStore).

## File sửa

- `libs.versions.toml`, `app/build.gradle.kts` (glance-appwidget 1.2.0).
- `AndroidManifest.xml` (widget receiver, tile service, `WaitingPushReceiver`, `QS_TILE_PREFERENCES`).
- `core/di/AppGraph.kt` (`notify`, `WaitingSink` -> `NotifyModule`), `MainActivity.kt` (`PausePromptHost`, intent tile).

## Còn treo

- Widget Glance / tile chưa có ảnh Roborazzi (Glance cần `glance-appwidget-testing`, chưa thêm); chưa thử trên launcher thật.
- Notification tap -> điều hướng (menu / stop / pane) chờ MC-D3.
- Quiet theo giờ ngủ, sleep tile chờ MC-D4.
