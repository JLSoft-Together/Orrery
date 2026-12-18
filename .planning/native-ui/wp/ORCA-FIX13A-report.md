# ORCA-FIX13A: report

Trạng thái: DONE 3/3 mục. Test xanh, ảnh đã tự xem. Clippy: lib dừng ở lỗi của FIX13B (xem Test).

## Đã đổi
| File | Nội dung |
|---|---|
| `apps/win/src/vm/git_numstat.rs` (mới) | `GitNumstat` (số theo từng phía unstaged / staged), `parse` đọc `-z` (đổi tên khoá theo path mới, bỏ binary), `ARGS` |
| `apps/win/src/vm/git.rs` | `GitSource::numstat` (default `Unavailable`), re-export `GitNumstat` |
| `apps/win/src/vm/git_process.rs` | `numstat`: 2 lệnh `git diff --numstat -z -M` (+ `--cached`) qua `ProcessGitSource::run` có sẵn |
| `apps/win/src/vm/git_sample.rs` | `numstat` mẫu theo trạng thái stage (view.rs cố ý không có số) |
| `apps/win/src/features/changes/sections.rs` (mới) | `ListRow`, `Collapsed`, `list_rows` (Changes rồi Staged, partial nằm cả hai, conflict chỉ ở Changes), `row_selected`, `stage_file`, `pick_row` (bấm hàng mở đúng phía của nhóm), accessor `numstat` / `section_collapsed` |
| `apps/win/src/features/changes/render_list.rs` (mới) | hàng tiêu đề nhóm (chữ hoa, số đếm, chevron, gập được, nút Stage all / Unstage all), hàng file có `+a -r` mọi hàng; nút trong hàng / tiêu đề `stop_propagation` |
| `apps/win/src/features/changes/{view,render,row,mod}.rs` | `load_numstat` chạy nền sau status (cùng token, làm mới theo `RepoWatcher`); bỏ nhóm nút Unstaged/Staged ở header, chấm đã stage, đầu danh sách "N file"; `counts_el` nhận tag |
| `apps/core/crates/core-vm/src/git_refs/outgoing.rs` (mới) + `mod.rs` | `outgoing_hashes(refs, commits)`: commit nằm giữa HEAD và upstream (theo `ahead`, `upstream`), 5 unit test |
| `apps/win/src/features/gitlog/{outgoing.rs (mới),view.rs,render.rs,mod.rs}` | cache `outgoing` tính khi nhận refs / page; `node_kind(..., outgoing)` |
| `apps/win/src/vm/git_log_sample.rs` | `with_ahead(total, ahead)` |
| `apps/win/i18n/{en,vi}.json` | `changes.section.changes` |
| tests | `tests/changes_fix13a.rs` (mới, 11), `tests/side_compact_fix12a.rs` (test 4 sửa theo nhóm), cảnh `win-gitlog-outgoing` trong `tests/scene_support/gitlog.rs` + `apps/e2e-native/scenarios/shots/scenes.json` |

## Nguồn Orca
- Tiêu đề nhóm: `source-control/listing/section-header.tsx` (nhãn xs semibold hoa, số 11px, chevron xoay khi gập, nút bên phải), `uncommitted-sections.tsx` (Staged / Changes, Stage all / Unstage all, mặc định Changes trước: `shared/source-control/listing/source-control-section-order.ts`).
- `+a -r`: `listing/diff-line-counts.tsx` (ẩn phía 0, ẩn cả hai khi 0).
- Outgoing: `shared/git/history/git-history-boundary-rows.ts` (`addOutgoingChangesHistoryItem`).

## Test số thật (trong `apps/win` / `apps/core`)
| Lệnh | Kết quả |
|---|---|
| core: `wc.sh f13a-core1 test --locked -j 2 -p core-vm --lib outgoing` | exit 0, 5 đạt |
| `wc.sh f13a-lib1 test --locked -j 2 --lib -- features::changes::sections vm::git_numstat features::changes::row` | exit 0, 9 đạt |
| `wc.sh f13a-t5 ... --test changes_fix13a` (và `f13a-t3` cùng `--test side_compact_fix12a`) | 11 đạt; side_compact_fix12a 4 đạt |
| `wc.sh f13a-t6 ... --test fix11b_rows --test diff_orca_rows --test orca_parity_parts --test changes_git8_flow --test changes_git8_write --test changes_safety --test ui_round4 --test ui_round5 --test i18n_keys --test git_log --test gitlog_refs --test arch` | 104 đạt, 1 đỏ: `arch::features_use_kit_and_tokens_only` do `features/palette/layout.rs:15` dùng `gpui::px` (file FIX13B) |
| `wc.sh f13a-clip2 clippy --locked -j 2 --all-targets -- -D warnings` | exit 1, chỉ 1 lỗi `too_many_arguments` ở `ui/kit/editor_scrollbar.rs:146` (FIX13B); lib dừng ở đó nên các file `tests/` chưa được clippy. Lỗi `octal-looking escape` ở `git_numstat.rs` test của gói đã sửa. Main chạy lại clippy sau khi FIX13B xong |

