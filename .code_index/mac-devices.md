# mac Devices (MAC-P9.8)

Report: `.planning/native-ui/wp/MAC-P9.8-report.md` (viết cuối WP). Mở rộng `FeatureRun` (DevicesDTO / DevicesMerge / DevicesModel / DevicesView có từ P9.3). Lệnh adb / emulator chỉ chạy khi chủ nhân bấm (không có poll, `reload` chỉ gọi `ccm:dev-snapshot` + `ccm:avd-list`).

## ffi-swift (file mới, không đụng core-vm)
- `apps/core/crates/ffi-swift/src/devices_ffi.rs`: `devices_browser_list` (5 máy từ `core_vm::devices::browser::DEVICES`), `devices_step_zoom`, `devices_zoom_min|max`, `devices_frame_fit`. Test `cargo test -p ffi-swift devices_ffi` (2). `lib.rs` chỉ thêm `mod` + `pub use`.
- Bridge: `apps/mac/Sources/OrreryBridge/DevicesBridge.swift` (`BrowserDevice`, `BrowserFrameFit`, `DevicesBridge`).

## FeatureRun
- `DevicesConnect.swift`: `QrStatus`, `QrSession`, `DevErrorText` (mã lỗi -> `devices.error.<code>`, `cancelled` bị bỏ qua), `RowAction.actions(for:)` (port `rowActions` web), `DeviceTool`, `DevicesDTO.qrStart|qrEvent|firstFailure|idsArgs`.
- `DevicesModel+Connect.swift`: `startQr` / `closeQr` (gen counter như web, session trễ tự cancel), `applyQr` (sự kiện `ccm:dev-event` type `qr`), `discover`, `remembered` + `connectRemembered`, `setAutoConnect`, `run(RowAction, id)`, `pairWithCode` (detail `paired` giữ address + `pairedHint`), `rowBusy` đếm busy theo serial, `onTool` (dialog P9.9 gắn vào đây; chưa gắn thì 5 nút tool disabled).
- `DeviceConnectBar.swift`: thanh kết nối (address, pair bằng mã, QR popover, discover, remembered, auto-connect) + `DeviceQrPopover` (QR đen trên trắng `KitQR(fixedContrast:)`, status + retry / cancel).
- `DeviceRowView.swift`: hàng (status icon + chữ + màu, chip transport, 5 nút tool khi `ready`, nút `toWifi / disconnect / reconnect / forget`, AVD start / cold / wipe / stop).
- `DeviceMenu.swift`: `DeviceMenuModel` + `DeviceMenuView` (menu máy giả lập của Browser pane: radio, rotate, zoom). gắn bằng `DeviceMenuButton` + mở URL bằng trình duyệt hệ thống (`BrowserLink`, B16B, `mac-devices-tools.md`).

## Test id (kitID)
`button.devices-{address,pair-toggle,connect,qr,discover,remembered,qr-retry,qr-cancel,emulator-{start,cold,wipe,stop},tool-<tool>,action-<act>}`, `switch.devices-auto-connect`, `status.devices-connect-status`, `status.devices-qr`, `qr.devices-qr`, `row.devices-row.<serial>`, `popover.devices-qr`, `popover.device-menu`, `button.device-{<id>,rotate,zoom-in,zoom-out,zoom-reset}`.

## Còn thiếu (đã ghi report)
Dialog P9.9 đã gắn ở MAC-B11A (cuối file), menu giả lập `DeviceMenuView` gắn ở B16B, `ccm:dev-hold` gọi từ B15C.

## MAC-B10C Settings > Devices (DEV-015, DEV-029)
- `FeatureRun/DevicesPanel.swift`: `DevicesPanel(model:embedded:)` dùng chung cho trang Devices (`DevicesView` chỉ còn header + ScrollView) và Settings > Connect > Android. Gồm adb version, `DeviceConnectBar`, `DevicesConfirm` (Banner confirm wipe + forget, không modal), note / busy, `Segmented` lọc `devices-filter` (all / remote / adb / emulator, remote ẩn khi 0), list `DeviceRowView`, empty có nút `devices-pair-adb` + `devices-empty-connect-phone`, lỗi `DevicesLoadFailed` + `devices-retry`.
- `FeatureRun/DevicesFilter.swift`: `DevicesFilter`, `DeviceCapabilities` (`hasDevices` = kênh `ccm:dev-snapshot` có, `hasApkSize` = `apkSizeReady`, `hasDeviceCapture` / `has(tool)` = `enabledTools`), `DevicesModel.caps` / `shownRows` / `filterCounts` / `requestForget` / `confirmForget`. Nút tool trong `DeviceRowView` chỉ hiện khi `caps.has(tool)` (P9.9 dialog gắn xong thì set `enabledTools` + `onTool`).
- `DevicesModel`: thêm `pendingForget`, `filter`, `enabledTools`, `apkSizeReady`, `onConnectPhone` (Router gắn `openSettings("remote")`).
- Settings: `SettingsModel.devicesPanel` (closure `AnyView`, FeatureSettings không import FeatureRun); `Router/AppModel.swift` gắn `DevicesPanel(embedded: true)`; `DevicesSection` rơi về list chỉ đọc khi closure nil.
- Test: `FeatureRunTests/DevicesFilterTests`. kitID mới: `panel.devices|settings-devices`, `confirm.devices-{wipe,forget}`, `button.devices-{wipe,forget}-{confirm,cancel}`, `button.devices-{add,reload,retry,connect-phone,header-connect-phone,empty-connect-phone,pair-adb}`, `status.devices-{error,none}`, `empty.devices-empty`.

