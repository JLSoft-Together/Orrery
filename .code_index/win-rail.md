# win-rail: gộp / tách tab, menu hàng, kéo thả trên rail (`apps/win`, WIN-RAIL15)

Rail và board: `win-monitor.md`. Layout nhóm (cột, strip tab): `features/workspace/layout.rs`.

| File | Vai trò |
|---|---|
| `apps/win/src/features/workspace/regroup.rs::Layout::merge_sessions` | Gộp nhiều session vào một nhóm; cùng bộ có `split_sessions`, `detach_session`, `split_beside` (chỉ shell), `move_session`, `session_peers` |
| `apps/win/src/features/workspace/regroup.rs::WorkspaceView::merge_sessions` | Bọc `Layout` và gọi `after_change` để focus theo tab vừa chuyển |
| `apps/win/src/features/workspace/layout.rs::Layout::drop_to_new_group` | Thả ra nhóm mới (có sẵn) |
| `apps/win/src/features/rail/shape.rs::RailShape` | Hình layout cho rail: `is_open`, `can_split_more` |
| `apps/win/src/features/rail/shape.rs::Gate` | On, hoặc Off kèm lý do (khoá `WHY_*`) |
| `apps/win/src/features/rail/shape.rs::RegroupOp` | Thao tác gộp / tách / chuyển gửi xuống workspace |
| `apps/win/src/features/rail/menu.rs::menu_items` | Menu hàng đủ mục; mục không đích có `Gate` Off kèm lý do |
| `apps/win/src/features/rail/menu_ui.rs` | Phần render menu của `RailView` (mục disabled hiện lý do) |
| `apps/win/src/features/rail/dnd.rs::aim` | Quyết định đích thả: Reorder, Merge, Detach, Blocked(lý do), Idle |
| `apps/win/src/features/rail/dnd.rs::vm_dup` | Id có ở hai máy: bị chặn |
| `apps/win/src/features/rail/dnd.rs::drop_target` | Gắn đích thả lên từng hàng |
| `apps/win/src/app/root_ops.rs::Root::regroup` | Nối thao tác gộp / tách vào workspace |
| `apps/win/src/app/root_ops.rs::Root::drop_project_on_canvas` | Thả đầu project lên canvas: mở project |
| `apps/win/src/features/rail/geom.rs::RailGeom` | Chiều cao + vị trí từng loại hàng, `range` (hàng đang thấy), `reveal`; `card_group`, `subtree` |
| `apps/win/src/features/rail/list.rs` | Danh sách ảo tự tính vị trí (thay `uniform_list`), thẻ đang mở, chuyển động mở nhánh, thanh cuộn |
| `apps/win/src/features/rail/beat.rs::Beat` | Nhịp quay chung 12 bước / giây; dừng khi không thấy hàng đang chạy, ẩn, mất focus 30s, giảm chuyển động |
| `apps/win/src/features/rail/mark.rs::status_mark` | Icon trạng thái theo Orca, tương phản min 3.0 |
| `apps/win/src/features/rail/head.rs` | Mục nav, đầu nhóm, ô lọc, chân rail |
| `apps/win/src/features/rail/render.rs::session_row` | Session ngoài: nhãn `adopt.tag` + nút `RailEvent::Adopt` (hover / đang chờ), menu `MenuItem::OpenInOrrery`; Root xử lý ở `apps/win/src/app/root_adopt.rs`, model `apps/win/src/vm/adopt.rs` |

Test: `tests/rail_orca4.rs` (bounds thật), `tests/rail_orca4_motion.rs`.

## Bất biến

- Thêm loại hàng thì khai chiều cao trong `geom.rs::measure`; hàng vẽ ra phải cao đúng số đó, không thì cuộn và kéo thả lệch.
- Gộp, tách, chuyển chỉ dùng `move_tab`, `drop_to_new_group`, `drop_session`, giữ `TabId`. Shell và scrollback không bị tạo lại. Không gọi close, trừ "Đóng" qua hộp xác nhận.
- Khác project hoặc khác máy: chặn có nhãn. Hàng máy khác disabled "Máy khác".
- Id trùng giữa hai máy bị chặn ở mọi thao tác.
- Thả hàng ghim lên hàng ghim là đổi thứ tự ghim. Thả hàng chưa ghim lên hàng ghim là gộp.
- Đủ 4 nhóm thì tách bị chặn kèm lý do.
- Share mode: mọi tên trên rail qua `vm/share::name` (hàng, tooltip, peek, ghost kéo, tiêu đề menu, "chuyển tới nhóm"); Đổi tên / Ghi chú bị khoá (`WHY_SHARE`, `start_edit` trả sớm, ô đang sửa bị ẩn) vì ô nhập hiện title thật. Header pane: `workspace/pane.rs::tab_info` che mọi tab session còn terminal, cả khi Stale; `chat.rs` bubble đầu và popover clash cũng che. Mac chỉ mask secret / email trong peek, win che cả tên.
- Share mode ngoài rail: che lúc vẽ bằng `share::name` (palette mục Sessions / Projects, orbit, history, resources, launch switcher / agent / resume, banner, toast win, inbox, tray, queue, đích comment); nhãn trả lời qua `share::choice` (chỉ giữ Yes / No / Allow / Deny / Cancel). Tìm kiếm / sắp xếp vẫn trên tên thật; Orbit khoá rename / note. Bảng kiểm `tests/s1_share_table.rs` ghi mọi chuỗi được layout (`build_with_text_system`); thêm bề mặt mới thì thêm 1 dòng.
- W9: nhãn tab shell `vm/launch.rs::shell_label`: Windows luôn `powershell` (pane luôn chạy powershell.exe, không đọc `SHELL`), nơi khác lấy tên cuối của `SHELL`; test `tests/shell_w9.rs`.
- K1 (23/12): `rows.rs::external_parts` - hover / đang gọi thì nút "Mở trong Orrery" thay tag "Ngoài Orrery" và ẩn cột tuổi, tên giữ chỗ. Session chưa có transcript: `adopt` `fresh` (`host-core/src/adopt/real.rs::fresh_of`, kiểm lại trước `open`), win `vm/adopt.rs` `launch()` bỏ `resume`, `root_adopt.rs` gọi `workspace.launch` thẳng + thêm `adopt.fresh` vào hộp xác nhận; Telegram `fresh_note`.

Menu (5.0.1): `features/rail/row_menu.rs` cho PC / project / nhánh, `menu_ui.rs` cho session; đóng khi bấm ra ngoài qua `menu_column` (`on_mouse_down_out`). Nút "+" và `RailEvent::Folder` xử lý ở `app/root_folder.rs`. Test: `tests/rail_context_menu.rs`.

## Đóng hết pane thì project rời rail (30/12)
- Core giữ session đã kết thúc 120 phút (`stale_ttl_ms`) nên rail vẫn hiện project sau khi đóng pane. `features/workspace/leave.rs::mark_leaving` (gọi trong `remember`, tức mọi đường đóng tab) ghi session chạy trong tab + session đã kết thúc cùng project vào `leaving`; `sweep_left_projects` (sau mỗi lần đóng, mỗi lần `VmModel` đổi) `dismiss` chúng khi đã kết thúc và project không còn tab nào (kể cả tab Files / Changes / Log).
- Session còn sống (vd agent chạy ngoài Orrery) không bị bỏ, project vẫn hiện. Test `tests/pane_hosted_session.rs`.
