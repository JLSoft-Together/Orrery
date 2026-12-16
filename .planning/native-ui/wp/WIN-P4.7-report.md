# WIN-P4.7 report: Win rail danh sách, hàng, menu, chọn, kéo

Trạng thái: PARTIAL (code + test xong, chưa nhìn, clippy chưa chạy được, Gộp / Tách / split / thả tab / thả canvas chờ P5).

Rail Win là cây O1 (P4.18) có sẵn từ WIN-SKELETON / round 5-7, nên gói này chỉ lấp phần thiếu. Nhóm theo status (RAIL-006) và nhóm Tools (RAIL-012) bỏ theo O1, như mac.

## Bảng RAIL-*

| Dòng | Trước | Sau |
|---|---|---|
| RAIL-004 lọc chữ | thiếu (chỉ có lọc status) | CÓ: `filter.rs`, ô `rail-filter`, Ctrl+F, debounce 80 ms, bỏ dấu, mọi token khớp title / project / branch, giữ tổ tiên, Esc xoá rồi trả focus, Down / Enter vào list, đang lọc thì bỏ fold |
| RAIL-005 không khớp | thiếu | CÓ: chữ "không khớp" + nút mở palette; rail rỗng giữ empty state cũ |
| RAIL-008 đầu project | fold có, menu / nút thiếu | CÓ: nút "..." hiện khi hover, chuột phải |
| RAIL-009, 010 hàng, chip | có | giữ nguyên (status icon, agent, model tag, age, ghim, snooze, note) |
| RAIL-013 bấm hàng | có | giữ |
| RAIL-014 chọn nhiều | Ctrl / Shift click, Shift+mũi tên, Esc | thêm Home / End (Shift mở rộng tới đầu / cuối) |
| RAIL-015 menu chọn nhiều | Ghim, Bỏ ghim, Đóng, Bỏ chọn | giữ; Gộp / Tách tab CHỜ P5 (cần model workspace) |
| RAIL-016 menu hàng | Mở, Đổi tên, Ghi chú, Ghim, Snooze, Thay đổi, Orbit, Đóng | thêm Copy đường dẫn thư mục, Mở trong Explorer (local); phím Menu / Shift+F10, F2; focus về rail sau đổi tên. Split, fork, compact, Telegram: P5 đến P8 |
| RAIL-017 menu project | thiếu | CÓ: Mở project, Lên, Xuống, Thu gọn / Mở rộng, Copy path, Mở trong Explorer (local). Tab mới / Run / Tools / Layouts: P5+ |
| RAIL-018 mức thông báo | không (Q4-4) | không làm |
| RAIL-019 kéo project | chỉ Alt+mũi tên | CÓ: kéo đầu project (`DraggedProject`), vạch focus theo hướng, chỉ cùng machine, lưu `prefs.project_order` max 200 (giữ sau restart nhờ prefs sẵn có) |
| RAIL-020 kéo hàng | thả lên hàng ghim, thả workspace (round 7) | giữ; thả lên tab / tách / chặn project khác: P5 |
| RAIL-021 thả ra canvas | chờ P5 | chờ P5 |
| Phím: roving, F2, Home / End, mũi tên | mũi tên, i, Enter, Alt | thêm Home / End, F2, Menu, Shift+F10, Ctrl+F |

## Đã đổi

- Mới: `apps/win/src/features/rail/filter.rs`, `project.rs`, `tests/rail_p47.rs`.
- Sửa: `rail/{view,keys,menu,render,rows,mod}.rs` (`RowKind::Project` mang machine / path / local; `on_key` chuyển sang `keys.rs`; `nav` nhận `window`; `RailEvent::OpenProject`; `MenuFacts.has_cwd`).
- `apps/win/src/app/root.rs`: +1 dòng xử lý `RailEvent::OpenProject` (gọi `open_project` có sẵn).
- i18n en + vi, 14 key mới: `rail.filter.{hint,none,noneStatus,palette}`, `rail.project.{open,moveUp,moveDown,fold,unfold,copyPath,reveal,more}`, `rail.menu.{copyCwd,reveal}`.
- Không comment trong code; mọi file rail < 320 dòng.

## Edge case

