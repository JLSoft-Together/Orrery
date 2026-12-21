# core-vm Files P6 (WP-02.21)

Hàm thuần, không IO, port từ web cũ đã bỏ; golden JSON cố định, adapter `tests/golden_fns/p6.rs`.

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
- YAML: xem mục WP-02.21 cuối file (`parse_tree`).
- `is_mac` là tham số (golden dùng false).
- Phần 2 đã có golden handwritten (xem mục cuối file).
- `js_re::Re` thêm cờ `m` (multiline `^` / `$`) và `is_match_chars`; `mask_secrets` cần `m`.
- `find_links` mô phỏng lookbehind của `LINK_RE` bằng tay (3 nhánh tiền tố đường dẫn); `is_loopback_url` không chuẩn hoá IPv4 rút gọn (`127.1`); `file_url_to_path` tự phân tích URL (host `localhost` thành rỗng, bỏ dot segment, giải mã % chặt).
- `explorer_menu` trả khoá i18n (`label_key`, `name_param`, `hint_key`), host gọi `t`; cờ `disk.move` của web đặt tên `movable`.
- `ChangesScheduler` không giữ timer / promise: host nhận `SchedulerAction` (`ArmTimer(ms)`, `CancelTimer`, `StartRead`) rồi gọi `timer_fired` / `read_settled`.
- Chưa port (treo): `bufferRows` / `selectionText` / `createFileLinkProvider` (gắn xterm). `navigation.ts` đã có `nav.rs`; phần còn lại xem mục dưới.

## WP-02.21 phần còn lại (2026-12-21, B16D)

- `editor::encoding`: `detect_bom`, `decode_text` (UTF-8 / UTF-8 BOM / UTF-16 LE / BE; từ chối NUL, lẻ byte, surrogate lỗi; trả text đã về LF + `LineEnding` + `mixed_endings`), `encode_text` (ghi lại đúng BOM + line ending), `detect_line_ending`. Chưa có consumer: `edit_block` vẫn chặn `invalid_utf8`; host muốn mở UTF-16 / BOM thì gọi `decode_text` trước.
- `editor::session::EditorSession`: dirty theo revision, `AUTOSAVE_DELAY_MS` 1500, `due_in` / `should_save` / `begin_save` / `finish_save` (bỏ kết quả cũ; lưu lỗi thì `failed` đến lần `edit` kế), `needs_resave`. Host giữ timer.
- `editor::minimap`: `bands` (max 240, tone removed > added > matched), `fits`, `line_at_fraction`, `visible_range`; chép từ `MinimapModel` của mac để win dùng chung.
- `json_tree::parse_tree(format, text)`: JSON hoặc YAML (`serde_norway` 0.9.42), input max 2 MiB, độ sâu max 64; `parse_yaml_tree` lỗi khi nhiều document; alias bomb bị serde_norway chặn.
- Bỏ: find (win có `FindCursor`, mac dùng NSTextView, bản web là CodeMirror nên không có logic riêng), keys (đã có `edit_block::is_*_key`), pane_menu (đã có `derive/pane_menu.rs` + `workspace/pane_menus.rs`).
- Golden handwritten (output bless từ Rust): `editor_colors`, `editor_outline`, `editor_send`, `file_links`, `file_icons`, `explorer_misc`, `editor_encoding`, `editor_session`, `editor_minimap`, `parseTree` trong `json_tree`; dispatch `tests/golden_fns/p21.rs`.
