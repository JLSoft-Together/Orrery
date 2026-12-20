# mac-kit-orca: kit điều khiển theo số đo Orca (MAC-ORCA-B)

Số đo lấy từ `Dim.*` (`Theme/Dim+Shell.swift`, `Dim+Parts.swift`); phần chưa có chỗ chứa nằm ở `Theme/Dim+Kit.swift` (`KitButtonSize`, `KitDialogSize`, `KitFieldSize`, `KitSwitchMetrics`, `KitMenuMetrics`).

| Kit | Đổi | File |
|---|---|---|
| Button | `size: KitButtonSize` (lg 36 / md 32 / sm 28 / xs 24, chữ 14 / 12, icon 16 / 12), mặc định `.sm` giữ cỡ 28 cũ; truyền qua `KitButtonStyle`, `ControlFace`, `KitMenuButton` | `Kit/Button.swift`, `Kit/Popover.swift` |
| Switch | `KitSwitch(label, id:, compact:, isOn:)` 36x20 knob 14, gọn 24x14 knob 10 | `Kit/SwitchKit.swift` |
| Checkbox / Radio | 16, góc 4, radio có chấm 8; slider knob 16 | `Kit/Toggles.swift`, `Kit/SwitchKit.swift` |
| TextField | `size: KitFieldSize` (`.small` 28 mặc định, `.regular` 36), `appearance: .bordered` (viền 1 bo 8) hoặc `.bare`; palette và select popup dùng `.bare` | `Kit/TextField.swift`, `Kit/KeyField.swift` (`style`) |
| Dialog | `DialogCard(size: KitDialogSize)` 420 / 480 / 520 / 680 (mặc định `.xl`), bo 10, đệm 20, bỏ vạch đầu / chân; `ConfirmCard` dùng `.sm` / `.md` + nút `.md` | `Kit/Dialog.swift`, `Kit/Confirm.swift` |
| Toast | 416, bo 10, đệm 16 x 14, nút X tròn 24 (`ToastCloseButton`), nút hành động `.md`; `toastCardFrame()` dùng chung với `CoreToastCard` | `Kit/Toast.swift`, `Kit/CoreToastCard.swift` |
| Tooltip | nền ink, chữ canvas, mũi tên `TooltipArrow`, trễ 600 (`Dim.Timing.tooltipDelayMs`) | `Kit/Tooltip.swift` |
| Palette | 660, bo 14 (`PopoverCard(radius:)`), ô gõ 48, danh sách max 400, chip 24, hàng bo 10 | `Kit/CommandPalette.swift`, `FeaturePalette/PaletteView.swift` |
| Keycap | `KeyHint` cao 20, min rộng 24, bo 4, đệm 6 | `Kit/Chip.swift` |
| EmptyState | vòng 48 + icon 24 (`EmptyRing`), gap 12, ghi chú max 384 | `Kit/EmptyState.swift` |
| Menu | `KitMenuCard` + `KitMenuRow` (bo 12, p6, min 176, hàng 26, tint hover). `KitMenu.pop` vẫn là NSMenu hệ thống, chưa nối card | `Kit/MenuCard.swift` |

Test: `OrreryUITests/KitOrcaMetricsTests.swift`.

## Menu popover (MAC-B6)

- `OrreryUI/Kit/MenuPopover.swift`: `.kitMenuPopover(isPresented:entries:)` mở `KitMenuCard` trong `.popover`. Chuyển sang popover: `KitMenuButton`, `MenuButton`, `MenuField`, `CardMoreButton` (board), nút menu + chip clash ở `PaneHead`, nút `...` của tab (`GroupView.moreTabId`). Giữ `KitMenu.pop` (NSMenu): chỉ `hiddenAction` `.menu` trong `accessibilityActions` của `PaneHead` (không có view để neo popover). Chuột phải vẫn `.kitContextMenu` (menu ngữ cảnh hệ thống).
- MAC-FIX-B6: popover đóng rồi mới chạy `entry.run()` (`KitMenuDeferred.run`, `DispatchQueue.main.async`). `KitMenuCard` focusable: mũi tên lên / xuống (`MenuCursor.step`, bỏ hàng disabled, vòng), Return chạy hàng đang chọn, Esc gọi `dismiss`. Hover và phím dùng chung `cursor`.
- `Size`: đã xoá hằng không còn caller (`rail`, `tabMax`, `palette`, `readable`, `promptMin`, `dialog`, `changesList`, `codeRow`, `settings`, `settingsNav`, `textArea`, `timelineLabel`, `toast`, `pageNav`, `settingsSearch`, `settingsLarge`, `treeRow`, `settingsNavWide`, `settingsContentMax`). Giữ `paletteList` (360, 2 caller, `Dim` không có giá trị tương ứng).
- Settings dùng `KitSwitch` hết (`ShortcutsDialog` là chỗ cuối còn `KitToggle`).
