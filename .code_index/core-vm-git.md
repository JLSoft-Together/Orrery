# core-vm: Git view-models (WP-08.P7.1, WP-08.P7.2)

View-model Git thuần, port từ web. Mọi hàm nhận dữ liệu đã đọc sẵn (porcelain, log, refs), không gọi `git`; host lo IO.
Report: `.planning/native-ui/wp/WP-08.P7.1-report.md`, `WP-08.P7.2-report.md`. P7.3 (worktree, diff_comments) và WP-02.22 chưa làm.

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