## MAC-B10F alias, confirm một lần, cờ capability nối thật
- Alias: `DevicesModel+Alias.swift` (`beginRename` / `commitRename` / `cancelRename`, gọi `ccm:dev-alias [id, text|null]`, trim, max 64, text rỗng = null, không đổi thì bỏ qua), `AdbDevice.alias`, `DevicesDTO.aliasArgs`. Row: nút `devices-action-rename`, field `devices-rename-field` (Enter lưu, Esc huỷ).
- Confirm: core `remove` và `avd-start wipe` luôn gọi host `devices.confirm` (host mac = `NSAlert` qua `MacDialogs.confirm`). Panel Devices không có banner confirm riêng: forget (`run(.forget)`) và wipe (`wipeAvd`) gọi thẳng lệnh core, core hỏi 1 lần. `HostConfirmGate` đã bỏ; `hooks.confirm` luôn hiện NSAlert.
- Capability: `DevicesModel+Caps.swift` `probeIfNeeded()` trong `reload()`: chỉ probe lần đầu hoặc khi `available` đổi (cache, `rowCall` reload không probe lại), huỷ khi `unlisten()` / probe mới. Gọi rỗng 6 kênh (`dev-screencap`, `dev-ui-read`, `appdata-list`, `perf-history`, `devfs-list`, `dev-built-apk`); chỉ success / `invalid` / `denied` mới bật `enabledTools` / `apkSizeReady`, timeout / lỗi lạ không bật.
- Chọn tất cả theo `shownRows`; đổi `filter` thì prune selection về hàng đang hiện. Panel nhúng `unlisten()` khi rời (`onDisappear`).

## MAC-B11A dialog 5 công cụ thiết bị (DEV-016..021, P9.9)
- Gắn: `AppModel+DevicesPanel.swift` `model.onTool` -> `devices.makeToolSession(tool,row)` -> `overlay = .deviceTool(session)`; `RootView.overlay` render `DeviceToolDialog`. Chỉ hàng có `adb` (AVD tắt không có tool).
- `DeviceToolSession` (`DeviceToolSession.swift`): `Kind` giữ 1 model theo tool; `end()` (gọi `onDisappear` dialog) đóng handle db của App data. `DeviceToolSupport.swift`: `ToolLoad`, `DeviceToolCall.outcome` (`ok:false` -> chuỗi lỗi qua `DeviceToolText` = `DevErrorText` + mã `devtools.error.*`), `PkgRule` (package hợp lệ + nhớ ở `ccm.devtools.pkg`), `ToolFormat`.
- Capture: `ccm:dev-screencap [id]` -> PNG data URL -> `NSImage`; nút chụp lại, copy ảnh. UI test: `dev-ui-read/set/restore [id, change|pkg]`, đổi `night`, `fontScale` (5 mức), `animations`; density / locale chỉ đọc; Khôi phục tất cả có confirm.
- App data: `appdata-list` (cần package), mở prefs (`appdata-prefs-read`, chỉ đọc) và db (`appdata-db-open` -> danh sách bảng + số dòng, `appdata-db-close` khi quay lại / đóng). Perf: `perf-history/measure/cold` (arg `device` = tên hàng), `perf-reset` và `perf-clear` có confirm, sparkline PSS. Files: `devfs-list` scope sdcard (root `/sdcard`) hoặc app (root `/`), mở thư mục, lên 1 cấp, `devfs-mkdir`, `devfs-delete` có confirm (preview path).
- Mọi tool: shimmer đúng vị trí khi tải, `ToolFailure` + Thử lại, empty state; request cũ bị bỏ qua nhờ `gen`. Không timer.
- Test: `FeatureRunTests/DeviceToolsTests`. Phần còn treo của B11A đã làm ở `mac-devices-tools.md`.

## MAC-B15C ccm:dev-hold, xác nhận phần treo P9.8
- `DevicesModel.listen()` gọi `ccm:dev-hold [true]` (1 lần, chỉ khi chưa listen), `unlisten()` gọi `[false]`; core giữ watch adb theo sự kiện, mac không poll. `DevicesView` thêm `onDisappear { unlisten() }` (Panel nhúng đã có). Test `DevicesHoldTests` (DevicesAliasTests.swift).
- Xác nhận đã xong: DEV-015 / DEV-029 (B10C), alias (B10F), 5 tool (B11A / B12B), forget / wipe confirm qua host `devices.confirm` (NSAlert ghi thiết bị + serial).
- B16B: `DeviceMenuView` đã gắn (không có Browser pane, mở URL bằng trình duyệt hệ thống).
