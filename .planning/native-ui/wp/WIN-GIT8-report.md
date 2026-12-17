# WIN-GIT8: hộp commit, stash, merge dở, conflict trong Changes (Win)

Trạng thái vòng 2 (17/12): đã sửa H1 đến H8, M1 đến M8, L1 đến L5, L7, câu báo L6. Compile và chạy test thật trên repo tạm. CHƯA NHÌN giao diện, chưa có review độc lập lần 2.

## Kết quả chạy thật (Windows, git 2.45.1)
| Lệnh | Kết quả |
|---|---|
| win `--test changes_git8_write` | 13 / 13 |
| win `--test changes_git8_secret` | 9 / 9 |
| win `--test changes_git8_flow` | 11 / 11 |
| win `--test changes_git8_conflict` | 7 / 7 |
| win `--test changes_safety` | 4 / 4 |
| win `--lib vm::git`, `features::changes`, `vm::secret` | 24, 29, 10, xanh hết |
| core `host-core git_ops`, `core-vm merge` | 3, 3, xanh hết (golden của `merge` chưa chạy; đã soát: không golden nào có block 2 dòng `=======`) |
| `native-arch-check` | chỉ còn `generated.rs` (có sẵn) |

CHƯA CHẠY (ngoài danh sách được phép, main chạy giúp): `--test arch --test ui_round4 --test ui_round5 --test diff_split --test diff_inline --test diff_select`. Các test này gọi hunk / discard qua nguồn git giả, giờ đi qua `apply_seen`.

## Từng lỗi
"Đỏ trước" = test chạy trên code cũ và fail vì đúng lỗi đó.

| Lỗi | Sửa ở đâu | Test | Đỏ trước |
|---|---|---|---|
| H1 `add -N` bị xoá trắng | `git_guard::is_intent`, chặn ở `guard_file` và `apply_seen`; `git_parse` nhận đúng ` A` | `h1_*` (2) | có |
| H2 noprefix | `git_process::DIFF` ép `--src-prefix / --dst-prefix` | `h2_*` | có |
| H3 không phải UTF-8 | khoá hunk ở `model.rs`, từ chối ở `apply_seen` và `apply_patch` | `h3_*` (2) | có |
| H4 hunk trượt | `apply_seen`: đọc lại diff ngay trước khi apply, khác bản đang hiện 1 byte là từ chối | `h4_*` (discard + revert) | có |
| H5 fallback `rm --cached` | `unstage_paths`: chỉ khi chưa có HEAD | `h5_*` (2) | có |
| H6 SecretGuard bị vượt | scan `--no-ext-diff --no-textconv --text`, bỏ byte 0 của UTF-16 | `h6_*` (4) | có |
| H7 path lệch | `secret_diff`: cắt TAB, bỏ quote, rename, tên có " b/" | `h7_*` (2) + unit | có |
| H8 env lọt vào hook | `git_exec::Env::Hooks` cho commit | `h8_*` | có |
| M1 chờ pipe | `git_exec::PIPE_GRACE` 3 giây | `m1_*` (cũ 13,5 giây) | có |
| M2 file `RM` | `flow::stage_paths` | `m2_*` + unit | có |
| M3 2 dòng `=======` | `merge.rs::find_block_end` từ chối block | `m3_*` + unit core-vm | có |
| M4 cỡ marker | `has_markers_of`, đọc attribute khi Mark resolved | `m4_*` (cỡ 9 và 5) | có |
| M5 status lỗi | `view::load` bỏ stamp, `can_commit` chặn, scan cả `diff --cached` | `m5_*` | có |
| M6 argv dài | `--pathspec-from-file=-` | `m6_*` (900 file) | có |
| M7 dòng dài | quét từng đoạn 16 KB, gối 1 KB, không cần nạp cả diff | `m7_*` + unit | có |
| M8 Take không lưu bản cũ | `git_ops::keep_copy`; không lưu được thì không ghi | `m8_*` (2) | không chạy: code cũ không có chỗ lưu |
| L1 huỷ lúc scan | cờ huỷ vào tận scan | `l1_*` | có |
| L2 hook đổi message | `landed` so commit cha | `l2_*` (commit + amend) | có |
| L3 đóng pane | `commit::drop_draft` chạy ngoài view | `l3_*` | bản đầu của test đỏ vì lý do khác; thử lại bằng cách phá fix thì đỏ |
| L4 nạp message | `toggle_amend`, chỉ khi ô trống | `l4_*` | có |
| L5 cây sạch | `render_flow::empty_panel` | unit `shows_commit_box`; phần vẽ chỉ đọc code | không chạy |
| L6 stash của hook | câu báo `changes.block.stopped` | khớp trong test cancel | không áp dụng |
| L7 cache | `repo_marker` | `l7_*` | có |

Test còn thiếu của vòng 1, giờ đã có: amend (cả HEAD đổi giữa chừng, đã push), cancel khi hook chạy (hook chết thật, commit lại được), stash có / không untracked + file đổi dưới hộp, abort merge, conflict qua view (ours / theirs / both, LF + CRLF, file đổi trên đĩa, mark resolved).

Review không có điểm nào sai. 1 assert cũ của con đã đổi: `git_flow` từng khẳng định `<<<<<<<<<` (9 ký tự) không phải marker, đúng là lỗi M4, nên đảo lại.

## Còn lại, biết mà chưa làm
- Kiểm xong mới chạy git: còn khe rất ngắn giữa 2 bước.
- Đóng pane đúng lúc đang scan: không commit, nháp giữ. Mở lại pane trong lúc git đang commit: ô vẫn hiện message cũ tới khi mở lại lần nữa.
- File có sẵn ký tự U+FFFD thật cũng bị khoá hunk; stage / bỏ cả file vẫn dùng được.
- File conflict trên 2 MB: local history không nhận nên Take bị từ chối.
- `mergeConflicts.ts` (app Tauri / web) còn lỗi M3, M4; ngoài phạm vi. Rust và TS giờ khác nhau ở block có 2 dòng `=======`.
- 1 test trong `changes_safety` đưa 1 file tạm vào Recycle Bin thật.

## Ngoài phạm vi (main làm)
- Nối `ChangesView::set_open_log` trong `app/tools.rs`.
- core-desk `preview/exec.rs`: huỷ chỉ kill git, không kill cây process (đọc code, chưa thử).
- core-vm `merge.rs::marker_lines` làm mất nhãn sau `|||||||`.
- `.code_index/win-git.md`: thêm git_exec, git_flow, git_guard, git_host, secret_diff, secret_staged, flow, commit, conflict; bỏ `clean -f`.

## Commit đề xuất
`fix(win): keep Changes writes on what is shown, scan the whole staged diff, keep a copy before a conflict take`
