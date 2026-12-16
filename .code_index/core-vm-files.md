# core-vm Files P6 (WP-02.21)

Hàm thuần, không IO, port từ `apps/web/src/features/files/lib/**`; golden sinh từ vitest (`apps/web/src/golden/targets.ts`, adapter `tests/golden_fns/p6.rs`).

| Module Rust | Nguồn web | Golden module (case) |
|---|---|---|
| `editor::edit_block` (`edit_block`, `disk_change_action`, `is_edit_key`, `is_save_key`, `is_select_all_key`, `editor_keeps_key`) | `lib/fileEditor.ts` | `file_editor` 4; phím test bằng `tests/p6_unit.rs` (KeyboardEvent không toJson được) |
| `editor::problems` (`problems_for`, `problem_files`, `step_problem`) | `lib/problems.ts` | `file_problems` 4 |
| `search_view` (`search_rows`, `file_count`, `file_tick`, `replace_plan`, `hit_runs`, `replace_runs`, `expand_replacement`) | `lib/searchView.ts` | `search_view` 7, `search_runs` 5 (wrapper `golden/files.ts`: `hitRunsQ`, `replaceRunsQ` nhận `SearchQuery` thay `RegExp`) |
| `todo_view` (`tag_of`, `todo_matches`, `tag_counts`, `only_tag`) | `lib/todoView.ts` | `todo_view` 7 |
| `markdown_sync` (`preview_scroll_for`) | `lib/markdownSync.ts` | `markdown_sync` 4 |
| `json_tree` (`flatten_tree`, `path_of`, `preview_of`, `paths_to_depth`, `tree_format`, `parse_json_tree`) | `lib/jsonTree.ts` | `json_tree` 7, `json_flat` 4 |
| `http_file` (`parse_http_file`, `env_vars`, `parse_env_file`, `env_names`, `resolve`, `build_request`, `request_at`, `pretty_json`, `status_tone`) | `lib/httpFile.ts` | `http_file` 14, `http_build` 1 |
| `explorer::tree` (sort, visible, flatten, toggle, focus, create target, `moved_path`, `renamed_pane_patches`, `trashed_pane_keys`, glyph) | `lib/explorer/tree.ts` | `explorer_tree` 25 |
| `explorer::reveal` (`next_reveal_step`) | `lib/explorer/reveal.ts` | `explorer_reveal` 3 |
| `explorer::tree_width` | `lib/explorer/treeWidth.ts` | `explorer_width` 5 |

Quyết định / lệch so với web:
- `toJson` sắp key object nên golden `flattenTree` (json) chỉ dùng doc có key đã sắp; test gốc có `'x y'` giữa `a` và `list` nên không spy ở `jsonTree.test.ts` (target `json_flat` chỉ chạy `golden/files.test.ts`).
- `hit_runs` / `replace_runs` dùng literal tự viết hoặc `js_re::Re` (không có `\p{L}`, không báo lỗi regex sai); chế độ `word` kiểm biên bằng `char::is_alphanumeric` sau khi match, không backtrack như lookaround JS.
- `build_request` nhận closure `dynamic` (uuid / timestamp do host cấp); golden dùng closure rỗng.
- YAML (`parseTree` format yaml) chưa port: không có crate yaml; `parse_json_tree` chỉ JSON.
- `is_mac` là tham số (golden dùng false).
- Chưa port (treo): `fileLinks.ts`, `sendSelection.ts`, `navigation.ts` đã có `nav.rs`, `contextMenu.ts`, `changesScheduler.ts`, `fileIcons` + `fileIconRules`, `editor/{colors,outline}`, `check_entry_name`, minimap, autosave, find, session.
