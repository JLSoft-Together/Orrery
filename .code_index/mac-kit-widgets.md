# mac-kit-widgets: Kit macOS bổ sung (WP-04.10, `apps/mac/Sources/OrreryUI/Kit`)

Tên + id khớp Kit Windows (`win.md`, `e2e_id`). Nền `mac-kit.md`.

- id E2E `KitID.make(kind, name)` = `kit.<kind>.<name>` (`.kitID(kind, name, part:)`, `id:` trên `KitButton` / `KitToggle` / `KitTextField` / `Segmented`), khớp `e2e_id` của Kit win. `KitTextArea(placeholder, text:, id:, minLines:, maxLines:, onPasteImage:, onHistory:, submit:)` = NSTextView (⌘↩ gửi, dán ảnh, ↑ / ↓ lịch sử ở mép, không ghi binding khi IME đang gõ, tự cao `TextAreaMetrics`). `KitCheckbox` (off / on / mixed), `KitRadioGroup`, `KitSlider` (← → ↑ ↓ Home End, Shift x10, adjustable) trên `ToggleModel` / `SliderModel`. `KitSelect` (NSMenu, tick mục chọn), `KitCombobox` (popover + ô lọc) trên `SelectModel` (typeahead 700 ms, bỏ mục disabled). `.kitTooltip(text, keys:)` trễ 400 ms (`TooltipGate`). `SideSheet(id:, title:, busy:, close:)`. `KitTree` = NSOutlineView + `TreeModel` (← đóng / lên cha, → mở / vào con). `.kitTabReorder(id:, order:)` kéo tab + `TabMoveKeys` ⌘⇧PgUp / PgDn + action VoiceOver, `TabOrder`. `Segmented(disabled:, role:, label:, id:)` có ← → Home End (`SegmentedModel`). `KitAccordion`, `WizardSteps`, `KeyCapture` (`KeyChord`, `KeyCaptureModel`), `KitColorPicker` (HSV + hex, `HSVColor`; chưa OKLCH), `ZoomHud` (1200 ms, announcement), `ImageCompare` (slider / onion / diff). `KitQR`, `KitMarkdown`, `KitChart` + `KitSparkline` / `KitGauge` / `KitHeatmap` (mục dưới)

## Test

- `KitWidgetModelTests` (WP-04.10): id, Toggle / Slider / Select / Tooltip / Segmented / Tree / TabOrder / HSV / KeyChord / TextArea / chuỗi en + vi. `KitWidgetSnapshotTests`: `testControlsGallery`, `testColorPickerAndZoom`, `testTreeAndSideSheet` x 3 theme.

## QR, Markdown, Chart (WP-04.10 phần treo)

Hình học từ `core-vm::{qr,markdown,chart}` (`core-vm-geom.md`) qua `ffi-swift/src/kit_geom.rs` (`kit_qr_matrix`, `kit_markdown_layout`, `kit_chart_{layout,hit_index,alt_rows}`, `kit_sparkline`, `kit_gauge`, `kit_heatmap{,_size}`; DTO `QrMatrixDto`, `MdBlockDto`, `ChartSpecDto` / `ChartGeomDto`...) và `OrreryBridge/KitGeomBridge.swift`.

- `Kit/QR.swift`: `QrModel(text)` (runs ngang tối giản, `side(module:)`), `KitQR(text, name:, label:, module:)`; theme tối đảo màu như win; nhãn VoiceOver `kit.qr.label` (không đọc payload); id `kit.qr.<name>` + `.label` `.payload` `.failed`.
- `Kit/Markdown.swift`: `MarkdownModel` (blocks / plain / links / `attributed`), `KitMarkdown(src, name:)`; heading có trait header, code block đọc nguyên khối, bảng chia cột theo `weights` (`WeightedRow: Layout`); id `kit.markdown.<name>` + `.<i>.heading|code|table`. Link chỉ http / https / mailto (lọc ở core).
- `Kit/Chart.swift`: `KitChartSpec` (line / area / bar, stacked), `ChartModel` (geom, `hit`, `altRows`, `summary`), `KitChart(name:, spec:, seriesNames:, showTable:)`: hover crosshair, bảng chữ thay thế, VoiceOver value = tóm tắt; id `kit.chart.<name>` + `.plot` `.table`. `Kit/ChartSmall.swift`: `KitSparkline`, `KitGauge` (ok / warn 70 % / crit 90 %, chữ kèm màu), `KitHeatmap` (dùng `HeatCell.fill`); id `kit.{sparkline,gauge,heatmap}.<name>`, gauge `.fill`.
- Chuỗi `kit.{qr,chart,gauge,heatmap,sparkline,markdown}.*` trong `Localizable.xcstrings` (en + vi). Test `OrreryUITests/KitGeomModelTests`, snapshot `KitGeomSnapshotTests` (3 theme core).

- MAC-FIX-B2: ô nhập nằm trong khung / hairline riêng dùng `appearance: .bare` (find bar `Controls.swift`, rename inline `Monitor.swift`, `PaneOverviewView`).
