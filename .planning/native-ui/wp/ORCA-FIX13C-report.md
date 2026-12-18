# ORCA-FIX13C: report

Trạng thái: DONE 2/2 mục. Test xanh, clippy sạch, ảnh đã tự xem (gitlog-outgoing, changes-stash, side-right).

## Đã đổi
| Mục | Nội dung |
|---|---|
| Outgoing | Hàng tổng "Outgoing Changes" chèn ngay trên hàng HEAD (cả khi ahead = 1), node vòng nét đứt, cột author = tên branch, cột date trống, không chọn được. Bỏ đánh dấu node từng commit của FIX13A (Orca không có). Chỉ số hàng log tách thành "chỉ số hiển thị" và "chỉ số commit": click / chuột phải / phím / reveal vẫn theo commit, chỉ scroll đổi sang chỉ số hiển thị. Ẩn khi đang lọc log hoặc ahead = 0. Đồ thị: node ở lane HEAD, nét dọc các lane khác chạy xuyên qua, HEAD nhận thêm nét đi vào từ trên; nếu lane HEAD đã có nét từ trên thì node lấy lane mới và cong vào HEAD |
| Incoming | Không làm: cần merge-base (1 lệnh git mới) và graph tab của Orca không bật cờ add Incoming / Outgoing (xem Nguồn Orca). Node Incoming có sẵn (commit chỉ mang nhãn remote) giữ nguyên |
| Tiêu đề nhóm | Dùng `gpui::list` (ListState, cao theo từng hàng) thay `uniform_list`: tiêu đề cao 40 = 12 đệm trên + 24 hàng + 4 đệm dưới, hàng file vẫn 24, bo `Radius::TAG`, hover cả hàng. `FileList::sync` splice đúng đoạn hàng đổi nên scroll không nhảy khi status làm mới |
| Conflicts | Nhóm riêng "Xung đột / Conflicts" nằm trên Changes (Conflicts, Changes, Staged), file xung đột không còn lẫn trong Changes / Staged, gập được, chỉ có số đếm, không có nút hàng loạt |
| Discard all | Nút Undo trên tiêu đề Changes, trước Stage all. Mở hộp xác nhận `Confirm::DiscardAll` (liệt kê tối đa 12 path + "và N file nữa"), đọc `file_guard` từng file nền, OK mới chạy `GitSource::discard` từng file (cùng đường với Discard một file, không có lệnh git mới); lỗi một file không dừng các file còn lại, báo lỗi đầu tiên. Không có ở Staged / Conflicts |
| F7 | `neighbor_file` đi theo thứ tự nhóm (Conflicts, Changes, Staged, mỗi path một lần), không theo thứ tự status |

## Nguồn Orca (D:\work\ref\orca\src)
- Hàng Outgoing: `shared/git/history/git-history-boundary-rows.ts:151-190` (`addOutgoingChangesHistoryItem`: chèn trước HEAD, subject `Outgoing Changes` dòng 173, author = `currentRef.name` dòng 172, lane mới nối vào HEAD dòng 177-195), điều kiện `:70-89`; node viền đứt `renderer/.../source-control/sync/git-history-graph-svg.tsx:171-174, 211-235` (`strokeDasharray="4 2"` dòng 230); bố cục hàng `renderer/.../editor/git-graph/git-graph-row.tsx:50-90` (refs, graph, subject, author, timestamp; hàng tổng không có refs / timestamp).
- Lưu ý: `buildGitHistoryViewModels` có tham số `addOutgoingChanges` nhưng `git-graph-model.ts` gọi `appendGitHistoryViewModels` không qua đó; chỉ helper có sẵn. Giữ theo helper (vị trí / hình node / chữ).
- Tiêu đề nhóm: `renderer/.../source-control/listing/section-header.tsx:33` (`pl-1 pr-3 pt-3 pb-1`), `:42` (`min-h-6`).
- Conflicts / Discard all: `listing/uncommitted-sections.tsx:41` (nhãn Conflicts), `:109` (`canRevertAll`), `:127-138` (nút Discard all trước Stage all), `shared/source-control/listing/source-control-section-order.ts:129` (Conflicts ghim trên cùng), `source-control-discard-all-sequence.ts` (bỏ file xung đột khỏi discard all).

## Test số thật (trong `apps/win`)
| Lệnh | Kết quả |
|---|---|
| `wc.sh f13c-lib1 test --locked -j 2 --lib -- features::gitlog::boundary features::changes::sections features::changes::flow` | exit 0, 22 đạt |
| `wc.sh f13c-t1 test --locked -j 2 --test fix13c` | exit 0, 12 đạt |
| `wc.sh f13c-t2 test --locked -j 2 --test changes_fix13a --test side_compact_fix12a --test changes_git8_flow --test changes_git8_write --test changes_git8_conflict --test changes_git8_round2 --test changes_git8_secret --test changes_safety --test git_log --test gitlog_refs --test i18n_keys --test arch --test fix11b_rows --test ui_round4 --test ui_round5 --test compact_p46 --test fix13b` | exit 0, 17 suite 158 đạt, 0 đỏ (kể cả `arch`) |
| `wc.sh f13c-clip clippy --locked -j 2 --all-targets -- -D warnings` | exit 0 |
| `node scripts/native-arch-check.mjs` | 1 vi phạm có sẵn: `core/crates/ui-base/src/theme/generated.rs` 4565 dòng (không thuộc gói) |

