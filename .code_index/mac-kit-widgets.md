# mac-kit-widgets: Kit macOS bổ sung (WP-04.10, `apps/mac/Sources/OrreryUI/Kit`)

Tên + id khớp Kit Windows (`win.md`, `e2e_id`). Nền `mac-kit.md`.

- id E2E `KitID.make(kind, name)` = `kit.<kind>.<name>` (`.kitID(kind, name, part:)`, `id:` trên `KitButton` / `KitToggle` / `KitTextField` / `Segmented`), khớp `e2e_id` của Kit win. `KitTextArea(placeholder, text:, id:, minLines:, maxLines:, onPasteImage:, onHistory:, submit:)` = NSTextView (⌘↩ gửi, dán ảnh, ↑ / ↓ lịch sử ở mép, không ghi binding khi IME đang gõ, tự cao `TextAreaMetrics`). `KitCheckbox` (off / on / mixed), `KitRadioGroup`, `KitSlider` (← → ↑ ↓ Home End, Shift x10, adjustable) trên `ToggleModel` / `SliderModel`. `KitSelect` (NSMenu, tick mục chọn), `KitCombobox` (popover + ô lọc) trên `SelectModel` (typeahead 700 ms, bỏ mục disabled). `.kitTooltip(text, keys:)` trễ 400 ms (`TooltipGate`). `SideSheet(id:, title:, busy:, close:)`. `KitTree` = NSOutlineView + `TreeModel` (← đóng / lên cha, → mở / vào con). `.kitTabReorder(id:, order:)` kéo tab + `TabMoveKeys` ⌘⇧PgUp / PgDn + action VoiceOver, `TabOrder`. `Segmented(disabled:, role:, label:, id:)` có ← → Home End (`SegmentedModel`). `KitAccordion`, `WizardSteps`, `KeyCapture` (`KeyChord`, `KeyCaptureModel`), `KitColorPicker` (HSV + hex, `HSVColor`; chưa OKLCH), `ZoomHud` (1200 ms, announcement), `ImageCompare` (slider / onion / diff). Chưa có: QR, Markdown, Chart (chờ `core-vm::{qr,markdown,chart}` qua FFI)

## Test

- `KitWidgetModelTests` (WP-04.10): id, Toggle / Slider / Select / Tooltip / Segmented / Tree / TabOrder / HSV / KeyChord / TextArea / chuỗi en + vi. `KitWidgetSnapshotTests`: `testControlsGallery`, `testColorPickerAndZoom`, `testTreeAndSideSheet` x 3 theme.