- Rail rỗng: empty state cũ; shimmer khi chờ dữ liệu đầu.
- 500 session: lọc 1 lượt (test `five_hundred_sessions_filter_in_one_pass`, < 200 ms), list vẫn `uniform_list`.
- Kéo hủy giữa chừng: chỉ ghi order khi `on_drop`; drop lên chính nó, khác machine, key lạ trả false, không đổi gì (test).
- Chọn nhiều + menu: menu bulk giữ; mở menu hàng bằng phím tự bỏ peek.
- Máy offline khi lọc: mở sẵn để thấy hit.

## Test

- `cargo test --locked -j 8 rail`: 16 unit (4 filter, 3 project, rows, keys, menu) + 6 gpui test `rail_p47` xanh (Home / End, Ctrl+F, Esc, drop project, menu project, F2 / Menu).
- `cargo test --locked -j 8 --no-fail-fast`: 692 unit xanh; 3 target đỏ KHÔNG do gói này: `arch` (`features/changes/model.rs` > 400 dòng, của agent DiffView), `ui_round3::file_link_opens_files_viewer_at_line`, `window_frame::startup_options_restore_saved_bounds_only_when_asked` (không đụng rail).
- `cargo clippy`: KHÔNG chạy được, toolchain 1.100.1 chưa cài component clippy (`rustup component add clippy`).

## Nhìn

CHƯA NHÌN: chưa chụp snapshot `rail-full` / `rail-filter` / `rail-select` (không chạy app debug, tránh đụng target chung đang bận). Cần chủ nhân duyệt ô lọc, nút "...", vạch kéo project dark + light.

## Hot file cần thêm

Không có. Gộp / Tách tab và thả lên tab cần `Layout` workspace (P5).

## Commit message đề xuất

feat(win): rail text filter, project menu and drag reorder, Home/End/F2/Menu keys, copy and reveal row actions (WP-08.P4.7)

## Vòng 1 review

MED
1. `vm/fold.rs`: `fold` bỏ ký tự U+0300..=U+036F (NFD `u` + U+0309 khớp `ủ`); test trong `fold.rs`.
2. Đang lọc: `fold()` bỏ qua (click hàng project không đổi `folded`), menu project ẩn Thu gọn / Mở rộng; test `rail_filtering_ignores_fold_clicks...`.
3. `vm/project_order.rs::cap_keep` + `move_onto` / `shift`: vượt 200 thì bỏ đuôi key của máy khác trước, không bao giờ bỏ project vừa đổi; test `cap_drops_other_machines_tail_before_the_moved_project`.
4. `rebuild_rows`: đang lọc (chữ hoặc status) mà `selected` không còn trong rows thì chuyển về session đầu (None nếu rỗng); `Peek` / `Open` / `Rename` / `ContextMenu` chỉ chạy khi selected còn hiện, không còn `unwrap_or(0)`; test `rail_filtering_...drops_hidden_selection`.
5. `app/root_modes.rs::open_project`: tính `first` theo (machine, path) trước, không có gì để mở thì không đổi page; `focus_project` chỉ cho machine local; test `rail_open_project_of_unknown_machine_keeps_the_page`.

LOW (đã sửa hết)
- Copy path / Mở trong Explorer ẩn khi path rỗng; Reveal kiểm `Path::exists`.
- Vạch kéo project: bỏ border, thay bằng tô nền `focus` 18% nên không đổi chiều cao hàng.
- `pmenu` tự xoá khi hàng project biến mất (`rebuild_rows`).
- Query trong `rail.filter.none` cắt 40 ký tự + "...".
- Ô lọc ẩn khi tree rỗng.
- Trả focus về rail sau `pick` và `pick_project` (`pick_project` nhận thêm `window`).

Kết quả thật (vòng 1)
- `cargo test --locked -j 8 --no-fail-fast`: 693 unit xanh, `rail_p47` 8/8 xanh, `arch` xanh; chỉ 2 target đỏ có sẵn: `ui_round3::file_link_opens_files_viewer_at_line`, `window_frame::startup_options_restore_saved_bounds_only_when_asked`.
- `cargo clippy --locked -j 8 -- -D warnings` (lib) sạch; `--test rail_p47` sạch. `--all-targets` đỏ 1 lỗi ngoài gói: `ui/kit/diff_model.rs:213` `single_range_in_vec_init` (test của DiffView), không đụng.
- Chưa nhìn (không đổi so với trên).
