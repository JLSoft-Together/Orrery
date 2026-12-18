# ORCA-FIX11B: report

Trạng thái: DONE 4 mục (hàng Changes, cung graph, hàng file trong commit + thẻ ghi chú, connector split). Còn 2 chỗ chưa nối dữ liệu (xem "Còn lại").

## Đã đổi (`apps/win/src/`)
| Mục | File:dòng | Nội dung |
|---|---|---|
| 1 hàng Changes | `features/changes/render.rs:36-55`, `row.rs` | Thứ tự: icon file (màu theo loại thay đổi) / tên + thư mục muted 11 (`row::name_label`) / chữ trạng thái w16 / slot nút. Nút stage + discard `opacity 0`, hiện khi `group_hover`, khi hàng chọn, khi đã stage (để thấy trạng thái), hoặc `focus_visible`; có `tab_index(0)` nên bàn phím tới được. Cao 24 giữ nguyên |
| 2 graph | `ui/kit/log_graph.rs:81` (`Seg::path`), `:156` (`graph_cell`), `:41` (`node_kind`) | Bỏ bezier 8 bước (`CURVE_STEPS`, `points`). Cạnh nhập vào node: dọc, cung tròn, ngang. Cạnh rẽ ra: ngang, cung tròn, dọc. Cung vẽ bằng `arc_to`. Thêm `Node {Plain, Head, Merge, Incoming, Outgoing}`; boundary = chấm r6.5 + khoảng hở r4.5 + vòng nét đứt 4 2 (như Orca). `graph_cell` đổi tham số `head, merge` thành `node` |
| 2 wire | `features/gitlog/render.rs:48-54` | Commit chỉ mang remote ref (không HEAD / local) = Incoming |
| 3 hàng file trong commit | `features/gitlog/file_row.rs` (mới), `render_detail.rs:42-72` | Hàng cao 24, py4, pl36 (+ indent theo depth), nền `fill` 20%, vạch trái 1 `line` 60%. Nội dung: icon file, tên, `+a` (Done), `−r` (Error), chữ trạng thái. Hàng thư mục dùng cùng nền |
| 3 thẻ ghi chú | `features/changes/render_diff.rs:93,145` | Composer và danh sách ghi chú `max_w 420` |
| 3 vùng chọn ghi chú | `ui/kit/diff_line.rs:26,76` | Dòng chọn trộn `focus` 38% (gutter 26%) + vạch trái 3px `focus` |
| 4 connector | `ui/kit/split_diff.rs:235` (`connector_fill`) | Added / Deleted = `diff_*_bg` (đang chọn: `diff_*_gutter`) flatten lên nền gutter; Modified = trộn del + add (đang chọn thêm 10% ink). Bỏ `ConnectorColors`, `CONNECTOR_TINT`, `CONNECTOR_CURRENT_TINT` |
| tokens | `ui/tokens/parts.rs` | `CommitFile {PAD_Y, PAD_L, EDGE, EDGE_ALPHA, TINT_ALPHA}`, `NoteCard {MAX_W, RING_ALPHA, RING_GUTTER_ALPHA, BAR}` |

Không thêm khoá i18n, không thêm icon (dùng `Icon::File`; icon theo đuôi file chưa có, màu theo trạng thái như Orca).

## Test
Mới `tests/fix11b_rows.rs` (3 test, đo bounds thật, 2 theme): icon trước tên trước slot nút, slot nút giữ rộng >= 20 khi idle; composer = 420; hàng file trong commit cao 24, icon cách mép >= 37. Unit mới: `gitlog/model/tests.rs` (cung vào node có `Arc` r11 sweep đúng, cung rẽ ra, cạnh thẳng 1 đoạn, `node_kind`), `ui/kit/split_diff/tests.rs` (`connectors_use_the_light_diff_tints...`), `features/changes/row.rs` (`actions_shown`). Test cũ `a_curve_runs_from_the_start_lane...` (đo 9 điểm bezier) thay bằng các test cung, lý do: hình học đổi hẳn.

