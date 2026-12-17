# ORCA-OP2: report

Trạng thái: PARTIAL. Code xong mọi nhóm, còn 5 mục CHƯA ở dưới. CHƯA NHÌN ảnh.

## Đã đổi (`apps/win/src/ui/kit/`)
| Nhóm | Kết quả | API mới |
|---|---|---|
| Nút | 36 / 32 / 28 / 24. Mặc định 32 cho nút chữ, 24 cho nút icon. Vòng focus 3px, disabled mờ 50% | `ButtonSize`, `Button::size`, `button_sized`, `icon_button_sized` |
| Menu | Hàng 26, đệm 6, góc 12, rộng min 176, phím tắt là chữ mờ. Menu dài cuộn trong cửa sổ | `menu_item_danger`, `menu_rule` |
| Dialog | 420 / 480 / 520 / 680, đệm 20, bỏ vạch, nút X khi có `on_close`, thân cuộn, vào mờ dần | `dialog_sized`, `field_error` |
| Sheet bên | Max 560, trượt vào | không |
| Tooltip | Nền `ink`, chữ `canvas`, trễ 600ms | không |
| Toast | 416, nút 32, X tròn 24 ở góc trái trên | `toast_frame`, `toast_close` |
| Switch, checkbox, radio | 36x20, gọn 24x14, 16, 16 | `switch_compact`, `Toggle::compact`, `switch_mark`, `check_mark`, `radio_mark` |
| Badge, phím tắt, segmented | Badge 22, tag 16, phím 20 (rộng min 24), segmented 28 / 24 | `kbd_compact`, `segment_ink` |
| Trống, tải, lỗi | Vòng 48 icon 24, spinner vòng cung 12 bước | `spinner_arc` |
| Ô nhập, select, textarea | 36 / 32 / 28, textarea min 64. Giữ Ctrl+A | `FieldSize`, `TextInput::framed`, `Select::sized` |

- Mặc định nút 32: trong mã Orca `sm` (32) xuất hiện 957 lần, `xs` 815, `toolbar` 36; nút trong dialog và toast của SPEC-12b cũng là 32.
- Số đo áp cho mọi theme. Góc, bóng, màu riêng của Orca chỉ áp cho `neutral-*`; theme cũ giữ góc và bóng của nó.
- `vm/status.rs`: icon `Done` đổi sang dấu tick.
- Ngoài vùng, main đã đồng ý: `mod.rs` chỉ sửa export; `timeline.rs` bỏ đệm đè và cho menu dài cuộn.

## CHƯA
1. Dialog phóng từ 95%: GPUI 0.3.16 không scale được div, hiện chỉ mờ dần.
2. Mũi tên tooltip: GPUI đặt tooltip theo con trỏ, kit không biết nó nằm phía nào.
3. Icon "chờ người dùng" dạng bong bóng dấu hỏi: cần thêm SVG vào `assets/icons` và `ui/icons.rs` (ngoài vùng). Hiện vẫn là đồng hồ.
4. Icon trạng thái đang chạy vẫn đứng yên: `status_icon` trả `Svg`. `spinner_arc` đã có sẵn, nhưng mỗi vòng quay làm cửa sổ vẽ lại liên tục, OP4 cần cân nhắc khi có nhiều hàng.
5. Sheet và dialog chưa có chuyển động lúc đóng (cần giữ view sống thêm).

## Test
| Lượt | Kết quả |
|---|---|
| `--lib` đủ, không lọc | 1078 đạt, 0 đỏ |
| `kit_orca` 10, `kit_orca_layers` 7, `kit_atoms` 14, `kit_lists` 9, `kit_overlays` 12 | 52 đạt |
| `fix_1216` 5, `fix_1218` 3, `window_look` 7, `orca_theme` 7, `arch` 5, `motion_wiring` 4 | 31 đạt |
| Chạy thêm: `ui_flows`, `ui_round3..10`, `ui_toasts`, `launch_*`, `palette_win`, `rail_win15`, `find_win6`, `chrome`, `theme_shape`, `settings_access9`, `update_ui`, `gitlog_refs`, `diff_select` | đạt hết, 1 test vốn `ignored` |
| clippy `--all-targets -D warnings` | sạch |
| `cargo check --features e2e --lib` | đạt |
| `native-arch-check` | 1 vi phạm có từ trước: `ui-base` `generated.rs` dài quá 400 dòng (file sinh) |

Chạy ngược trước khi sửa: 4 test số đo, rồi 6 test lớp nổi, đều đỏ. Nhóm ô nhập KHÔNG có lượt đỏ chạy riêng (test dùng API mới nên chỉ compile lỗi với code cũ). Test tương phản bắt được 1 lỗi thật: chữ ô segmented chưa chọn ở theme `dark` chỉ 4.01, đã sửa bằng `segment_ink`.

### Test cũ bị sửa
| Test | Đổi | Vì sao |
|---|---|---|
| `button::every_kind_and_state...` | disabled: từ nền `fill` + chữ `ink_faint` sang cùng màu, mờ 0.5 | Orca disabled = opacity .5 |
| `button::idle_width...` | thêm tham số cỡ; có icon thì đệm 10, icon 16 | số đo cỡ 32 |
| `tooltip::hover_needs_400ms` | thành 600ms | trễ của Orca |

