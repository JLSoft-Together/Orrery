# core-vm: Git view-models (WP-08.P7.1, WP-08.P7.2, WP-08.P7.3)

View-model Git thuần, port từ web. Mọi hàm nhận dữ liệu đã đọc sẵn (porcelain, log, refs), không gọi `git`; host lo IO.
Report: `.planning/native-ui/wp/WP-08.P7.1-report.md`, `WP-08.P7.2-report.md`, `WP-08.P7.3-report.md`. WP-02.22: đã có (P7.1 đến P7.3 phủ đủ danh sách module), xem `wp/WP-02.22-report.md`.

## Module
- `apps/core/crates/core-vm/src/js_re.rs`: engine regex nhỏ theo luật JS (backtracking, cờ `i`). Dùng cho filter log khi `regex: true`. Vì sao tự viết: layer-rules chỉ cho core-vm phụ thuộc serde.
- `apps/core/crates/core-vm/src/diff/text_diff.rs`: diff Myers theo dòng. Golden `text_diff` khớp `git diff` trên 14 case.
- `apps/core/crates/core-vm/src/git_view/{changes,tree,imports,blame,image,stash,rows}.rs`:
  - nhóm thay đổi và cây file, trạng thái stage;
  - dòng import trong diff;
  - blame theo dòng;
  - so ảnh trước / sau: chỉ có `decode_plan` và `check_bytes`, không decode ảnh trong core-vm;
  - tên stash;
  - cửa sổ dòng (`row_window`).
- `apps/core/crates/core-vm/src/git_refs/`:
  - `refs.rs::{parse_decorations, ref_tree, label_text, expandable_ids}`;
  - `query.rs::{to_query, empty_filters, has_filters, graph_mode}`;
  - `prefs.rs::{read_favorites, write_favorites, read_refs_view, write_refs_view}`;
  - `push.rs::{check_branch_name, push_args, push_command}`;
  - `log_state.rs::LogState`: logic `useGitLog` dạng reducer thuần, dùng `LogCmd`, `LogPage`, `refs_signature`.
- `apps/core/crates/core-vm/src/merge.rs::{parse_conflicts, resolve_conflict}`: khối xung đột `<<<<<<<` / `=======` / `>>>>>>>`, chọn `Pick`.
- `apps/core/crates/core-vm/src/pr.rs`:
  - `ci_look`, `run_look`, `elapsed_ms`, `elapsed_parts`, `permission_label`;
  - `GhPr`, `GhFail`, `NeedsPush`.

## Golden
- Target trong `apps/web/src/golden/targets.ts`:
  - `git_changes`, `git_tree`, `diff_imports`, `blame`, `image_compare`, `stash`, `row_window`, `text_diff`;
  - `git_refs`, `log_query`, `ref_prefs`, `branch_name`, `log_state`, `merge_conflicts`, `pr_view`, `pr_prefs`.
- Helper web:
  - `apps/web/src/golden/git.ts` + `git.test.ts`: case `logQuery` viết lại, chạy 2 TZ;
  - `apps/web/src/golden/gitLog.ts` + `gitLogServer.ts` + `gitLog.test.ts`: chạy `useGitLog` thật với server giả.
- Runner Rust: `apps/core/crates/core-vm/tests/golden_fns/{git_view,git_refs,git_more}.rs`.
- Kiểm: `node scripts/golden-export.mjs --check`, `cargo test -p core-vm`.

## Host cần làm
- Decode ảnh bằng crate `image` ở host.
- `ui-api/src/git.rs` nối các view này.

## P7.3: worktree, checklist, diff_comments
- `apps/core/crates/core-vm/src/worktree/flow.rs`: `join_setup`, `dir_key`, `is_inside`, `panes_inside`, `cleanup_worktree(root, branch, &mut dyn CleanupDeps)` (check, chạy lệnh cleanup, đóng pane trong worktree, remove với retry busy: 7 lần remove, `wait` 400 ms sau mỗi lần busy kể cả lần cuối). Deps là trait đồng bộ, host bọc `wt.*` qua PTY WS ở `ui-api`.
- `worktree/checklist.rs`: `check_view`, `merge_warning`, `script_options`, `default_script`; `Checks` (tập `live`, listener theo dir; `try_begin` / `finish` cho host async, `run_check` đồng bộ cho test), `phone_start_decision`, `shell_step` (thay `watch` của `waitShellResult`).
- `worktree/checkpoints.rs`: `CheckpointEdges::step` trả `CpTake { cwd, phase, terminal_id }` khi terminal vào `working` (before) hoặc rời `working` sang `idle` / `waiting` (after); host tự dựng label qua `cpLabel`. Không có golden (nguồn TS là `watch` trong `useTurnCheckpoints.ts`), chỉ unit. `turnEdges` (`stepEdges`) đã ở `agent_tools` từ trước.
- `apps/core/crates/core-vm/src/diff_comments/{model,prompt}.rs`: `side_lines`, `snippet_of`, `reconcile` (dời comment theo đoạn code trùng duy nhất, đánh dấu stale), `add_comment` (max 100), `parse_comments`, `build_prompt` (max 6000 UTF-16, nhãn `more` do host đưa), `sort_comments`.
- Golden 5 target mới: `worktree_flow` 4, `git_scenario` 22 (helper `apps/web/src/golden/gitScenario.ts`: cleanup / check / phone chạy TS thật với deps giả), `checklist` 9, `diff_comments` 24 (thêm `diffCommentsMore.test.ts`), `diff_real` 10 (10 diff thật `git show -p -M` của repo này trong `apps/web/src/golden/fixtures/real-diffs/`, chạy `parseUnifiedDiff`). Runner `tests/golden_fns/p73.rs`; unit `tests/p73_unit.rs`.
- Fixture `apps/web/src/golden/fixtures/git-repo.mjs`: `makeGitRepo({ files: 30 })` dựng repo tạm (sửa / xoá / đổi tên / thêm), `bigDiffText({ lines: 20000 })` sinh diff giả. Bench parse 5 MB vẫn ở `tests/diff_unit.rs` (ignored, release 4,6 ms).


## P7.17: ghi chú theo dòng thành prompt điền sẵn

`apps/core/crates/core-vm/src/diff_comments/notes_prompt.rs` (model mới, không TS gốc, không golden; test `tests/p717_unit.rs` 7). Report `.planning/native-ui/wp/WP-08.P7.17-report.md`.

- `DiffNote { id, path, side, line, hunk?, code, text, at }`; `NotesStore` theo checkpoint (`put` thay cùng id, max 100 mỗi checkpoint, `remove`, `clear`).
- `notes_prompt(notes, &NotesLabels) -> NotesPrompt { text, omitted }`: sắp theo path, mới trước cũ, dòng, `at`; bỏ ghi chú rỗng; mỗi mục `n. path:dòng [hunk]` + trích code (max 4 dòng, 200 cột) + ghi chú; mọi đoạn qua `text::mask_secrets(home, platform)`; max 8000 UTF-16 kể cả dòng `more(n)`.
- `prefill_plan(pane_key, target, &prompt) -> PrefillPlan { Fill { paneKey, text, submit: false } | Refused { reason } | Empty }`: dùng `prompts::insert::refusal_of` (noPane, notAgent, busy, waiting), không expand biến `{branch}`. `submit` luôn `false`, chủ nhân bấm gửi; không thêm ngoại lệ core principle.
