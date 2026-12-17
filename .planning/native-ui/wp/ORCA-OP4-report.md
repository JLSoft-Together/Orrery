# ORCA-OP4: report

Trạng thái: PARTIAL. Code xong phần chính, còn các mục CHƯA ở dưới. CHƯA NHÌN ảnh.

## Đã đổi (`apps/win/src/features/rail/`)
| Phần | Kết quả | File |
|---|---|---|
| Rộng | Bản đầy đủ 280 (trước 264). Bản gọn 208 và bản icon 48 giữ nguyên | `view.rs` |
| Chiều cao hàng | Máy 32, project 28, session và agent 24, hàng icon 28 | `geom.rs` |
| Thẻ worktree | Bo 10. Đang mở: 1 dòng, cao 33. Đang gập: 2 dòng, cao 54, dòng 2 là chữ trạng thái gấp nhất + số session | `render.rs`, `rows.rs::rollup` |
| Thẻ đang mở | Nền chọn phủ cả thẻ và các session bên trong | `list.rs::active_card` |
| Ảo hoá | `uniform_list` không cho hàng cao thấp khác nhau, nên thay bằng danh sách tự tính vị trí, chỉ dựng hàng đang thấy | `list.rs`, `geom.rs` |
| Icon trạng thái | Vòng cung quay, bong bóng hỏi, dấu tick, vòng rỗng | `mark.rs`, `assets/icons/question.svg` |
| Nhịp quay | 1 nhịp chung 12 bước / giây. Dừng khi không có hàng đang chạy trên màn, cửa sổ ẩn, mất focus 30s, rail không được vẽ, giảm chuyển động | `beat.rs` |
| Đầu và chân | Mục nav 32, đầu nhóm 32, ô lọc có khung 28, chân có viền trên | `head.rs` |
| Menu chuột phải | Icon 15, mục xoá dùng `menu_item_danger` | `menu_ui.rs`, `project.rs` |
| Tooltip | Trễ 600ms, mang tên đầy đủ + trạng thái; nhãn a11y cùng nội dung | `render.rs` |

- Thụt lề vẫn 10. Mũi tên gập chuyển sang phải; đang mở thì chỉ hiện khi rê chuột.
- Session "Cần bạn" và "Lỗi" ghi chữ trạng thái ở cuối hàng (bản đầy đủ), thay chỗ tuổi và model.
- i18n: `rail.projects` đổi từ chữ hoa sang "Projects" / "Project". Không thêm khoá mới.

## CHƯA
1. Kéo đổi độ rộng 220..500: cần lưu vào `vm/prefs.rs`, ngoài vùng. Hằng số đã có ở `SideTree`.
2. Thanh cuộn chỉ để nhìn, chưa kéo được bằng chuột.
3. Chuyển động lúc gập nhánh; mới có lúc mở (180ms).
4. Phím trái / phải để gập và mở: trước đây cũng không có.
5. Ô đổi tên vẫn chữ 14 trong hàng chữ 11, vì `TextInput` không khung cố định cỡ chữ.

## Test
| Lượt | Kết quả |
|---|---|
| Bản cuối: `--lib` không lọc | 1089 đạt, 0 đỏ |
| Bản cuối: `rail_orca4` 10, `rail_orca4_motion` 8, `rail_p47` 8, `rail_win15` 7, `arch` 5, `kit_orca` 10, `kit_orca_layers` 7, `fix_1216` 5, `fix_1218` 3, `perf_orbit` 3 | 66 đạt, 0 đỏ |
| Ngay trước lần sửa cuối (gom màu dấu vào `Inks`): 41 bộ, gồm `ui_*`, `board_*`, `inbox_*`, `launch_p510*`, `palette_win`, `fix_1217` | 1376 đạt, 0 đỏ. KHÔNG chạy lại các bộ này sau lần sửa cuối |
| clippy `--all-targets -D warnings` | sạch |
| `native-arch-check` | 1 vi phạm có từ trước (`generated.rs`, file sinh) |

Lượt đầu có 2 test đỏ thật, đã sửa code: bong bóng hỏi ở `neutral-light` chỉ 2.82 (nay tối thiểu 3.0), và tên selector `rail.group` trùng tiền tố khoá i18n (đổi thành `rail-tree.*`, không thêm khoá vì đó không phải chữ trên màn).

