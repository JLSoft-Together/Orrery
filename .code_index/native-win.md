# native-win: Kit Windows nhóm 1 + 2 (WP-04.8, WP-04.9, `apps/win/src/ui/kit`)

Nối tiếp `win-kit.md` (token, widget cũ). Mọi widget nhóm 1 là hàm thuần (model) + view GPUI; id E2E qua `e2e_id(kind, name)` = `kit.<kind>.<name>` và `e2e_part(kind, name, part)`. Test: `tests/kit_atoms.rs`, `tests/kit_overlays.rs`, unit trong từng file.

## Audit gpui-component 0.13.0 (pin `GPUI_PIN.md`)

Kết luận chung: **không dùng widget gpui-component cho nhóm 1**, tự viết trên token Mist. Lý do:
- Dialog / Sheet / Notification / Tooltip cần entity `gpui_component::Root` làm gốc cửa sổ + `WindowExt::open_dialog` / `open_sheet` (lớp overlay riêng); app đã có `app::root::Root` tự quản overlay + `FocusStack` (core-vm), 2 lớp overlay sẽ tranh focus / Esc.
- Button (2217 dòng), Input (1943), Select (1524), Menu (2222): kéo theo `ThemeColor` / kích thước riêng của gpui-component, không có `Danger` + 4 kiểu Mist, bo góc / mật độ phải đọc `Shape` (WP-04.14) nên khó ép; Input dùng `InputState` entity riêng, đã có `TextInput` IME (S3) chạy.
- Không có id E2E ổn định (chỉ `Select::id`, `Input::id`); a11y role hầu như không có trong GPUI pin này.
- Adapter `ui/theme_component.rs` giữ nguyên để widget gpui-component cần sau này (editor WP-04.13, list / table WP-04.9) vẫn ăn token.

| # | Widget | gpui-component | Kết quả | File |
|---|---|---|---|---|
| 1 | Button | có, không khớp (trên) | tự viết xong | `kit/button.rs` (`Button`, `button_paint`, `ButtonState`) |
| 2 | Input, SearchInput | có `Input`, giữ `TextInput` | tự viết xong | `kit/input.rs` (`TextInput::search`, `named`, `set_invalid`, `set_disabled`) |
| 3 | Textarea | có `textarea.rs` (kéo `InputState`) | tự viết xong | `kit/textarea.rs` (`TextArea`, Mod+Enter = `Submit`, `TextEdit::up/down`) |
| 4 | Select, Combobox | có `Select`, `Combobox` | tự viết xong | `kit/select.rs` (`SelectModel`, `Select`) |
| 5 | Switch, Checkbox, Radio, Slider | có cả 4 | tự viết xong | `kit/toggle.rs` (`ToggleModel`, `Toggle`, `SliderModel`, `Slider`) |
| 6 | Segmented | không | tự viết xong | `kit/segmented.rs` (`SegmentedModel`, `Segmented`) |
| 7 | Tabs, TabStrip kéo | có `tab/` | tự viết xong ở WP-04.9 | `kit/tabstrip.rs` (`TabStripModel`, `TabStrip`), tab đơn `kit/tab.rs` |
| 8 | Chip, Badge | `badge`, `tag` (không 8 tone) | tự viết xong | `kit/chip.rs` (`ChipTone` 8, `chip_colors`) |
| 9 | Tooltip + phím tắt | có `Tooltip` (cần Root) | tự viết xong | `kit/tooltip.rs` (`TooltipGate` 400 ms, `tooltip()`) |
| 10 | Dialog sm/md/lg/xl/full | có (cần Root) | tự viết xong | `kit/dialog.rs` (`Dialog`, `DialogSize`, `tab_trap`) |
| 11 | Sheet cạnh phải | có (cần Root) | tự viết xong | `kit/side_sheet.rs` (`SideSheet`); `kit/sheet.rs` cũ là sheet launcher, giữ |
| 12 | Popover | có | tự viết xong | `kit/popover.rs` (`Popover`, `PopoverSide`) |
| 13 | Menu (submenu, check, radio, kbd) | có `PopupMenu` | tự viết xong | `kit/menu_model.rs` (`MenuModel`) + `kit/menu.rs` (`Menu`) |
| 14 | Command surface | có `command/` | tự viết xong ở WP-04.9 | `kit/command.rs` (`CommandModel`, `Command`) |
| 15 | Toast | có `Notification` (cần Root) | tự viết xong | `kit/toast.rs` (`ToastQueue`, `ToastHost`) |
| 16 | Banner | không | tự viết xong | `kit/banner.rs` (`Banner`, `BannerModel`) |
| 17 | Empty, Loading, Error | `empty.rs` (chỉ khung) | tự viết xong | `kit/empty.rs` (`Empty`, `EmptyKind`) |

