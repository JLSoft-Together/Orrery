# WIN-FIND6: mở nhanh file, tìm trong project, danh sách TODO (WP-08.P6.7 phần đọc)

- Mục tiêu: trong app Windows, gõ tên để mở file, tìm chữ trong cả project, xem TODO / FIXME. CHỈ ĐỌC đợt này.
- Spec: `SPEC-08a-feature-port-p4-p7.md` dòng QOP-001 đến 010, EXS, EXO, EXP-002 đến 007 (`rtk proxy rg -N "^\| (QOP|EXS|EXO|EXP)-"`). Nguồn web: `apps/web/src/features/files/components/{QuickOpen,ExplorerSearch,ExplorerTodo}.vue`.
- Có sẵn, dùng lại: `core_vm::search::{fuzzy_filter, parse_quick_open, highlight_runs}`, `core_vm::search_view::{search_rows, hit_runs}`, `core_vm::todo_view`, `core_vm::nav::push_recent`, `core_desk::preview::search::search` (có cờ huỷ), `host-core/src/preview/files.rs::list_files`; mẫu nối nguồn: `host-core/src/git_log.rs`, `vm/git_log.rs`, `vm/git_log_host.rs`. Kit `command`, `list`, `input`, `segmented`; `WorkspaceView::open_file`.
- Hành vi: Quick open Ctrl+Shift+P (kiểm trùng phím trước, trùng thì báo và chọn theo spec), `file:42` nhảy dòng, gần đây trước, max 200 kết quả, Ctrl+Enter mở nhóm phải, Esc xoá ô rồi mới đóng. Pane Files có tab Files / Search / TODO, nhớ tab; search có regex / match case / whole word / include, gom theo file, đóng mở nhóm, huỷ lượt cũ khi gõ tiếp, debounce 1 `Task` giữ trên view, báo khi bị cắt bớt; bấm kết quả mở đúng dòng. Không phải repo thì tab Search / TODO tắt kèm lý do.
- KHÔNG làm: replace, scripts (`>`), bookmark, outline, checks, tạo / đổi tên / xoá file.
- Hiệu năng: không IO trên thread UI, danh sách ảo hoá, không chạy khi pane ẩn, fuzzy trên repo lớn chạy nền.
- Phạm vi: `features/files/*`, feature mới `features/quickopen/*`, `vm/` file mới + `mod.rs` + `services.rs` + `prefs.rs` (Edit nhỏ), host-core module mỏng + `lib.rs`, `app/{commands,keymap,keymap_cmd,root_ops,root_tools,tools}.rs` (Edit nhỏ, đọc lại ngay trước khi sửa), i18n, `apps/win/tests/`. `app/root.rs` không thêm dòng. CẤM: `features/{changes,gitlog,launch}`, `Cargo.toml`, `Cargo.lock`.

## Nhật ký
- 2026-12-17 bước 1: XONG host-core/src/find.rs (+ `pub mod find;` trong lib.rs) và apps/win/src/vm/find.rs (trait FindSource, parse, join_rel, line_of, test). CHƯA đăng ký `pub mod find;` trong vm/mod.rs.
- Còn lại, theo thứ tự: vm/find_host.rs (cfg host), vm/find_sample.rs, vm/quick_open.rs (rank, path_runs, recent), vm/explorer_find.rs (SearchModel, TodoModel), vm/explorer_tabs.rs; sửa vm/mod.rs, vm/services.rs (field find), vm/prefs.rs (explorer_tab, quick_recent); features/files (explorer pane: tab Files/Search/TODO, registry), features/quickopen/*; app/keymap_cmd.rs (wsQuickOpen, wsSearch ra khỏi NO_OP), app/root_tools.rs (open_quick_open), app/tools.rs (set_find_source); i18n en+vi; tests/find_win6.rs; rustfmt + native-arch-check; WIN-FIND6-report.md.
- Chưa làm được, ngoài phạm vi: Ctrl+Enter mở nhóm phải (cần WorkspaceView::open_file_right), include-glob (SearchQuery không có), double-click giữ tab.
- bước 2: XONG vm/find_host.rs, vm/find_sample.rs; vm/mod.rs đã đăng ký find, find_host, find_sample, explorer_find, explorer_tabs, quick_open (3 file cuối CHƯA tạo, cây chưa compile được tới khi tạo).
- bước 3: XONG vm/quick_open.rs, vm/explorer_tabs.rs, vm/explorer_find.rs (có test). vm/mod.rs đủ module. Còn: services.rs (field find), prefs.rs, features/files, quickopen, app wiring, i18n, tests, report.
- bước 4: XONG services.rs (field find), prefs.rs (explorer_tab, quick_recent + sanitize). Còn: features/files, quickopen, app wiring, i18n, tests, report.
- bước 5: XONG features/files/registry.rs, features/files/explore.rs (chưa nối: mod.rs, view.rs field explore, render). Còn explore_render.rs.
- bước 6: XONG features/files/explore_render.rs, mod.rs, view.rs/render.rs nối (field explore, side_panel). Còn: features/quickopen/*, features/mod.rs đăng ký, app wiring (keymap_cmd, root_tools, tools.rs), i18n, tests, report.
- bước 7: XONG features/quickopen/{mod,view,render}.rs, features/mod.rs. Còn: app wiring (keymap_cmd, root_tools open_quick_open, tools.rs set_find_source + registry), i18n, tests, report.
- bước 8: XONG wiring app/keymap_cmd.rs (wsQuickOpen, wsSearch), app/root_tools.rs (open_quick_open, on_quick_open, open_search_here), app/tools.rs (find source, registry, wanted search). Còn: i18n en+vi, tests/find_win6.rs, rustfmt, arch-check, report.
- bước 9: XONG i18n en+vi (files.tab.*, files.search.*, files.todo.*, find.err.*, quick.*), JSON parse OK. Còn: tests/find_win6.rs, rustfmt, arch-check, audit, report.
- bước 10: XONG tests/find_win6.rs (13 test gpui, CHƯA CHẠY). Còn: rustfmt, arch-check, audit, report.
