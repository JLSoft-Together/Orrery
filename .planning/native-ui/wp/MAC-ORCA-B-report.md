# MAC-ORCA-B report: kit điều khiển mac theo số đo Orca

Ngày 20/12/2026. Gói B của `MAC-ORCA-GAP.md` (mục 15-20, 28-30, 32, 34). Chưa commit. Đường dẫn Swift tính từ `apps/mac/Sources/`.

## 1. Từng mục

| Mục | Việc | File:dòng |
|---|---|---|
| 15 nút | `KitButtonSize` lg 36 / md 32 / sm 28 / xs 24, chữ 14 / 12, icon 16 / 12; tham số `size` (mặc định `.sm`, giữ cỡ 28 cũ) ở `KitButton`, `KitButtonStyle`, `ControlFace`, `KitMenuButton` | `OrreryUI/Theme/Dim+Kit.swift:3`, `OrreryUI/Kit/Button.swift:13,38,64`, `OrreryUI/Kit/Popover.swift:55` |
| 16 menu | `KitMenuCard` + `KitMenuRow`: bo 12, p6, min 176, hàng 26, tint hover. `KitMenu.pop` vẫn là NSMenu hệ thống (chưa nối card, xem mục 4) | `OrreryUI/Kit/MenuCard.swift:3`, `Dim+Kit.swift` (`KitMenuMetrics`) |
| 17 dialog | `DialogCard(size: KitDialogSize)` 420 / 480 / 520 / 680, bo 10, đệm 20, bỏ vạch đầu / chân; `ConfirmCard` dùng `.sm` / `.md` | `OrreryUI/Kit/Dialog.swift:3,28`, `OrreryUI/Kit/Confirm.swift:28` |
| 18 tooltip | nền ink, chữ canvas, mũi tên, trễ 600 | `OrreryUI/Kit/Tooltip.swift:8,36` |
| 19 toast | 416, bo 10, đệm 16 x 14, X tròn 24, nút hành động 32; `toastCardFrame()` dùng chung với `CoreToastCard` | `OrreryUI/Kit/Toast.swift:50,60-92`, `OrreryUI/Kit/CoreToastCard.swift:46,51` |
| 20 palette | 660, bo 14, ô gõ 48, list max 400, chip 24 bo 6, hàng bo 10, `PopoverCard(radius:)`; chân gợi ý phím có sẵn | `OrreryUI/Kit/CommandPalette.swift:137-216,278`, `OrreryUI/Kit/Popover.swift:4`, `FeaturePalette/PaletteView.swift:26-38` |
| 28 switch | `KitSwitch` 36x20 knob 14, gọn 24x14 knob 10, `KitSwitchMetrics` | `OrreryUI/Kit/SwitchKit.swift:21`, `Dim+Kit.swift` |
| 29 check / radio | 16, góc 4, radio có chấm 8; slider knob 16 | `OrreryUI/Kit/Toggles.swift:36,88`, `OrreryUI/Kit/SwitchKit.swift:3-17`, `Kit/Dialog.swift` (`Radio`) |
| 30 ô nhập | viền 1 bo 8, `.small` 28 (mặc định) / `.regular` 36, `appearance: .bare` cho ô trong palette và select; `KeyField.style` | `OrreryUI/Kit/TextField.swift:7-60`, `OrreryUI/Kit/KeyField.swift:36` |
| 32 keycap | `KeyHint` cao 20, min rộng 24, bo 4, đệm 6 | `OrreryUI/Kit/Chip.swift:93-100` |
| 34 màn trống | `EmptyRing` vòng 48 + icon 24, gap 12, ghi chú max 384 | `OrreryUI/Kit/EmptyState.swift:15-45` |

Hằng mới nằm ở `OrreryUI/Theme/Dim+Kit.swift` (không sửa `Tokens.swift`, `Dim+Shell.swift`, `Dim+Parts.swift`). Không có comment trong code mới.

## 2. Test

Máy: `swift build --build-tests -j 4` và test chạy trong bản sao cô lập (xoá xong) vì build chung vỡ ở file của gói P7.19 (`DiffNotesCore.swift`, thiếu symbol FFI); sau đó build chung xanh (`Build complete`, bản đã có sửa của gói này).

- Test mới `OrreryUITests/KitOrcaMetricsTests.swift` (11 test: cỡ nút + chiều cao thật qua `NSHostingView`, switch, check / radio, field, dialog, toast, tooltip gate 600, palette, keycap, vòng 48, menu card).
- Sửa `KitWidgetModelTests.testTooltipGate` (400 thành 600).
- `swift test --skip-build --filter OrreryUITests`: 223 + 11 test, 0 lỗi (cần `ORRERY_FONTS_DIR=<repo>/assets/fonts` trong bản sao; không đặt thì 26 lỗi font, không do gói này).
- `OrreryUISnapshotTests`: 28 test, 0 lỗi sau khi ghi baseline mới. AppShellTests 145 / 0 lỗi. FeatureNotifyTests 94 / 0 lỗi. FeaturePaletteTests 22 / 0 lỗi (FeatureSettings chưa có thư mục test riêng).

## 3. Baseline chờ duyệt (49 PNG, `apps/mac/Tests/OrreryUISnapshotTests/__Snapshots__`)

- `KitSnapshotTests`: `testButtonStates`, `testKitGallery`, `testSyntaxNotesAndConfirm` x (galaxy, orrery-dark, orrery-light) = 9
- `KitWidgetSnapshotTests`: `testControlsGallery`, `testColorPickerAndZoom` x 3 theme = 6
- `ThemeSnapshotTests/testEveryThemeIdAndAlias.*` = 34 (đổi do keycap / nút / ô nhập trong khung theme)

Đã xem `testControlsGallery.orrery-dark.png`: checkbox / radio 16, tooltip ink có mũi tên, ô chọn bo 8, keycap đúng. Còn lại chưa xem từng ảnh.

## 4. Treo

- `KitMenu.pop` (NSMenu native) chưa đổi sang `KitMenuCard`: cần panel / popover tự vẽ, mất điều hướng phím và accessibility của NSMenu. Card đã sẵn để nối sau.
- `KitSwitch` chưa có chỗ dùng (Settings còn checkbox / segmented); chưa thêm vào gallery snapshot.
- Ô nhập chưa có vòng focus (NSTextField không báo focus lên SwiftUI); nút gửi composer, `PromptBox` 14 thuộc gói C.
- `Size.toast` 360, `Size.palette` 560, `Size.dialog` 640, `Size.radio` 14 trong `Tokens.swift` vẫn còn (không được sửa), chỉ còn `Size.radio` dùng ở `ColorPicker.swift` và `Size.dialog` / `Size.palette` / `Size.toast` hết nơi dùng; để gói A dọn.
- Dialog mặc định `.xl` 680 (trước 640): các dialog nhỏ nên đặt `size: .sm` / `.md` dần.
- Ô nhập mặc định đã có viền: các thanh tìm (rail, git log, usage, disk, orbit) giờ có khung 28; cần chủ nhân xem bằng mắt ở app thật.
