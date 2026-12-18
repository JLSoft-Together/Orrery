# win-git: Git đọc, Git ghi, theo dõi file, ghi chú diff (`apps/win/src/vm`)

Phần Git và Changes của `win.md`. Khung app: `win.md`. Core in-process: `win-host.md`.

| Tầng | File chính |
|---|---|
| Git đọc | `vm/git.rs` (types, `GitSource` có method ghi mặc định `Unavailable`, `is_valid_ref_name`), `vm/git_parse.rs` (status `-z` có `staged` / `unstaged`, worktree, `parse_branches`, `commit_summary`), `vm/git_process.rs` (`exec` có stdin + stderr, timeout 10s kill, `top_level` cache, `diff_side` Unstaged / Staged), `vm/git_patch.rs::DiffPatch` (tách hunk, `patch(i)`), `vm/diff.rs::parse_diff` |
| Git ghi | `vm/git_write.rs`: chỉ `add`, `restore`, `rm --cached`, `apply [--cached] [--reverse]`, file untracked vào Recycle Bin (không `clean`), `commit -m` (60s), `switch` (tên qua `is_valid_ref_name`); lỗi = `Rejected(3 dòng stderr đầu)`. Test repo tạm thật. `vm/git_sample.rs::SampleGitSource` (fixture, giữ trạng thái + `log()`) |
| Theo dõi file | `vm/watch.rs`: `RepoWatcher` (`FsWatcher` = notify đệ quy, thread riêng gom 400 ms, max 2s, bỏ `target`, `node_modules`, `.git/objects`…; `.git/index`, `HEAD`, `refs` vẫn tính), `ManualWatcher` (test), `NoWatcher` (fixture) |
| Ghi chú diff | `vm/comments.rs` (`DiffComment`, `CommentTarget`, `build_prompt` max 6000 ký tự, snippet 4 x 200, `is_stale`), `vm/notes.rs` (`NoteStore`: `FileNoteStore` `<prefs>/diff-notes-v1/<fnv repo>.json` max 100, `MemoryNoteStore`; stale tính lại khi nạp) |
- Git ghi chỉ khi chủ nhân bấm; discard file / hunk và switch khi cây bẩn phải qua hộp xác nhận (`Confirm`); mọi lệnh git chạy `background_spawn`, `busy` khoá nút. Không `push`, `reset`, `--force`.
- Ghi chú diff: `PaneInput::insert` chỉ khi bấm "Gửi cho agent" (nhiều pane thì chọn trong menu), dán không Enter (DCM-005).
- Changes tự tải lại theo `RepoWatcher` (đã gom), không poll.

## Chọn chữ trong diff (WIN-DIFFSEL)

| File | Vai trò |
|---|---|
| `apps/win/src/ui/kit/diff_select.rs::DiffSel` | Đoạn chọn theo ký tự: `TextPos` (item + byte cột), chỉ trên hàng `DiffItem::Row` |
| `apps/win/src/ui/kit/diff_select.rs::boundaries` | Ranh giới grapheme tự viết (dấu tiếng Việt NFD, emoji ZWJ, cờ) |
| `apps/win/src/ui/kit/diff_select.rs::selection_text` | Chuỗi copy, bỏ gap, fold, ghi chú |
| `apps/win/src/ui/kit/diff_select.rs::step_head` | Di chuyển đầu chọn; `edge_rows` tính số hàng tự cuộn |
| `apps/win/src/ui/kit/diffview.rs::col_at_x` | Cột từ toạ độ x (shape một dòng) |
| `apps/win/src/features/changes/sel_state.rs::TextSel` | Trạng thái kéo, bấm đúp (từ), bấm ba (dòng), Shift+bấm |
| `apps/win/src/features/changes/sel_state.rs::plan_press` | Quyết định Grow, Line, Word hoặc Caret |

- Click thường (không kéo) vẫn chạy `click_item`: ghi chú, revert, F7 giữ nguyên.
- Ctrl+C và Ctrl+A chỉ khi diff có focus. Ctrl+C chỉ copy chữ, không copy số dòng hay +/-.
- Reload ra nội dung giống hệt thì giữ chọn; đổi file thì xoá.
- Chế độ wrap: chọn theo cả hàng, chưa hit-test theo ký tự.
- Hàng `\ No newline at end of file` không vào chuỗi copy.

## Git Log và diff 2 cột (WIN-LOG11, WIN-SPLIT6)

| File | Vai trò |
|---|---|
| `apps/win/src/features/gitlog/view.rs::LogView` | Pane Git Log, nối `core_vm::git_refs::LogState` |
| `apps/win/src/vm/git_log.rs::GitLogSource` | Nguồn refs / page / commit / diff; bản host ở `vm/git_log_host.rs` |
| `apps/core/crates/host-core/src/git_log.rs::refs` | Đưa cwd về gốc repo trước khi đọc, nếu không diff file ra rỗng |
| `apps/win/src/ui/kit/split_diff.rs::SplitScroll` | 2 danh sách cuộn đồng bộ + gutter nối |
| `apps/win/src/features/changes/model_opts.rs::option_rows` | Menu Options, khoá ghi (`locked`), F7 qua file kế |
| `apps/win/src/app/tools.rs::source_at` | Mở file nguồn từ diff (F4) |

