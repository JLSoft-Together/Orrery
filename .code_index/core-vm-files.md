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
| `http_file/{mod,parse,env,build}` (tách từ `http_file.rs` 430 dòng, API giữ nguyên) | `lib/httpFile.ts` | như dòng `http_file` trên |
| `editor::colors` (`find_colors`, `parse_hex`, `parse_rgb_args`, `replace_rgb`, `to_input_hex`, `from_input_hex`, `css_color`, `alpha_first`; offset UTF-16) | `lib/editor/colors.ts` | `tests/p6b_editor.rs` (ca của `colors.test.ts`) |
| `editor::outline` (`outline`, `declaration_query`) | `lib/editor/outline.ts` | `tests/p6b_editor.rs` (ca của `outline.test.ts`) |
| `editor::send_selection` (`format_selection`, `mask_secrets`, `line_range`, `send_targets`) | `lib/sendSelection.ts` | `tests/p6b_editor.rs` (ca của `sendSelection.test.ts`) |
| `file_links::find` (`find_links`, `file_url_to_path`, `join_path`, `resolve_link`, `is_loopback_url`, `osc_link_uri`) | `lib/fileLinks.ts` | `tests/p6b_files.rs` (ca của `fileLinks.test.ts`) |
| `file_links::wrap` (`join_wrapped_links`, `in_links`, `breaks_inside_url`, `RowInfo`) | `lib/fileLinks.ts` | `tests/p6b_files.rs` |
| `explorer::menu` (`explorer_menu` trả khoá i18n + id, `explorer_key`, `risk_hint_key`, `is_runnable_row`, `is_run_config_path`) | `lib/explorer/contextMenu.ts` | `tests/p6b_files.rs` (ca của `contextMenu.test.ts`) |
| `explorer::changes` (`ChangesScheduler`: máy trạng thái thuần, host đưa `now`, nhận `SchedulerAction`) | `lib/explorer/changesScheduler.ts` | `tests/p6b_files.rs` |
| `explorer::entry_name` (`check_entry_name`) | `packages/shared/src/entryName.ts` | `tests/p6b_files.rs` |
| `file_icons` (`file_icon_name`, `folder_icon_name`, `file_icon`, `folder_icon`, `open_directories`; bảng `file_icons/rules.tsv` sinh từ `fileIconRules.ts`) | `lib/explorer/fileIcons.ts`, `fileIconRules.ts` | `tests/p6b_files.rs` (ca của `fileIcons.test.ts`) |

Quyết định / lệch so với web:
- `toJson` sắp key object nên golden `flattenTree` (json) chỉ dùng doc có key đã sắp; test gốc có `'x y'` giữa `a` và `list` nên không spy ở `jsonTree.test.ts` (target `json_flat` chỉ chạy `golden/files.test.ts`).
- `hit_runs` / `replace_runs` dùng literal tự viết hoặc `js_re::Re` (không có `\p{L}`, không báo lỗi regex sai); chế độ `word` kiểm biên bằng `char::is_alphanumeric` sau khi match, không backtrack như lookaround JS.
- `build_request` nhận closure `dynamic` (uuid / timestamp do host cấp); golden dùng closure rỗng.
- YAML (`parseTree` format yaml) chưa port: không có crate yaml; `parse_json_tree` chỉ JSON.
- `is_mac` là tham số (golden dùng false).
- Phần 2 không có golden sinh từ vitest (ràng buộc không sửa `apps/web`, thiếu target trong `golden/targets.ts`); thay bằng unit test Rust chép ca từ vitest gốc. Muốn golden thì thêm target + adapter `golden_fns` ở WP sau.
- `js_re::Re` thêm cờ `m` (multiline `^` / `$`) và `is_match_chars`; `mask_secrets` cần `m`.
- `find_links` mô phỏng lookbehind của `LINK_RE` bằng tay (3 nhánh tiền tố đường dẫn); `is_loopback_url` không chuẩn hoá IPv4 rút gọn (`127.1`); `file_url_to_path` tự phân tích URL (host `localhost` thành rỗng, bỏ dot segment, giải mã % chặt).
- `explorer_menu` trả khoá i18n (`label_key`, `name_param`, `hint_key`), host gọi `t`; cờ `disk.move` của web đặt tên `movable`.
- `ChangesScheduler` không giữ timer / promise: host nhận `SchedulerAction` (`ArmTimer(ms)`, `CancelTimer`, `StartRead`) rồi gọi `timer_fired` / `read_settled`.
- Chưa port (treo): `navigation.ts` đã có `nav.rs`; hình học minimap (`CodeMinimap.vue`, không có nguồn thuần), `editor::{autosave, find, session, encoding, keys, pane_menu}` (nằm trong `CodeEditor.vue` / `FilePane.vue`), `markdown`, YAML của `parse_json_tree` (không có crate yaml), `bufferRows` / `selectionText` / `createFileLinkProvider` (gắn xterm).
