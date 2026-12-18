# win-files: xem file (`apps/win`, WIN-VIEW8) và quyền file (WIN-ACCESS9)

| File | Vai trò |
|---|---|
| `apps/win/src/vm/file_view.rs::read_view` | Đọc qua `ccm:read-file`; có hub thì KHÔNG đọc thẳng đĩa |
| `apps/win/src/vm/file_list.rs` | Liệt kê qua `ccm:list-dir` |
| `apps/win/src/vm/doc_links.rs::link_action` | Giải link markdown lúc bấm: http(s) ra ngoài, tương đối phải trong root, còn lại bỏ |
| `apps/win/src/vm/image_load.rs` | Giải mã ảnh ở nền, giới hạn pixel x frame; SVG không đọc file / mạng |
| `apps/win/src/features/files/load.rs` | Nạp có token, bỏ kết quả muộn, gỡ ảnh cũ |
| `apps/win/src/features/files/yaml.rs` | YAML trên `granit-parser`, max 100 tầng, 500.000 giá trị; mơ hồ thì báo lỗi |
| `apps/win/src/features/files/md_rows.rs` | Markdown ảo hoá |
| `apps/win/src/features/files/watch.rs::FolderWatch` | `ccm:watch` / `ccm:unwatch`, nghe `ccm:preview-changed` |
| `apps/win/src/features/settings/access.rs` | Công tắc toàn quyền, quên thư mục; kênh ở `vm/file_access.rs` |

- File mở ra là dữ liệu không tin cậy: parser đệ quy phải có max độ sâu (tràn stack ở thread nền vẫn tắt cả app).
- `core_vm::markdown` mặc định chỉ nhận link web; link tương đối chỉ qua `layout_local`.
- Chọn chép chữ: `features/files/select.rs` (`FileSel`, dùng chung code + markdown), `md_select.rs` (dò vị trí bằng `TextLayout`), `md_inline.rs`, kit `code_select.rs` (dòng dài chỉ hiện 2000 byte, chép vẫn đủ). Cây tự cập nhật: `tree_sync.rs` (`plan` + `apply`, một watch ở gốc cây, chỉ nạp lại thư mục đang mở có đổi; không có sự kiện trong `node_modules`, `.git`, `build`).
- Chưa có: sửa / lưu.
- Orca FIX10B: tab TODO 1 hàng (All + 1 thẻ + menu `...`), refresh nằm ở dòng trạng thái (`apps/win/src/features/files/explore_render.rs::todo_panel`, `todo_status`). Trạng thái trống dùng `kit::empty_state` (`apps/win/src/features/files/states.rs`, vòng 48). Test `apps/win/tests/fix10b_forms.rs`.
- Orca OP7: hàng cây 26, toolbar 28, header editor 32, thang heading markdown: `features/files/look.rs` (`tree_row`, `tree_toolbar`, `editor_head`, `heading_scale`). Test `files_orca7.rs`.
- Orca FIX11C: chữ trạng thái git trên cây `apps/win/src/features/files/marks.rs` (`GitMarks`, nạp ở `explore.rs::load_marks`), icon theo loại file `kind.rs`, kết quả tìm dùng `gpui::list` (file 28 / match 20), markdown bảng / code cuộn ngang trong khối (`md_view.rs`, `Doc.tables`). Test `files_fix11c.rs`.
- FIX12C: `marks.rs::MarksGate` gộp git status (không chạy chồng); `md_inline::shown_upper` + `inline_cased` cho tiêu đề bảng in hoa, giữ offset; màu M / D qua `FileMark::modified/deleted` (`ui/tokens/parts_doc.rs`). `kind.rs::file_icon` gọi `Icon::for_file`.