- Ghi (revert, stage hunk, discard hunk) chỉ khi `ChangesView::is_shown` và không `locked`; `Confirm::DiscardHunk` so lại patch + side lúc xác nhận.
- `vm/layouts.rs::shifted` tính lại tab / group đang chọn sau khi bỏ tab lạ hoặc session đã tắt.
- `ui/kit/log_graph.rs` vẽ đồ thị commit (`features/` không được dùng `px(`, test `arch`).
- `request_more_later` nhớ số commit lúc xếp hàng, đã đổi thì bỏ.

## Commit, stash, conflict (WIN-GIT8)

| File | Vai trò |
|---|---|
| `apps/win/src/vm/git_guard.rs` | Chụp bản đang hiện (index, file, cây) và so lại ngay trước khi ghi |
| `apps/win/src/vm/git_flow.rs` | Kiểu commit / conflict và hàm thuần (marker, kết dòng) |
| `apps/win/src/vm/git_process.rs`, `git_exec.rs` | Chạy git: env và cờ diff cố định, huỷ được, chờ pipe có hạn |
| `apps/win/src/vm/git_write.rs` | Mọi lệnh ghi index / cây làm việc |
| `apps/win/src/vm/secret_staged.rs`, `secret_diff.rs`, `secret_guard.rs` | Quét secret trên phần đã stage; không đọc được thì chặn commit |
| `apps/core/crates/host-core/src/git_ops.rs` | Lớp mỏng trên core-desk: merge state, abort, stash, Recycle Bin, local history |
| `apps/core/crates/core-vm/src/merge.rs::parse_conflicts` | Tách khối conflict; khối mơ hồ thì từ chối |
| `apps/win/src/features/changes/{flow,commit,conflict,render_flow,render_conflict}.rs` | UI + controller |

- Patch chỉ áp khi diff đọc lại giống bản đang hiện. Diff không phải UTF-8 thì khoá ghi theo hunk.
- `GIT_LITERAL_PATHSPECS=1` cho lệnh nhận path, KHÔNG đặt cho `commit` (hook của user nhận env này).
- Không reset, push, `--force`, `--no-verify`; squash không có Abort vì cần reset.

## Refs, push, branch, stash (WIN-REFS13) và chọn chữ 2 cột (WIN-SPLITSEL)

| File | Vai trò |
|---|---|
| `apps/win/src/vm/git_remote.rs` | Mọi kênh `ccm:git-*` ghi / mạng; gọi trong `background_spawn` vì core có hộp xác nhận |
| `apps/win/src/features/gitlog/refs.rs`, `refs_model.rs`, `render_refs.rs` | Cây branch / tag, yêu thích, so sánh; nhớ ở `vm/prefs.rs` |
| `apps/win/src/features/gitlog/push.rs`, `push_model.rs`, `render_push.rs` | Dialog Push: gửi `head` đã xem, `stale` thì xem lại, khoá khi đang lưu tài khoản |
| `apps/win/src/features/gitlog/branch.rs`, `stash.rs` | Tạo / xoá branch, menu stash |
| `apps/core/crates/core-desk/src/preview/branches/push.rs` | `push_head` chốt 1 hash; preview, quét secret và push dùng chung; upstream đặt riêng sau push |
| `apps/win/src/ui/kit/split_select.rs` | Đổi mỗi cột Split thành `DiffItem` để dùng lại `diff_select` |

- KHÔNG push theo tên ref: commit chen giữa quét và push sẽ lên remote mà chưa quét.
- Quét bị cắt (200 commit / 16 MB) trả `scanError: "partial"`, phải chặn. Merge commit chưa được quét.
- `canvas` đo bounds phải có `top_0().left_0()`, thiếu thì nằm dưới phần tử trước nó.
- App native phải gọi `host_core::preview::ipc::install` (`vm/core_source.rs`), thiếu thì mọi kênh git / file bị từ chối.
- Test core thật: KHÔNG dùng `CoreSource::headless()` (tắt desk), dùng mặc định hoặc `with_options`.

Orca OP6: dòng diff dùng `ui/kit/diff_line.rs` (`diff_code_line`, `diff_fill`, `diff_word`, màu từ `theme.extra`); hàng Changes 24 px `features/changes/row.rs::file_row`; graph Git Log 5 màu `ui/kit/log_graph.rs::palette`, `graph_cell`. Test `diff_orca.rs`, `diff_orca_rows.rs`.
- Orca FIX11B: hàng Changes icon / tên / chữ trạng thái / slot nút ẩn tới hover, chọn, đã stage, focus (`apps/win/src/features/changes/row.rs`). Log graph `Seg::path` (dọc, cung, ngang) + `Node` (Plain/Head/Merge/Incoming/Outgoing), `node_kind` (`ui/kit/log_graph.rs`). Hàng file commit `apps/win/src/features/gitlog/file_row.rs`. Test `fix11b_rows.rs`.