Test mới (đo bounds thật, repo tạm thật): numstat khớp git cho cả 2 phía (unstaged, staged, partial, rename, binary); ngoài repo là lỗi; mỗi hàng có số riêng theo nhóm; nguồn không có numstat thì không vẽ số; thứ tự tiêu đề / hàng; gập nhóm và nút Stage all / Unstage all không gập nhóm sau lưng; bấm hàng Staged mở phía staged; stage file chuyển hàng + số sang Staged; danh sách gọn có cùng tiêu đề và trao file cho tab; Outgoing 3 commit đầu, ahead 0 thì không đánh dấu. Chưa đổi tạm code về bản cũ để chứng minh đỏ (theo luật); các test dựa vào selector / API chỉ có sau sửa.

## Ảnh
`.jin/shots-fix13a/`: `win-changes-stash`, `win-side-right`, `win-gitlog-outgoing` (orrery-dark, vi, 1280). Đã xem changes-stash (2 nhóm THAY ĐỔI 4 / ĐÃ STAGE 1, số `+5 -2` `+12 -4` `+40`, view.rs không số) và gitlog-outgoing (commit 1, 2 node rỗng nét đứt, commit 0 là Head). Chưa xem win-side-right.

## Còn lại / lệch
- Orca vẽ 1 hàng "Outgoing Changes" nằm trên HEAD; mình đánh dấu từng commit. HEAD luôn vẽ là Head, nên ahead = 1 thì không thấy node Outgoing nào. Thêm hàng tổng hợp phải đổi chỉ số hàng log (chọn, phím): để gói riêng.
- Hàng tiêu đề nhóm cao bằng hàng file (24) vì `uniform_list`; Orca có khoảng đệm trên 12px.
- Chưa có nhóm Conflicts riêng, Discard all, chế độ cây của Orca.
- Mở file từ sidebar gọn sang tab dùng `side_for` nên file partial bấm ở Staged vẫn có thể mở phía Unstaged.
- Phím F7 qua file kế vẫn theo thứ tự `files`, không theo thứ tự nhóm.
- Khoá `changes.mark.*` không còn dùng.
- Parser numstat viết ở win (win không phụ thuộc core-desk nên không gọi được `parse_numstat`).
- Hai lệnh git mỗi lần làm mới; repo rất lớn có thể chậm (timeout 10s), chạy nền nên danh sách không bị chặn.

## Đề xuất `.code_index`
- `win-git.md`: "Số dòng Changes: `GitSource::numstat` (2 lệnh `git diff --numstat -z`), `vm/git_numstat.rs`, nạp nền ở `ChangesView::load_numstat`. Nhóm Changes / Staged: `features/changes/sections.rs` + `render_list.rs`. Node Outgoing: `core_vm::git_refs::outgoing_hashes`, `gitlog/outgoing.rs`".
- `core-vm-git.md`: "git_refs/outgoing.rs: commit ahead so với upstream".
- `_meta.md`: "FIX13A 18/12: +a -r mọi hàng Changes, nhóm Staged / Changes gập được, node Outgoing; test `changes_fix13a`".

## Commit message đề xuất
feat(win): per-row line counts from git numstat, collapsible Changes and Staged sections in full and compact views, outgoing commits drawn as boundary nodes in the git log graph

## File đã sửa
- `apps/win/src/vm/{git_numstat.rs (mới), git.rs, git_process.rs, git_sample.rs, git_log_sample.rs, mod.rs}`
- `apps/win/src/features/changes/{sections.rs (mới), render_list.rs (mới), view.rs, render.rs, row.rs, mod.rs}`
- `apps/win/src/features/gitlog/{outgoing.rs (mới), view.rs, render.rs, mod.rs}`
- `apps/core/crates/core-vm/src/git_refs/{outgoing.rs (mới), mod.rs}`
- `apps/win/i18n/{en,vi}.json`
- `apps/win/tests/{changes_fix13a.rs (mới), side_compact_fix12a.rs, scene_support/gitlog.rs}`
- `apps/e2e-native/scenarios/shots/scenes.json`