Dùng chung: `kit/overlay.rs` (`OverlayModel`: bọc `core_vm::focus::FocusStack`, Trap cho Dialog / Sheet, Popover cho popover; Esc, scrim, click ngoài, busy, trả focus). Ví dụ gọi: `Dialog::new("quit", Icon::Info, title, body, footer).size(DialogSize::Md).focus(frame, stops).on_close(..)`.

Nhóm 2 (list ảo hoá, tree, command, tabstrip, splitter, colorpicker, keycapture, stepper, accordion, qr, imagecompare, markdown, chart): xem `native-win-lists.md`.

## Bất biến

- Ctor widget nhận `name` (không dấu cách); id = `kit.<kind>.<name>[.<part>]`; selector E2E dùng id này, không dùng text.
- Disabled / loading / busy không nhận phím và click; Esc của Dialog / Sheet bị chặn khi busy; Esc popover và Menu chỉ đóng 1 tầng.
- Dialog / Sheet Tab: `trap_tab` quay vòng giữa `stops` (cần truyền `FocusHandle` các điểm dừng); không truyền thì Tab theo mặc định GPUI.
- Toast: max 3 hiển thị (`MAX_VISIBLE`), cũ nhất vào `Exiting`; `hold` (hover) dừng đếm; `announce()` trả text 1 lần cho live region.
- Banner: Error = role `alert`, còn lại `status`. Chip: 6 tone kèm icon, `meta` / `accent` không icon (status không chỉ màu).
- Lưu ý chưa có motion (WP-04.5 phần win chưa nối): không có thumb trượt Segmented, không fade toast, spinner Loading chỉ đổi icon; `Empty::motion_full(bool)` do caller truyền, shimmer chỉ khi true.
- Chưa có: kéo chuột Slider, click ngoài cho Select trong Dialog lồng, scroll nội bộ Textarea (chỉ cửa sổ `max_lines` bám caret).

## Phản hồi theo thời gian (WP-04.16 win)

`kit/feedback.rs`: `Feedback` (từ `core_vm::feedback::{phase, shown}`: `blocks_input` từ 100 ms, `spinner` từ 1200 ms, `step_label` từ 3201 ms, `holds_width`), `Wait` (bọc `Pending` + đồng hồ `now_ms`; `begin`, `end`, `feedback`, `next_delay`), `delayed(cx, d, f)` (timer duy nhất cho feature), `follow(cx, get, next)` (vẽ lại ở mỗi mốc phase). Feature không tự đặt timer, `scripts/lint-feedback.mjs` giữ.
- `Button::feedback(fb)`: khoá click từ 100 ms (`ButtonState::Loading`), spinner từ 1200 ms (nút không icon thì spinner thay chữ), giữ bề rộng `button::idle_width` (padding + border + icon + chữ đo bằng `text_width`).
- `Dialog::feedback(fb, step)`: busy (chặn Esc / scrim) + spinner ở chân, nhãn bước từ 3201 ms. `VirtualList::feedback(fb)`: bỏ click / phím, mờ 0.7, spinner góc phải.
- Ngoại lệ `scripts/lint-feedback.allow`: `features/rail/peek.rs` (hover delay, không phải chờ việc).

## Liên kết

Plan `.planning/native-ui/SPEC-04-design-system.md` mục 5; report `.planning/native-ui/wp/WP-04.8-report.md`, `WP-04.9-report.md`; token `win-kit.md`; focus `core-vm/src/focus.rs`.
