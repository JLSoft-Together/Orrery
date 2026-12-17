# Review WIN-FIND6 + phần main tự sửa (sonnet, chỉ đọc, 17/12 tối): 0 HIGH, 3 MED, 9 LOW

- M1 `core-desk/src/preview/exec.rs` GIT_ENV `LC_ALL=C` + `preview/search.rs:81` (nghi ngờ): `git grep -i` chỉ gập ASCII, `đăng` không khớp `Đăng`, trong khi `hit_runs` gập Unicode. Kiểm bằng git thật trước; chỉ đổi env của lệnh grep.
- M2 `features/files/explore.rs:113-128`: mở thư mục không phải repo ép tab về Files và ghi đè pref `explorer_tab`. Tab bị ép chỉ đổi state, không ghi prefs.
- M3 `app/root_tools.rs:245-262` `open_search_here`: ngoài repo thì focus vào ô không render, mất focus, không báo. Kiểm `enabled` trước, báo lý do bằng toast.
- L4 `features/files/view.rs` `reveal` liên tiếp có thể mở file cũ sau cùng: thêm token.
- L5 `features/files/view.rs`: ô find trong file đang có chữ thì nhảy tới dòng bị kéo sang match. Không `scroll_to_match` khi `target` đang đặt.
- L6 `core-desk/src/preview/search.rs:61-64`: `--column` là byte, code cắt như UTF-16; dòng tiếng Việt dài bị cắt lệch.
- L7 `features/quickopen/view.rs::refilter`: mỗi phím một task fuzzy 50k file, task cũ vẫn chạy. Thêm cờ huỷ.
- L8 Ctrl+Enter mở nhóm phải: chưa làm, cần `WorkspaceView::open_file_right`.
- L9 `vm/quick_open.rs` `same_path` phân biệt hoa thường; trên Windows `D:\Work` khác `d:\work`.
- L10 `host-core/src/find.rs`: danh sách gồm file đã xoá và submodule. Lọc.
- L11 `app/tools.rs::source_at`: F4 trên file đã xoá thì im lặng. Báo toast.
- L12 `explore.rs::ensure_todo`: TODO chỉ quét 1 lần. Quét lại khi mở lại tab.