Test mới `tests/fix13c.rs` (đo bounds thật, repo git tạm cho Changes, nguồn mẫu cho log): hàng Outgoing nằm đúng trên HEAD, cao 24, cho ahead = 3 và ahead = 1; ahead 0 không có hàng; click / phím xuống chọn đúng commit bên dưới hàng tổng, click hàng tổng không đổi chọn; lọc log ẩn hàng; tiêu đề nhóm cao 40, hàng trong 24, file đầu bắt đầu đúng chỗ tiêu đề kết thúc, tiêu đề Staged bắt đầu đúng chỗ file cuối kết thúc; gập Changes kéo tiêu đề kế lên đúng 2 hàng; nhóm Conflicts nằm trên Changes (repo merge xung đột thật); Discard all: hộp xác nhận mở trước, chưa chạm file, guards đủ, OK khôi phục a.txt và phần chưa stage của c.txt nhưng giữ index (`git diff --cached`), Hủy không đổi gì, Staged không có nút; F7 qua file kế theo nhóm (status nói b.txt, danh sách nói c.txt). Unit: `boundary.rs` (vị trí, ánh xạ chỉ số hai chiều, 3 dạng đồ thị), `sections.rs` (Conflicts, thứ tự bước, splice), `flow.rs` (đích discard all). Chưa đổi tạm code về bản cũ để chứng minh đỏ (theo luật); mọi test dựa vào selector / API chỉ có sau sửa (`log-row-outgoing`, `chg-sec-*-box`, `chg-discard-all`, `chg-sec-c`).

## Ảnh
`.jin/shots-fix13c/`: `win-gitlog-outgoing` (ahead = 1: hàng "Thay đổi chờ push" node nét đứt, tên branch `main` ở cột author, nét xuống HEAD, commit 0 không còn viền đứt), `win-changes-stash` (tiêu đề THAY ĐỔI có nút Undo + Plus, ĐÃ STAGE có nút Minus, khoảng đệm trên 12), `win-side-right` (sidebar gọn cùng tiêu đề). Cả ba đã xem. `zoom-gitlog-graph.png` là bản phóng đại 4x của đồ thị. Scene `win-gitlog-outgoing` đổi `with_ahead(120, 3)` thành 1.

## Còn lại / lệch
- Hàng Outgoing không chọn được (Orca chọn được, panel chi tiết trống); Incoming Changes chưa có (cần merge-base).
- Hàng tổng chỉ hiện khi HEAD nằm trong trang đã tải và không lọc.
- Chưa có Discard all cho Staged (Orca có); brief chỉ yêu cầu Changes.
- Nhãn vi "Thay đổi chờ push" tự đặt (chưa có trong glossary).
- Conflicts không có nút Stage all (Orca cũng loại file unresolved).
- Chưa có chế độ cây, chưa có "View all" của Orca.
- Orca đã ghi nhận: mở file từ sidebar gọn vẫn dùng `side_for` (từ FIX13A, chưa đụng).

## Đề xuất `.code_index`
- `win-git.md`: "Log: hàng tổng Outgoing Changes = `gitlog/boundary.rs` (`boundary_at`, `slot_at` / `display_of` đổi chỉ số hiển thị <-> commit, `boundary_graph` / `head_graph` vẽ lane), vẽ ở `render_boundary.rs`, `LogView::boundary` tính trong `sync_outgoing`. Changes: nhóm Conflicts / Changes / Staged = `changes/sections.rs` (`Sec`, `FileList` = `gpui::list` + splice), tiêu đề 40 ở `render_list.rs`; Discard all = `changes/discard_all.rs` + `Confirm::DiscardAll`, đích `flow::discard_all_targets`."
- `win-workspace.md`: "Danh sách file Changes dùng `gpui::list` (cao theo hàng), không còn `uniform_list`."
- `_meta.md`: "FIX13C 18/12: hàng Outgoing Changes, nhóm Conflicts, tiêu đề nhóm 40px, Discard all, F7 theo nhóm; test `fix13c`".

## Commit message đề xuất
feat(win): single Outgoing Changes summary row above HEAD in the git log, Conflicts group, Orca-height group titles on a variable-height list, Discard all with confirmation, F7 file stepping in group order

## File đã sửa
- `apps/win/src/features/gitlog/{boundary.rs (mới), render_boundary.rs (mới), outgoing.rs, render.rs, view.rs, actions.rs, refs.rs, mod.rs}`
- `apps/win/src/features/changes/{discard_all.rs (mới), sections.rs, render_list.rs, render.rs, flow.rs, model.rs, model_opts.rs, actions.rs, view.rs, mod.rs}`
- `apps/win/i18n/{en,vi}.json` (thêm `changes.section.conflicts`, `changes.discardAll`, `changes.confirm.discardAll`, `changes.confirm.discardAllMore`, `log.row.outgoing`)
- `apps/win/tests/{fix13c.rs (mới), scene_support/gitlog.rs}`
- Không sửa `ui/kit/log_graph.rs`, `core-vm` (không cần).
