# win-compare: so hai đoạn chữ, so hai worktree (X5)

| Việc | File |
|---|---|
| Mở | palette: `ToolCmd::CompareText` / `CompareTrees` -> `apps/win/src/app/root_tools.rs` (`agents_at` lấy nhãn agent theo cwd, đã mask) |
| Vẽ diff một cột / hai cột | `apps/win/src/features/compare/diff.rs` (`Shown`, `DiffList`: `gpui::list`, wrap dòng; `kit::diff_row` / `split_row` + `core_vm::diff`) |
| So chữ | `apps/win/src/features/compare/text.rs`, `apps/win/src/vm/text_compare.rs` (max 512 KB và 10.000 dòng mỗi bên, tính ở background, không ghi đĩa / log) |
| So worktree | `apps/win/src/features/compare/worktrees.rs`, `worktrees_render.rs`, `apps/win/src/vm/wt_compare.rs` (`wt-sweep scan` + `overlap-files` lấy branch checkout chính, `wt-diff`, `wt-file-diff`, `wt-take`) |
| Test | `apps/win/tests/compare_x5.rs` (hub giả), `apps/win/tests/compare_x5_core.rs` (core thật, repo tạm), `apps/core/crates/core-desk/src/preview/worktrees_take_tests.rs` |
| i18n | `apps/win/i18n/x5`, prefix `x5.` |

## Bất biến

- Chiều: `a` = branch đích, `b` = branch nguồn, `dir` = thư mục đích. Dòng `+` là thứ sẽ ghi vào đích. `wt-take {dir: đích, from: branch nguồn}`.
- Chỉ so / lấy nội dung đã commit.
- Một file một lần, core hỏi (`take`), app không hỏi thêm. Không có lấy hàng loạt vì core hỏi từng file.
- Trước khi gửi `wt-take`, app đọc lại worktree + diff; khác với cái đang hiện thì không gửi (`stale`). Core kiểm lại sau hộp hỏi (status, HEAD, blob đích, blob nguồn).
- Core `take_blocker` từ chối (`dirty`): file có thay đổi, file trên đĩa không được track (kể cả ignore), đích là thư mục, cha không phải thư mục. Chưa bắt được file `skip-worktree` / `assume-unchanged`.
- File `D` (chỉ có ở đích) và diff `tooLarge` thì nút ghi tắt.
- Sau khi ghi: file đã stage, chưa commit, vẫn nằm trong danh sách khác nhau (so branch).

## Checkpoint hunk so với cây làm việc (W5, xong)

`ccm:cp-file-diff` thêm dạng `{"from": <id>, "to": "worktree", "path"}` (add-only, hai id giữ nguyên kết quả): core `checkpoints_wt.rs::file_diff_worktree` đọc sha1 file trên đĩa rồi `git add -A -- <path>` vào index riêng và `git diff --cached <from>`. Reply thêm `hash` (sha1 nội dung, `"absent"` khi file không còn). `ccm:cp-revert-hunk` nhận thêm `expectHash`: lệch thì trả `{"ok": false, "error": "changed"}` trước hộp hỏi và kiểm lại sau hộp hỏi, không ghi. Win: `TurnReviewSheet` chế độ một checkpoint có nút Hunks (file `M`), `HunkView::live`; thành công hoặc `changed` đều Reload. Danh sách checkpoint sắp `-creatordate` rồi `-refname`, tên ref `refs/cp/<seq>` tăng nghiêm ngặt (`next_seq`) nên hai bản cùng giây giữ thứ tự.
