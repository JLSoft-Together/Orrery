# WIN-FIND6 report: PARTIAL (CHƯA COMPILE, CHƯA CHẠY TEST)

## Đã đổi
- Mới: `host-core/src/find.rs` (+ `pub mod find;` trong lib.rs), `vm/{find,find_host,find_sample,quick_open,explorer_find,explorer_tabs}.rs`, `features/files/{explore,explore_render,registry}.rs`, `features/quickopen/{mod,view,render}.rs`, `tests/find_win6.rs`.
- Sửa nhỏ: `vm/mod.rs`, `vm/services.rs` (field `find`), `vm/prefs.rs` (`explorer_tab`, `quick_recent`, sanitize), `features/mod.rs`, `features/files/{mod,view,render}.rs` (field `explore`, `side_panel`, `tree_panel` pub(super)), `app/keymap_cmd.rs` (wsQuickOpen, wsSearch ra khỏi NO_OP, Handler::QuickOpen/Search), `app/root_tools.rs` (open_quick_open, on_quick_open, open_search_here), `app/tools.rs`, `i18n/{en,vi}.json` (+31 key, JSON parse OK).

## Tiêu chí (viết test sẵn, chưa chạy)
- Quick open Ctrl+Shift+P, bấm lại đóng: có test (root_toggles...). Không trùng phím: chỉ đọc code (defaults.rs).
- `file:42`, gần đây trước, max 200, Esc xoá rồi đóng, Up/Down vòng, PageUp/Down 8, Enter mở: có test.
- Ctrl+Enter: chỉ phát cờ `right`; mở nhóm phải CHƯA LÀM (cần `WorkspaceView::open_file_right`, ngoài phạm vi; hiện mở như Enter).
- Tô sáng tiếng Việt và surrogate: có unit test. Fuzzy chạy nền (background_spawn + token): chỉ đọc code.
- Recent 20 file theo root, tối đa 20 root, lưu prefs: có unit test.
- Trạng thái chưa có root / lỗi / không khớp: có test; đang tải (shimmer): chỉ đọc code.
- Tab Files/Search/TODO: unit test logic tab; nhớ tab qua prefs: chỉ đọc code. Không phải repo tắt tab kèm lý do: có test.
- Search: debounce 250ms (1 Timer), huỷ lượt cũ (cờ AtomicBool + token), regex/case/word, gom file, đóng mở, báo cắt, lỗi regex: có test. Click mở đúng dòng: có test (open_hit).
- TODO: quét khi mở tab, chip tag + đếm, refresh, tóm tắt: có test.
- Alt+Shift+F (EXP-007): chỉ đọc code (registry + want_search + AppToolPanes::create).
- CHƯA LÀM: include-glob (SearchQuery không có trường), double-click giữ tab, select-all ô tìm khi vào view. Phím trái/phải trên tab: chỉ đọc code.

## Điểm nghi ngờ khi compile
- `explore_render.rs`: ElementId từ `(&'static str, usize)`; `tooltip` trên Stateful; `kit::filter_chip` label `&'static str`.
- `explore.rs`: `Timer::set` closure; `Focusable` cho `Entity<TextInput>`.
- `quickopen/render.rs`: `ClickEvent::modifiers()`, `capture_key_down`.
- `registry.rs`: `cx.default_global`, `WeakEntity::upgrade`.
- `root_tools.rs`: let-chain trong `open_search_here`.
- Tests: `cx.executor().advance_clock`, `add_window_view` trả `&mut VisualTestContext`.
- rustfmt --check: diff chỉ xuống dòng ở `find_sample`, `explorer_find`, `explore_render`, `quickopen/render`, `host-core/find.rs` (chưa ghi). native-arch-check: không vi phạm mới (chỉ ui-base generated.rs cũ).
- Lệnh test: `cargo test -p host-core find`; trong apps/win: `cargo test --lib vm::` và `cargo test --test find_win6`.

## Ngoài phạm vi
`WorkspaceView::open_file_right`; `.code_index` (main). Dòng index đề xuất: `win-find.md`: QuickOpenView, ExplorePane, FindSource (host + sample).
Commit đề xuất: feat(win): quick open, project search and TODO list in Files pane (WIN-FIND6)

## Vòng 2: sửa review (đã compile, chạy thật)
Kết quả: host-core `find` 10 ok; core-desk `search` 5 ok; apps/win `vm::` 290 ok, `features::` 275 ok, `find_win6` 18 ok, `arch` 5 ok.
- M1 (git -i không gập Unicode do LC_ALL=C): REVIEW SAI về nguyên nhân, không sửa. Tái hiện bằng git 2.45 thật: `-F -i 'đăng'` khớp `Đăng` ở cả LC_ALL=C lẫn en_US.UTF-8; chỉ regex nhiều nhánh `-E 'đăng|ĐĂNG'` mới không gập, và cũng sai y hệt khi không đặt LC_ALL, nên đổi env không giúp. Test khoá: host-core `find::tests::case_insensitive_fixed_search_folds...`.
- M2 (ép tab ghi đè pref): `explore.rs::apply_tab(persist=false)` cho đường settle. Test `a_forced_tab_change_outside_a_repo_keeps_the_saved_tab_preference`.
- M3 (focus mất ngoài repo): `root_tools.rs::open_search_here` kiểm `is_repo` nền, ngoài repo báo toast `files.search.noRepoToast`, trong repo mới `show_search_tab`. Chỉ đọc code (toast), không có test gpui.
- L4 (reveal chồng): `view.rs` `reveal_token`. Test `the_last_of_two_quick_reveals_wins`.
- L5 (find nhảy khỏi dòng đích): `view.rs::run_find(scroll=false)` khi `target` đặt. Test `opening_a_hit_keeps_the_target_line...` chỉ kiểm target và match, không đo vị trí cuộn.
- L6 (cột byte vs UTF-16): `core-desk/preview/search.rs::parse_grep`, ASCII giữ nguyên. Test `columns_are_converted_from_bytes_to_utf16...` (cả ca ASCII).
- L7 (task fuzzy cũ): `quick_open::rank_unless` + cờ huỷ trong `quickopen/view.rs`; huỷ chỉ chặn task chưa chạy. Test `a_cancelled_rank_does_nothing...`, `fast_typing_in_quick_open_keeps_only_the_last_result`.
- L8 (Ctrl+Enter): `Layout::open_tool_right` (layout_ops.rs), `WorkspaceView::open_file_right` (view.rs), `root_tools.rs::on_quick_open`. Test 5 case `layout_ops::right_tests`; cấp WorkspaceView/Root không có test.
- L9 (same_path phân biệt hoa thường): REVIEW SAI, `core_vm::nav::norm` đã lowercase; test sẵn `recent_is_per_root_capped_and_case_insensitive`.
- L10: `host-core/find.rs::files` lọc file không còn trên đĩa và gitlink. Test `deleted_files_and_submodule_entries_are_not_listed`.
- L11: `app/tools.rs::open_source` toast `files.gone` khi file mất. Chỉ đọc code.
- L12: `explore.rs::ensure_todo` quét lại khi đổi sang tab TODO. Test `reopening_the_todo_tab_scans_again`.
