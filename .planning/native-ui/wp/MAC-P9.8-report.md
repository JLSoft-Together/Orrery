## MAC-P9.8 (nửa mac WP-08.P9.8 Devices) (chưa commit)

Module: `.code_index/mac-devices.md`.

### Đã làm
- ffi-swift file mới `devices_ffi.rs` (browser devices, step zoom, frame fit từ `core_vm::devices::browser`), `lib.rs` chỉ thêm `mod` + `pub use`. Bridge `OrreryBridge/DevicesBridge.swift`.
- FeatureRun: `DevicesConnect.swift`, `DevicesModel+Connect.swift`, `DeviceConnectBar.swift` (cũng chứa `DeviceQrPopover`), `DeviceRowView.swift`, `DeviceMenu.swift`; sửa `DevicesModel.swift`, `DevicesView.swift` (bỏ `DeviceAddBar`, `DeviceRowView` dời file riêng).
- Kit: `KitQR(fixedContrast:)` (QR đen trên trắng mọi theme để điện thoại quét được), 6 icon mới (`camera sliders qrcode laptop rotate tablet`), token `Size.qrPopover|qrTile|deviceMenu|deviceStatus|zoomLabel`.
- 66 khoá i18n en + vi vào `Localizable.xcstrings` (lấy nguyên văn từ `ui-base/i18n`).

### Phủ DEV
- DEV-001 gộp + chọn nhiều (có sẵn), DEV-002 nút Thêm, DEV-003 lỗi theo mã (`devices.error.*`), DEV-004 chọn tất cả (có sẵn).
- DEV-005 hàng: status icon + chữ + màu, chip transport, hint unauthorized, busy theo serial.
- DEV-006 5 nút tool (Capture, UI test, App data, Perf, Files) qua `DevicesModel.onTool`; chưa gắn dialog (P9.9) thì disabled.
- DEV-007 / 008 menu máy giả lập (`DeviceMenuModel` + `DeviceMenuView`); Browser pane mac chưa có nên chưa gắn vào toolbar.
- DEV-009 pair bằng mã (lọc 6 số, hint `paired`), DEV-010 QR popover (start / event / retry / cancel / lỗi `mdns-unavailable`), DEV-011 discover + connect remembered + auto-connect, DEV-012 status `kit.status.devices-connect-status`.
- DEV-013 / 014 AVD list, normal / cold / wipe (ConfirmCard) / stop (có sẵn, thêm kitID).

### Chưa làm / ghi chú
- DEV-015 (Settings > Devices), DEV-028 (có Empty adb chưa cài sẵn), DEV-029 (cờ capability) chưa; alias / rename hàng chưa.
- `forget` gọi thẳng `ccm:dev-remove`; core xin confirm qua host call `devices.confirm`. Cần kiểm host mac trả `true` khi chủ nhân đồng ý, nếu không `forget` bị chặn (denied).
- Wipe AVD: UI confirm (ConfirmCard) và core `confirm_wipe` có thể hỏi 2 lần nếu host mac cài `devices.confirm`.
- Không gọi `dev-hold` (poll adb giữ nền như web); danh sách cập nhật qua `ccm:dev-event` và nút reload.

### Test
`swift build --build-tests` ok. Devices: DevicesModelTests + DevicesConnectTests + DeviceMenuModelTests = 22 pass, 0 fail. `swift test` đủ bộ: 128 test, 0 fail. `cargo test -p ffi-swift devices_ffi`: 2 pass. Sửa lỗi build: `DevResult: Error` (DevicesDTO.swift), thêm `import OrreryUI` cho DevicesConnect.swift và DevicesModel+Connect.swift.
