# native-win-lists: Kit Windows nhóm 2 (WP-04.9, `apps/win/src/ui/kit`)

Nối tiếp `native-win.md`. Cùng kiểu nhóm 1: model thuần (test không cần cửa sổ) + `RenderOnce`; id `kit.<kind>.<name>[.<part>]`. Test: `tests/kit_lists.rs` (9 `#[gpui::test]`), unit trong từng file. Hình học thuần ở `core-vm::{qr,markdown,chart}` (xem `core-vm.md`). gpui-component không dùng (không có tree / markdown / chart; list / table kéo `InputState` + `Root`), mọi widget tự viết.

| # | Widget | File | Ghi chú |
|---|---|---|---|
| 18 | ListRow + List ảo hoá | `list.rs` (`ListModel`, `VirtualList`), `list_row.rs` cũ | `ListModel`: `visible_range(overscan)`, `reveal`, `key(ListKey)`, `click(Pick{shift,toggle})`, typeahead 700 ms. `VirtualList` = `uniform_list` + hàng bọc `list_row`; `reveal(handle, ix)` = `scroll_to_item(Nearest)` |
| 19 | Tree ảo hoá | `tree.rs` (`TreeModel`, `Tree`) | node phẳng pre-order (`depth`, `branch`), `visible` dựng lại O(N); → mở / xuống con, ← đóng / lên cha, Enter, `reveal_key` |
| 14 | Command | `command.rs` (`CommandModel`, `Command`) | tiền tố `> @ # :` qua `parse_prefix`, `fuzzy_score`, nhóm có header (mũi tên nhảy qua header), Tab / Shift+Tab đổi scope (viết lại tiền tố), Enter chạy, Esc / scrim đóng |
| 7 | TabStrip | `tabstrip.rs` | active, attention, kéo (`DraggedTab`), `overflow(avail, tab_w)`, ← → Home End, Mod+1..9 (9 = cuối), Mod+Shift+PgUp / PgDn = `wsMoveTab`, nút đóng |
| 21 | Splitter | `splitter.rs` | min / max từng pane, kéo, đúp click = default, ← → (↑ ↓ khi dọc) 16 px (Shift 64), `value_now()` % |
| 23 | ColorPicker | `colorpicker.rs` | HSV pad 24x16 + dải hue 36 ô vẽ `canvas()`, hex, OKLCH, `contrast_with` / `meets` (AA 4.5) trên `ui_base::theme::color` |
| 24 | KeyCapture | `keycapture.rs` | `feed(KeyInput)` -> Captured / Conflict / Blocked(`ReservedReason`) qua `core_vm::shortcuts::reserved_reason`, Esc huỷ |
| 25 | Stepper | `stepper.rs` | Done / Current / Todo / Error, chỉ nhảy tới bước đã đạt |
| 26 | Accordion | `accordion.rs` | single / multi, ↑ ↓ Home End Enter / Space |
| 27 | QR | `qr.rs` (`qr`, `qr_named`) | `core_vm::qr::matrix`, vẽ theo run ngang trong 1 `canvas()`, quiet zone 2 ô, nhãn + chuỗi chữ |
| 28 | ImageCompare | `imagecompare.rs` | Slider / Onion / Diff (`diff_blocks` trên RGBA, khối 16 px, ngưỡng 16), ← → Home End, `m` đổi chế độ |
| 29 | Markdown | `markdown.rs` | `core_vm::markdown::layout` -> `StyledText` + `InteractiveText` (link `cx.open_url`), bảng theo `weights` |
| 30 | Chart | `chart.rs`, `chart_small.rs` | `Chart` (line / area / bar, stacked, hover, bảng chữ thay thế), `Sparkline`, `Gauge` (70 / 90 %), `Heatmap` (5 mức) |

List 100k dòng: `ListModel` 2000 bước cuộn + phím vài chục us / bước; `#[gpui::test]` dựng 36 hàng cho khung đầu (2,5 ms), PageDown + khung 137 us, nhảy cuối 152 us. Số đo chi tiết ở `.planning/native-ui/wp/WP-04.9-report.md`.

