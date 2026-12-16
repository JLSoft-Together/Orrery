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
- `DeviceMenu.swift`: `DeviceMenuModel` + `DeviceMenuView` (menu máy giả lập của Browser pane: radio, rotate, zoom). Browser pane mac chưa có; gắn khi làm SPEC-07 (DEV-008).

## Test id (kitID)
`button.devices-{address,pair-toggle,connect,qr,discover,remembered,qr-retry,qr-cancel,emulator-{start,cold,wipe,stop},tool-<tool>,action-<act>}`, `switch.devices-auto-connect`, `status.devices-connect-status`, `status.devices-qr`, `qr.devices-qr`, `row.devices-row.<serial>`, `popover.devices-qr`, `popover.device-menu`, `button.device-{<id>,rotate,zoom-in,zoom-out,zoom-reset}`.

## Còn thiếu (đã ghi report)
DEV-015 (Settings > Devices), DEV-029 (cờ capability), alias / rename hàng, confirm UI cho `forget` (core xin confirm qua host call `devices.confirm`), dialog P9.9.
