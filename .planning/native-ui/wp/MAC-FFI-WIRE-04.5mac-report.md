# MAC-FFI-WIRE + WP-04.5 nửa mac: báo cáo

Ngày 2026-12-16. Chưa commit.

## Làm được
### A. MAC-FFI-WIRE
1. Lỗi `Api`: `ChannelError.api(AppError)` mới. `IpcReply.error` map `OrreryError.Api(code, detail)` sang `AppError(code:detail:)`; `Unavailable` vẫn qua `ChannelError.from(text:)` (`not ported:`); `AppError.parse` chuỗi / JSON giữ làm dự phòng. `CoreBootError` (`ErrorMap.swift`) giữ `.Api` thành `.unavailable`, `CoreLifecycle.alert` switch trên `CoreBootError` nên không cần đổi. `DiskModel` thêm case `.api`.
2. `CoreBoundsPort(live:)`: core chạy thì `lookBounds()` / `setLookBounds(bounds:)`, trước boot (hoặc sau `requestQuit`) giữ `appearanceBounds` / `setAppearanceBounds`. `CoreLifecycle.liveHandle` (Mutex).
3. Huỷ: `Channels.call(_,_,cancel:)` (mặc định chuyển về `call` cũ), `FfiChannels` gọi `ipcDispatchCancel`, `ApiDomain` bọc flight trong `CancelScope.run`; `.Api("cancelled")` thành `AppError.cancelled`. Rust huỷ giữa chừng chưa có (facade đồng bộ), chỉ kiểm token trước khi chạy.
4. `GatewayChannels` (`OrreryBridge`): `AppController` gắn domain `prompts` của `ApiGateway` vào `app.channels`, nên `PromptStore` (đọc / ghi `ccm:prompts-*`) đi qua `ApiDomain` (coalesce đọc, huỷ, lỗi typed). `notFound` thành `.notPorted`, `failed("offline")` thành `.offline`. 7 domain P3 / P4 còn lại chưa chuyển.

### B. WP-04.5 nửa mac
- `OrreryBridge/MotionBridge.swift`: bọc FFI motion / sky.
- `ThemeStore`: `motionPref` (pref `ccm.next.motion`), `osReducedMotion` (AppController cập nhật qua `accessibilityDisplayOptionsDidChangeNotification`), `motion` (`motionEffective`: app thắng, mặc định theo OS), `starsOn`.
- `OrreryUI/Motion.swift`: `Motion.animation` (nil khi Off), `.motionAnimation`, `trackWindowVisible` (occlusion, `TimelineView` tạm dừng khi cửa sổ ẩn), `BellShake`, `CheckPopMark` (2 thay thế lottie, tự dừng sau 450 ms / `base`).
- `Kit/Spinner.swift`: quay chỉ ở Full (`motionSpinnerFrame`), Reduced / Off là chấm tĩnh + chữ. Thay lottie thứ 3 = spinner.
- `OrreryUI/Backdrop.swift`: `SkyTileCache` (rasterize 1 lần mỗi layer + scale, cache `CGImage`), `SkyPlan.quads` (lát theo `skyTileGrid`), `SkyBackdrop` (Canvas tĩnh, không timer, không blur / gradient), gắn trong `RootView` trước `kitSurface(.canvas)`, chỉ vẽ khi theme có `stars`.
- Shimmer, `StatusIcon`, `SettingsFlash` đọc `theme.motion` (Off / Reduced không còn chuyển động lặp).

## Lệch / lưu ý
- Chưa đo CPU ẩn 1 phút (`budget.mjs --cpu-hidden 60`) và chưa so ảnh sao với web (G3 tay). Thiết kế: không timer nào cho backdrop; `Spinner` / `BellShake` / `CheckPopMark` pause khi cửa sổ không visible.
- Chưa dùng `BellShake` / `CheckPopMark` / `Spinner` ở view nghiệp vụ nào (kit sẵn, chờ feature gắn); backdrop thì đã gắn ở `RootView`. Setting UI chọn Full / Reduced / Off chưa có (chỉ pref `ccm.next.motion`).
- `ThemeStore.init` thêm tham số `osReducedMotion` (mặc định đọc NSWorkspace).
- Rust: không thiếu gì.

## Test
- `node scripts/mac-core.mjs` rồi `swift test`: xanh toàn bộ, 0 failure (5 snapshot lệch font cũ không fail ở lần chạy này; không re-record cái nào).
- Mới: `ApiWireTests` (7), `MotionBridgeTests` (5), `MotionUITests` (6), `CoreBoundsPortLiveTests` (4), `MotionSnapshotTests` (2).
- Snapshot baseline mới (record lần đầu): `__Snapshots__/MotionSnapshotTests/testSpinnerRestingForReducedAndOff.{reduced,off}.png`, `testGalaxyBackdropStaticSky.galaxy.png` (đã xem 1 lần: sao đúng hướng, nền đen).
- `node scripts/mac-arch-check.mjs`: 0 violation. `node scripts/index-check.mjs`: ok 110 file, 0 lỗi.

## File
Sửa: `Sources/OrreryBridge/{Channels,ApiError,FfiChannels,ApiGateway}.swift`, `Sources/AppShell/{AppController.swift,Core/CoreLifecycle.swift,Windows/CoreBoundsPort.swift}`, `Sources/OrreryUI/Theme/ThemeStore.swift`, `Sources/OrreryUI/Kit/{EmptyState,StatusBadge,SettingsKit}.swift`, `Sources/Router/RootView.swift`, `Sources/FeatureDisk/DiskModel.swift`, `Tests/AppShellTests/CoreBoundsPortTests.swift`.
Mới: `Sources/OrreryBridge/{GatewayChannels,MotionBridge}.swift`, `Sources/OrreryUI/{Motion,Backdrop}.swift`, `Sources/OrreryUI/Kit/Spinner.swift`, `Tests/OrreryBridgeTests/{ApiWireTests,MotionBridgeTests}.swift`, `Tests/OrreryUITests/MotionUITests.swift`, `Tests/OrreryUISnapshotTests/MotionSnapshotTests.swift` + 3 ảnh gốc.
Index: `.code_index/{mac-ffi-gaps,motion,mac-kit,mac-api,mac-core,_meta}.md`.
