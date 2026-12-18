# ORCA-FIX11C: Files theo Orca (git status, icon loại file, markdown, editor 14/19, header hẹp) (lệch còn lại của OP7, OP11B)

Nguồn: `wp/ORCA-OP7-report.md` mục "Con lech Orca" và "CHUA KIEM", `wp/ORCA-OP11B-report.md`; `SPEC-12b-orca-vung.md`. Orca chỉ đọc: `FileExplorerRow`, `markdown-preview.css`, `QuickOpen.tsx`.

1. Cây Files: chữ trạng thái git bên phải hàng (10/600, màu theo trạng thái, kèm chữ), icon theo loại file, hover hàng đang chọn. Kết quả tìm dùng `parts::Files::FIND_*` (24 / 28 / 20).
2. Markdown preview của Files theo `markdown-preview.css`: bảng (viền, đệm, hàng đầu đậm, không tràn ngang: bảng rộng thì cuộn trong khối), code block, quote. `ui/kit/markdown.rs` dùng cho chat: chỉ đổi nếu chat không đổi hành vi (test chat giữ xanh).
3. `ui/kit/code_editor.rs` chữ 14 / dòng 19 như viewer (OP11B đã đổi viewer); kiểm cột gutter 44 với chữ 14.
4. Header Files khi cửa sổ hẹp: nút tìm / wrap không bị đẩy ra ngoài (h 32, ô nhập vừa); thanh cuộn editor 14, padding trên editor 6.

- Test cho từng mục (bỏ dòng sửa thì đỏ). Chụp `shell-files`, `win-files-markdown`, `win-files-search`, `win-files-json`, `win-quickopen` ra `.jin/shots-fix11c/` (bỏ `SHELL`, `ORRERY_SCENES_THEMES=neutral-dark,neutral-light`), tự xem.
- Phạm vi: `apps/win/src/features/{files,quickopen}/**` (trừ hàm khởi tạo / sự kiện FIX11A có thể thêm ở `mod.rs` / `view.rs`: nếu cùng file thì chỉ sửa phần render), `apps/win/src/ui/kit/{markdown,md_*,code*,editor*,tree,minimap}*`, `ui/icons.rs` + `assets/icons/` (dùng chung với FIX11B: chỉ thêm biến thể), test mới, i18n chỉ thêm khoá. Cấm `features/workspace/**`, `app/**`, `vm/prefs.rs`, `features/{changes,gitlog}/**`, `ui/kit/{log_graph,split_diff*,diff_line}*`, `host-core/**`, `core-desk/**`, `apps/shell`, `apps/web`.
- Luật: `wp/_win-rules-1217c.md`, cargo `-j 2`. Clippy sạch. File ≤ ~400 dòng.
- Model: sonnet. Report: `ORCA-FIX11C-report.md`.
