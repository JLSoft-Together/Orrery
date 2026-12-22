# win-compare: so hai đoạn chữ, so hai worktree (X5)

| Việc | File |
|---|---|
| Mở | palette: `ToolCmd::CompareText` / `CompareTrees` -> `apps/win/src/app/root_tools.rs` (`agents_at` lấy nhãn agent theo cwd, đã mask) |
| Vẽ diff một cột / hai cột | `apps/win/src/features/compare/diff.rs` (`Shown`, `DiffList`: `gpui::list`, wrap dòng; `kit::diff_row` / `split_row` + `core_vm::diff`) |
| So chữ | `apps/win/src/features/compare/text.rs`, `apps/win/src/vm/text_compare.rs` (max 512 KB và 10.000 dòng mỗi bên, tính ở background, không ghi đĩa / log) |
| So worktree | `apps/win/src/features/compare/worktrees.rs`, `worktrees_render.rs`, `apps/win/src/vm/wt_compare.rs` (`wt-sweep scan` + `overlap-files` lấy branch checkout chính, `wt-diff`, `wt-file-diff`, `wt-take`, `wt-take-undo`) |
| Test | `apps/win/tests/compare_x5.rs` (hub giả), `apps/win/tests/compare_x5_core.rs` (core thật, repo tạm), `apps/core/crates/core-desk/src/preview/worktrees_take_tests.rs`, `take_undo_tests.rs` |
| i18n | `apps/win/i18n/x5`, prefix `x5.` |

## Bất biến

- Chiều: `a` = branch đích, `b` = branch nguồn, `dir` = thư mục đích. Dòng `+` là thứ sẽ ghi vào đích. `wt-take {dir: đích, from: branch nguồn}`.
- Chỉ so / lấy nội dung đã commit.
- Một file một lần, core hỏi (`take`), app không hỏi thêm. Không có lấy hàng loạt vì core hỏi từng file.
- Trước khi gửi `wt-take`, app đọc lại worktree + diff; khác với cái đang hiện thì không gửi (`stale`). Core kiểm lại sau hộp hỏi (status, HEAD, blob đích, blob nguồn).
- Core `take_blocker` từ chối (`dirty`): file có thay đổi, file trên đĩa không được track (kể cả ignore), đích là thư mục, cha không phải thư mục. File `skip-worktree` / `assume-unchanged` ở đích: từ chối `flagged`.
- File `D` (chỉ có ở đích) và diff `tooLarge` thì nút ghi tắt.
- Sau khi ghi: file đã stage, chưa commit, vẫn nằm trong danh sách khác nhau (so branch).

## Hoàn tác lấy file

- Core `preview/take_undo.rs`, `TakeLog` chỉ trong bộ nhớ (100 lần gần nhất, khoá theo root + file), mất khi core khởi động lại (`unknown`).
- Trước khi ghi: cất nguyên byte trên đĩa bằng `hash-object -w --no-filters`. Sau khi ghi: chụp HEAD, blob ở HEAD, index, sha file. Lúc hoàn tác chụp lại, khác bất kỳ mục nào thì `changed`, không ghi; kiểm trước và sau hộp hỏi (`restore`).
- Trả file bằng `git restore`, lệch byte (CRLF) thì ghi lại byte gốc rồi `update-index --cacheinfo` để status sạch.
- Nút `x5-undo` hiện khi file đang chọn vừa được ghi trong màn này.

## Hunk checkpoint so với file trên đĩa

`features/agent/turn_hunks.rs` (`HunkView::live`): chỉ file `M`, `cp-file-diff` không có `to` trả `seen`; `cp-revert-hunk` gửi kèm `from` + `seen`, xong hoặc `stale` thì tải lại.