Chạy đỏ trước: `rail_orca4` trên code cũ, 7 đỏ / 2 đạt (rộng 264, hàng worktree 28, thụt đầu hàng project 22...). Một phần đỏ vì code cũ chưa có tên selector, không phải vì số đo. Bộ `rail_orca4_motion` viết sau code nên KHÔNG có lượt đỏ trước.

### Test cũ bị sửa (không nới ngưỡng nào)
| Test | Đổi | Vì sao |
|---|---|---|
| `keys::peek_anchor_follows_scroll...` | Đưa vào vị trí hàng thay cho số thứ tự; mọi số mong đợi giữ nguyên | Hàng không còn cao bằng nhau |
| `dnd::worktree_rows_find...` | Thêm trường `status` vào dữ liệu mẫu | `RowKind::Worktree` có trường mới |

## Tốc độ (bản debug, chạy xen kẽ trước / sau)
| Đo `board_and_rail_modes_30x6` | Trước, trung vị (nhỏ nhất, lớn nhất) | Sau |
|---|---|---|
| Bản cuối, 24 lượt | 42.1ms (40.3, 57.4) | 42.5ms (41.0, 49.7) |
| Bản giữa chừng, 16 lượt | 44.3ms (41.9, 54.9) | 43.2ms (40.0, 59.4) |

Bản cuối cao hơn 0.4ms (1%), nhỏ hơn mức dao động của chính bản cũ giữa các đợt đo (40.4 đến 44.4ms): chưa kết luận được là chậm hơn hay nhanh hơn. Riêng phần vẽ rail đo ở bản giữa chừng: 1.73ms trước, 1.69ms sau. Còn cách ngưỡng 60ms khoảng 17ms.

Khi quay, rail báo vẽ lại đúng 12 lần / giây với mọi số hàng đang chạy.

## Lệch Orca còn lại
- Dấu trạng thái giữ tối thiểu 3.0 và chữ 4.5 trên hàng chọn. `neutral-light` vì vậy đậm hơn Orca: bong bóng hỏi (Orca 2.82), chữ tuổi (Orca 4.30). Tick không mờ 75%.
- Lỗi giữ hình tròn có X; "Cũ" giữ vòng nét đứt màu xám. Không có tick xanh "chưa đọc" vì dữ liệu không có trạng thái đó.
- Thụt lề 10 thay 18 (chủ nhân chốt).
- Thẻ mở chỉ 1 dòng: session ngay dưới đã ghi trạng thái, 2 dòng sẽ thừa và tốn chỗ.
- Đầu rail có thêm bộ lọc, "Cần bạn", Quỹ đạo: Orca không có.

## Ngoài phạm vi
- `vm/status.rs`: đổi icon `Waiting` sang `Icon::Question` để board, Inbox, tab cùng hình; hiện chỉ rail dùng bong bóng, nơi khác vẫn đồng hồ.
- `ui/kit`: nên mở `own_radius` và cho `spinner_arc` nhận bước quay từ ngoài; rail đang có bản riêng của 2 thứ này.
- `Size::RAIL` trong `ui/tokens.rs` còn 264, chỉ `kit::sidebar` dùng.
- `app/root.rs` (OP3): mỗi nhịp vẽ lại cả cửa sổ; gắn `.cached()` cho các vùng khác sẽ bớt việc.
- Hàng "Tasks" và nút trợ giúp vốn không có hành động khi bấm.

## Ảnh: CHƯA NHÌN
`.jin/shots-op4/`: 10 ảnh, 5 cảnh (`rail`, `win-rail-filter`, `win-rail-nomatch`, `win-rail-project-menu`, `shell-workspace`), 2 theme neutral, tiếng Việt, rộng 1280. Chụp trước lần sửa cuối, lần đó không đổi màu hay bố cục. Dùng bản sao tạm của `scene_shots.rs`, đã xoá.

## Đề xuất index (`win-rail.md`)
`geom.rs::RailGeom` (vị trí và chiều cao hàng), `list.rs` (danh sách ảo, thẻ đang mở, mở nhánh), `beat.rs` (nhịp quay chung), `mark.rs` (icon trạng thái), `head.rs` (đầu, chân, lọc rỗng); test `rail_orca4*.rs`. Bất biến: thêm loại hàng thì khai chiều cao trong `geom.rs::measure`.

## Commit message
feat(win): Orca-style sidebar tree with per-kind row heights, worktree cards, a shared 12 Hz working mark and full-name tooltips