| Lệnh (trong `apps/win`) | Kết quả |
|---|---|
| `bash ../../.jin/logs/wc.sh f11b4 test --locked -j 2 --test fix11b_rows` | exit 0, 3 đạt |
| `wc.sh f11b5 test --locked -j 2 --no-fail-fast --lib --test fix11b_rows --test diff_orca --test diff_orca_rows --test git_log --test diff_split --test diff_splitsel --test diff_inline --test diff_select --test orca_parity --test orca_parity_parts --test changes_git8_flow --test changes_git8_write --test changes_safety --test ui_round4 --test ui_round5 --test gitlog_refs` | exit 0, 17 bộ, 1276 đạt, 0 đỏ |
| `wc.sh f11b10 test --locked -j 2 --lib split_diff` (sau khi sửa Modified) | 7 đạt |
| `wc.sh f11b12 clippy --locked -j 2 --all-targets -- -D warnings` | exit 1, chỉ 2 lỗi ở `features/files/md_view.rs:64,132` (FIX11C), không có lỗi ở file của FIX11B. Chưa lint được các file `tests/` vì build dừng ở lib |

Chưa chứng minh "bỏ dòng sửa thì đỏ" bằng cách chạy ngược từng dòng; các test so với hằng / bounds nên đỏ nếu quay về layout cũ (nút ở đầu hàng, 18/28 cao, bezier, màu `diff_add` toàn phần). Ẩn / hiện bằng hover là style gpui nên test chỉ kiểm hàm `actions_shown` và slot còn giữ chỗ, không đo opacity.

## Ảnh
`.jin/shots-fix11b/`: `win-changes-stash`, `win-gitlog`, `git-log`, `win-diff-split`, mỗi cái 2 theme (neutral-dark, neutral-light, vi, 1280). Đã xem: win-gitlog dark, win-changes-stash light, win-diff-split dark + light (sau khi sửa connector Modified; bản đầu connector đang chọn xám đậm vì dùng accent, đã đổi). Chưa xem kỹ: git-log 2 theme (trùng nội dung win-gitlog), win-changes-stash dark, win-gitlog light.

## Còn lại / lệch so với brief
- Cung graph dùng r = min(11, khoảng cách ngang, 12) như source Orca cho cạnh nhập / rẽ node (cung 11 của `git-history-graph-svg.tsx`), không phải r5. r5 của Orca chỉ cho lane đổi cột giữa hàng; model graph của core-vm không sinh cạnh đó (cạnh luôn i đến i hoặc đến node), nên không cần.
- Node Incoming mới nối bằng heuristic (commit chỉ có remote ref). Outgoing có hình vẽ + `node_kind` nhưng chưa nối dữ liệu (cần ahead / upstream theo commit từ core-vm).
- Nút stage vẫn hiện khi file đã stage (là chỉ báo trạng thái, vì danh sách Changes không tách khu Staged như Orca). Lệch nhỏ so với "chỉ hiện khi hover".
- Icon file chỉ có `Icon::File` (chưa icon theo loại / đuôi file).
- Hàng Changes chưa có số đếm ghi chú, `+a -r` (Orca có); chưa có kéo thả file.
- Vạch trái 3px của vùng chọn ghi chú vẽ bằng overlay tuyệt đối trên dòng, chưa đo bằng test bounds.

## Đề xuất `.code_index`
- `win-git.md`: Changes row: icon / tên / chữ trạng thái / slot nút ẩn tới hover, chọn, đã stage, focus (`row.rs`). Log graph: `Seg::path` (dọc, cung, ngang) + `Node` (Plain/Head/Merge/Incoming/Outgoing), `node_kind`. Commit file row `gitlog/file_row.rs` (py4 pl36 nền fill 20% vạch trái 1).
- `win-kit.md`: `split_diff::connector_fill` (tint từ extra diff, Modified trộn del + add); `diff_line` vùng chọn ghi chú 38% + vạch 3px; tokens `CommitFile`, `NoteCard`.
- `_meta.md`: "FIX11B 18/12: hàng Changes theo Orca, cung graph + node boundary, hàng file commit, thẻ ghi chú 420, connector split tint; test `fix11b_rows`".

## Commit message đề xuất
feat(win): Orca Changes file rows with hover actions, arc git graph with boundary nodes, commit file rows, 420 note cards and tinted split connectors