## Nơi có thể tràn hoặc bị cắt
Nút chữ giờ cao 32, chữ 14 (trước 28, chữ 12). Đường dẫn từ `apps/win/src/`.

| Nơi | Vấn đề | Gói |
|---|---|---|
| `features/changes/render_diff.rs:19` | Hàng hunk cao 18 chứa nút 32: CHẮC CHẮN tràn (trước đã tràn với 28) | OP6, dùng `Xs` hoặc nâng hàng |
| `features/changes/render_diff.rs:70` | Thanh file 28 chứa 2 nút 32 | OP6, dùng `Xs` |
| `features/orbit/board_done.rs:52` | Hàng danh sách 28 chứa nút 32 | OP9, dùng `Xs` |
| `features/history/view.rs:105` | Hàng bảng min 32, nút vừa khít | OP9, dùng `Xs` |
| `features/rail/render.rs:173` | Segmented 28 trong hàng 28 | OP4, vừa khít |
| Header pane 24 (`changes/render.rs:115`, `files/render.rs:141`, `workspace/agent_bar.rs`) | Nút icon 24, trừ viền dưới còn 23 | OP5, OP6, OP7, đang vừa khít |
| `features/workspace/render.rs:50` | Nút đóng tab 24 trong tab 26, Orca là 16 | OP5, dùng `shell::Tabs::CLOSE` |
| `features/agent/queue.rs:122` | 4 nút icon 24 trên một hàng, chữ còn ít chỗ hơn 24px | OP5 |
| `features/launch/*`, `app/banners.rs` | `dialog()` hẹp từ 640 còn 520; hàng agent + model nằm cạnh nhau là chật nhất | OP8, có thể dùng `dialog_sized(Xl)` |
| `features/changes/render_flow.rs`, `features/launch/layouts_view.rs` | Hàng nhiều nút rộng hơn, sẽ xuống dòng | OP6, OP8 |
| `empty_state` trong khung thấp | Vòng 48 làm khối cao thêm khoảng 30 | mọi gói |
| `agent/{queue,plan}.rs`, `devtools`, `resources` | Vẫn tự đặt rộng 760 / 520 qua `Size::MODAL_*`, Orca max 680 | OP5, OP9 |

## Cho OP3..OP9
- `app/toasts.rs` tự vẽ thẻ 360, không dùng `ToastHost`: OP3 chuyển sang `toast_frame` + `toast_close`, rộng `parts::Toast::W`. Chừa 10px góc trái trên cho nút X.
- `field_box` không biết ô bên trong đang focus nên không có vòng focus. Thay `field_box(...).child(input)` bằng `TextInput::framed(FieldSize::Lg)`.
- `modal_head` nhận icon nhưng không vẽ nữa. `dialog` chỉ vẽ icon khi là lỗi, chờ hoặc thông tin.
- `dialog()` không còn chữ "Esc" và không có X vì không có hàm đóng; màn nào thiếu nút Huỷ thì chuyển sang `Dialog`.
- Menu: dùng `menu_rule` thay `rule().my(...)`, `menu_item_danger` cho hàng xoá. Icon trong menu vẫn 14, Orca 15: đặt `.size(parts::Menu::ICON)`.
- Tooltip gắn vào `div` tự vẽ vẫn trễ 500ms của GPUI: thêm `.tooltip_show_delay(parts::Tip::DELAY)`.
- Select mặc định 36; trang Settings dùng `.sized(FieldSize::Sm)`.
- Tab tới ô nằm ngoài phần đang thấy của dialog dài: focus đúng nhưng thân chưa tự cuộn theo.

## Hằng số thiếu (main thêm nếu muốn)
Icon 12 của nút `xs` và badge (đang mượn `Space::XL`), đệm nút khi có icon 12 / 10 / 8 / 6, khoảng cách icon 6 / 4, viền checkbox tắt 0.6, vạch phím tắt 0.8 và nền 0.7.

## Lệch Orca có chủ ý
- Viền checkbox và radio lúc tắt dùng `ink_muted` 60% ở cả bản light: `#e5e5e5` của Orca gần như không thấy.
- Menu và dialog nền đặc, không trong suốt, vì không dùng blur.
- Icon lỗi giữ hình tròn có dấu X thay chấm đỏ, để không chỉ phân biệt bằng màu.
- Dialog và sheet dùng token motion 220 / 320ms thay 200 / 300 (lệch dưới 40ms, theo SPEC-12 #35).

## Ảnh: CHƯA NHÌN
`.jin/shots-op2/`: 24 ảnh, 12 cảnh, 2 theme neutral, tiếng Việt, rộng 1280. Chụp bằng bản sao tạm của `scene_shots.rs`, đã xoá.

## Đề xuất index
`win-kit.md`: nút 4 cỡ `ButtonSize` (mặc định 32, icon 24), `FieldSize`, `dialog_sized`, `menu_item` tách khỏi `list_row`, `toast_frame`, `spinner_arc`, `native_look` / `own_radius` trong `surface.rs`; test `kit_orca*.rs`.

## Commit message
feat(win): Orca-sized kit, four button sizes, 26px menu rows, scrolling dialogs, framed fields, inverted tooltips and arc spinner
