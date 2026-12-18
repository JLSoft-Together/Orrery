# ORCA-FIX11B: hàng file Changes, cung graph Git log, hàng file trong commit (lệch còn lại của OP6)

Nguồn: `wp/ORCA-OP6-report.md` mục "Con lech Orca"; `SPEC-12b-orca-vung.md`. Orca chỉ đọc: `uncommitted-entry-row.tsx`, `git-history-graph-svg.tsx`, phần hàng file trong commit của git history.

1. Hàng file Changes theo Orca: icon loại file đầu hàng, tên + thư mục muted 11, nút stage / discard chỉ hiện khi rê chuột hoặc hàng đang chọn / focus bàn phím (vẫn bấm được bằng bàn phím). Cao 24 giữ nguyên.
2. Graph Git log: đường nối giữa cột là cung tròn r5 + đoạn ngang như Orca thay bezier 8 bước; thêm node boundary incoming / outgoing khi nhánh ra / vào ngoài vùng đang vẽ.
3. Hàng file trong commit (py4, pl36, nền muted 20%, vạch trái 1), thẻ ghi chú rộng 420, vùng chọn ghi chú ring 38%.
4. Kết nối gutter 2 cột của split diff dùng màu diff nhạt như Orca thay `diff_add/diff_del` toàn phần.

- Test cho từng mục (bỏ dòng sửa thì đỏ); sửa kỳ vọng test cũ nếu cần, ghi lý do. Chụp `win-changes-stash`, `win-gitlog`, `git-log`, `win-diff-split` ra `.jin/shots-fix11b/` (bỏ `SHELL`, `ORRERY_SCENES_THEMES=neutral-dark,neutral-light`), tự xem.
- Phạm vi: `apps/win/src/features/{changes,gitlog}/**` (trừ hàm khởi tạo / sự kiện mà FIX11A có thể thêm ở `mod.rs` / `view.rs`: nếu cần sửa cùng file thì chỉ sửa phần render), `apps/win/src/ui/kit/{log_graph,split_diff*,diff_line}*`, `ui/icons.rs` + `assets/icons/` nếu cần icon loại file (dùng chung với FIX11C: chỉ thêm biến thể, không đổi tên cũ), test mới, i18n chỉ thêm khoá. Cấm `features/workspace/**`, `app/**`, `vm/prefs.rs`, `features/files/**`, `ui/kit/{markdown,code_editor}*`, `host-core/**`, `core-desk/**`, `apps/shell`, `apps/web`.
- Luật: `wp/_win-rules-1217c.md`, cargo `-j 2`. Clippy sạch. File ≤ ~400 dòng.
- Model: sonnet. Report: `ORCA-FIX11B-report.md`.
