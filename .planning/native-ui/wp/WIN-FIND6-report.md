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
