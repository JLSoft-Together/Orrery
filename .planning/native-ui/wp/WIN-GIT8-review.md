# Review WIN-GIT8 (opus, chỉ đọc, 17/12 tối): CHƯA ĐẠT

`vm/` = `apps/win/src/vm/`, `changes/` = `apps/win/src/features/changes/`. "THỬ" = đã chạy lệnh git thật trên repo tạm; "ĐỌC" = chỉ đọc code.

## HIGH
- H1 `vm/git_write.rs:103-113` THỬ: discard file `git add -N` (status ` A` / ` R`) chạy `restore --worktree`, file về 0 byte, không vào Recycle Bin. Chặn hoặc đưa vào Recycle Bin.
- H2 `vm/git_process.rs:34-37, 139-150` THỬ: `diff.noprefix=true` thì discard hunk `src/a.txt` revert nhầm `a.txt` ở gốc. Thêm `-c diff.noprefix=false -c diff.mnemonicPrefix=false -c core.quotePath=false` như core-desk `exec.rs`.
- H3 `vm/git_process.rs:106` + `apply_patch` THỬ: diff `from_utf8_lossy` rồi dùng làm patch, file Latin-1 bị ghi `EF BF BD`. Không phải UTF-8 hợp lệ thì khoá stage / discard / revert.
- H4 `changes/actions.rs:155-163`, `render_inline.rs::apply_revert` THỬ lệnh apply: không so file trên đĩa lúc xác nhận, `git apply` trượt sang hunk giống nội dung. Giữ `file_guard` lúc mở hộp, kiểm ngay trước apply.
- H5 `vm/git_write.rs:93-96` THỬ từng lệnh: unstage lỗi bất kỳ rơi xuống `rm --cached`, thành staged deletion. Chỉ fallback khi chưa có HEAD.
- H6 `changes/secret.rs:17-27`, `vm/git_process.rs:140`: SecretGuard bị vượt bởi `diff.external`, thuộc tính `-diff`, UTF-16. Thêm `--no-ext-diff --no-textconv --text`, không đọc được thì lỗi scan.
- H7 `vm/secret_guard.rs::diff_path`: tên có dấu cách bị thêm TAB, tên có dấu tiếng Việt bị quote, mất cờ config / env. Cắt TAB, tắt quotePath, dùng path từ status. Nút Unstage trong hộp secret cũng lệch path.
- H8 `vm/git_process.rs:37` THỬ: `GIT_LITERAL_PATHSPECS=1` lọt vào hook khi commit, hook của user nhận rỗng. Không đặt env này cho `commit`.

## MED
- M1 `vm/git_process.rs:106-107` THỬ: `join()` chờ pipe không timeout, hook để lại process nền thì kẹt `busy`. Chờ reader có hạn sau khi git thoát.
- M2 `changes/flow.rs:93-95`, `actions.rs:60` THỬ: file `RM` gửi cả path cũ vào `git add`, lỗi 128, hỏng Stage all. Chỉ gửi path mới.
- M3 `core-vm/src/merge.rs::parse_conflicts` ĐỌC: nội dung có dòng `=======` bị cắt sai, Take ours mất phần sau. Block có hơn 1 dòng thì từ chối.
- M4 `vm/git_flow.rs:81` THỬ marker: `conflict-marker-size` khác 7 thì báo hết conflict. Nhận marker >= 7 hoặc đọc attribute.
- M5 `changes/model.rs:127-132`, `flow.rs:134` ĐỌC: status lỗi mà stamp được thì scan 0 file vẫn commit. Chỉ commit khi status thành công, scan nguyên `diff --cached`.
- M6 `vm/git_write.rs:12-18` ĐỌC: argv quá 32.767 ký tự. Dùng `--pathspec-from-file=- --pathspec-file-nul`.
- M7 `vm/secret_guard.rs::added_line` ĐỌC: dòng > 4.096 byte bị bỏ qua im lặng. Quét theo đoạn hoặc báo chưa quét.
- M8 `changes/conflict.rs:54`, `host-core/src/git_ops.rs:57` ĐỌC: Take ghi đè không lưu bản cũ. Lưu local history trước khi ghi.

## LOW
- L1 `changes/secret.rs:51-60`: Cancel lúc scan chỉ có tác dụng khi scan xong.
- L2 `vm/git_guard.rs:94-98`: hook `commit-msg` đổi message thì commit đã vào mà báo huỷ.
- L3 `changes/actions.rs:35`: đóng pane khi đang commit, nháp không xoá.
- L4 `changes/commit.rs:85`: bật Amend không nạp message cũ.
- L5 `changes/render.rs`: cây sạch không có ô commit nên không amend được.
- L6: cancel giữa hook kiểu lint-staged có thể để code trong stash của hook; báo sau khi huỷ.
- L7 `vm/git_process.rs:121-131`: cache `top_level` vĩnh viễn.

Chưa soát: render_diff, render_opts, render_split, text_sel, comments, Recycle Bin trên ổ mạng, LFS / filter, symlink, kill giữa stash / abort.

# Vòng 2 (opus mới, 17/12 tối): CHƯA MERGE ĐƯỢC. 18/23 đã sửa, H4 / H8 / M1 chưa hết

- V2-H1 `vm/git_patch.rs:28` THỬ: patch 1 hunk giữ `@@ -20 +29 @@`, git tìm từ số dòng đã lệch nên áp nhầm đoạn lặp. Stage: cả hai = `old_start`; Discard / Unstage: cả hai = `new_start`.
- V2-M1 `vm/git_write.rs:27` THỬ: chưa có commit, file `AM`, `rm --cached` thiếu `-f`.
- V2-M2 `vm/git_write.rs:164`, `worktree_add` THỬ: hook `post-checkout` nhận `GIT_LITERAL_PATHSPECS`; hook để process nền thì báo timeout sai. Dùng `Env::Hooks`.
- V2-M3 `vm/git_write.rs:75` THỬ lock: `add` / `switch` bị kill ở 10s để lại `index.lock`. Tăng timeout, báo rõ khi còn lock.
- V2-L1 Amend tự tắt mà message cũ còn trong ô. V2-L2 `C` (copy) unstage kéo theo file gốc. V2-L3 file UTF-8 có sẵn U+FFFD bị khoá hunk. V2-L4 danh sách staged > 8 MB không commit được.
