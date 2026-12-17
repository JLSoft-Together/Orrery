# win-git: Git đọc, Git ghi, theo dõi file, ghi chú diff (`apps/win/src/vm`)

Phần Git và Changes của `win.md`. Khung app: `win.md`. Core in-process: `win-host.md`.

| Tầng | File chính |
|---|---|
| Git đọc | `vm/git.rs` (types, `GitSource` có method ghi mặc định `Unavailable`, `is_valid_ref_name`), `vm/git_parse.rs` (status `-z` có `staged` / `unstaged`, worktree, `parse_branches`, `commit_summary`), `vm/git_process.rs` (`exec` có stdin + stderr, timeout 10s kill, `top_level` cache, `diff_side` Unstaged / Staged), `vm/git_patch.rs::DiffPatch` (tách hunk, `patch(i)`), `vm/diff.rs::parse_diff` |
| Git ghi | `vm/git_write.rs`: chỉ `add`, `restore`, `rm --cached`, `apply [--cached] [--reverse]`, `clean -f` (1 file untracked), `commit -m` (60s), `switch` (tên qua `is_valid_ref_name`); lỗi = `Rejected(3 dòng stderr đầu)`. Test repo tạm thật. `vm/git_sample.rs::SampleGitSource` (fixture, giữ trạng thái + `log()`) |
| Theo dõi file | `vm/watch.rs`: `RepoWatcher` (`FsWatcher` = notify đệ quy, thread riêng gom 400 ms, max 2s, bỏ `target`, `node_modules`, `.git/objects`…; `.git/index`, `HEAD`, `refs` vẫn tính), `ManualWatcher` (test), `NoWatcher` (fixture) |
| Ghi chú diff | `vm/comments.rs` (`DiffComment`, `CommentTarget`, `build_prompt` max 6000 ký tự, snippet 4 x 200, `is_stale`), `vm/notes.rs` (`NoteStore`: `FileNoteStore` `<prefs>/diff-notes-v1/<fnv repo>.json` max 100, `MemoryNoteStore`; stale tính lại khi nạp) |
- Git ghi chỉ khi chủ nhân bấm; discard file / hunk và switch khi cây bẩn phải qua hộp xác nhận (`Confirm`); mọi lệnh git chạy `background_spawn`, `busy` khoá nút. Không `push`, `reset`, `--force`.
- Ghi chú diff: `PaneInput::insert` chỉ khi bấm "Gửi cho agent" (nhiều pane thì chọn trong menu), dán không Enter (DCM-005).
- Changes tự tải lại theo `RepoWatcher` (đã gom), không poll.

## Chọn chữ trong diff (WIN-DIFFSEL, chưa compile, chưa test)

| File | Vai trò |
|---|---|
| `apps/win/src/ui/kit/diff_select.rs::DiffSel` | Đoạn chọn theo ký tự: `TextPos` (item + byte cột), chỉ trên hàng `DiffItem::Row` |
| `apps/win/src/ui/kit/diff_select.rs::boundaries` | Ranh giới grapheme tự viết (dấu tiếng Việt NFD, emoji ZWJ, cờ) |
| `apps/win/src/ui/kit/diff_select.rs::selection_text` | Chuỗi copy, bỏ gap, fold, ghi chú |
| `apps/win/src/ui/kit/diff_select.rs::step_head` | Di chuyển đầu chọn; `edge_rows` tính số hàng tự cuộn |
| `apps/win/src/ui/kit/diffview.rs::col_at_x` | Cột từ toạ độ x (shape một dòng) |
| `apps/win/src/features/changes/text_sel.rs::TextSel` | Trạng thái kéo, bấm đúp (từ), bấm ba (dòng), Shift+bấm |
| `apps/win/src/features/changes/text_sel.rs::plan_press` | Quyết định Grow, Line, Word hoặc Caret |

- Click thường (không kéo) vẫn chạy `click_item`: ghi chú, revert, F7 giữ nguyên.
- Ctrl+C và Ctrl+A chỉ khi diff có focus. Ctrl+C chỉ copy chữ, không copy số dòng hay +/-.
- Reload hoặc đổi file thì xoá chọn.
- Chế độ wrap: chọn theo cả hàng, chưa hit-test theo ký tự.
- Hàng `\ No newline at end of file` không vào chuỗi copy.

## Git Log và diff 2 cột (WIN-LOG11, WIN-SPLIT6, chưa compile, chưa test)

| File | Vai trò |
|---|---|
| `apps/win/src/features/gitlog/view.rs::LogView` | Pane Git Log chỉ đọc, nối `core_vm::git_refs::LogState` |
| `apps/win/src/vm/git_log.rs::GitLogSource` | Nguồn refs / page / commit / diff; bản host ở `vm/git_log_host.rs` |
| `apps/core/crates/host-core/src/git_log.rs::refs` | Đưa cwd về gốc repo trước khi đọc, nếu không diff file ra rỗng |
| `apps/win/src/ui/kit/split_diff.rs::SplitScroll` | 2 danh sách cuộn đồng bộ + gutter nối |
| `apps/win/src/features/changes/model_opts.rs::option_rows` | Menu Options, khoá ghi (`locked`), F7 qua file kế |
| `apps/win/src/app/tools.rs::source_at` | Mở file nguồn từ diff (F4) |

- Ghi (revert, stage hunk, discard hunk) chỉ khi `ChangesView::is_shown` và không `locked`; `Confirm::DiscardHunk` so lại patch + side lúc xác nhận.
- `vm/layouts.rs::shifted` tính lại tab / group đang chọn sau khi bỏ tab lạ hoặc session đã tắt.
