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
