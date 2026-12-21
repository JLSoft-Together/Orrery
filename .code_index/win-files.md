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
- W5 sửa / lưu (G10): `edit_model.rs` thuần (`DiskView`, `block_of` = `core_vm::editor::edit_block`, `disk_action`, `save_outcome`, `grammar_of`, `outline_of`), `edit.rs` (`EditState` giữ `Entity<CodeEditor>` + `EditorSession` + mtime đã biết; `begin_edit` đọc `ccm:read-file` lấy mtime / `invalidUtf8`, `save` -> `ccm:file-write {path,text,expectedMtime}`, core ghi lại BOM + line ending, `conflict_*`, `guard_leave` chặn đổi file khi dirty), `edit_render.rs` (dải trạng thái, banner conflict / lỗi / rời file, editor + `Minimap` + panel phải). Không autosave. `start_load` đi qua `leave_for_open`; `on_event` gọi `edit_disk_changed` (chỉ khi không đang lưu).
- W5 review fix (`edit_guard.rs`): `read_disk` lỗi tạm thử lại 1 lần sau 300 ms rồi mới `Gone`, tín hiệu đĩa sau đó tự gỡ `Gone`; `Gone` thì nút thành "Lưu lại" = `ccm:create-entry` rồi `ccm:file-write` không `expectedMtime` (core `write_text_file` cần file có sẵn); `leave_save` bị conflict chặn thì hiện `leave_blocked`; `conflict_reload|keep` chỉ mở confirm (`Confirm`, nêu tên file), `confirm_accept` mới làm; minimap debounce 400 ms + tính nền (`refresh_mini`, `minimap_of`); `start_trash` file dirty bị chặn (`files.entry.dirty`). Test `files_w5_guard.rs`.
- W5 tạo / đổi tên / xoá (`entry.rs`, `entry_render.rs`): `check_entry_name` + `explorer_key` của core; kênh `ccm:create-entry|rename-entry|trash-entry` (core xoá vào thùng rác); form tên inline + thanh confirm ở cột cây, menu chuột phải (`kit::context_menu`), sau khi xong `resync` thư mục cha. Đổi tên file đang dirty bị chặn (`files.entry.dirty`).
- W5 outline (`outline.rs`): `core_vm::editor::outline` chạy nền (token + debounce 400 ms khi gõ); hiện cho viewer lẫn editor; `right_panels` gom outline + HTTP.
- W5 HTTP (`http.rs`, `http_model.rs`, `http_render.rs`): chỉ `.http` / `.rest`; `parse_http_file` nền (debounce 300 ms), env từ `http-client.env.json` + `.private.env.json` tìm lên 8 cấp, `build_request` (thiếu biến thì không gửi), `ccm:http-send` / `ccm:http-cancel` chỉ sau click, header nhạy cảm che `MASK`. Core hỏi host trước khi gửi tới host lạ (`preview.confirm`). Test `tests/files_w5.rs`, `files_w5_http.rs`, kit `files_w5_kit/` (14 ca) + unit trong `edit_model` / `entry_model` / `http_model`, catalog `i18n/w5`.
- Orca FIX10B: tab TODO 1 hàng (All + 1 thẻ + menu `...`), refresh nằm ở dòng trạng thái (`apps/win/src/features/files/explore_render.rs::todo_panel`, `todo_status`). Trạng thái trống dùng `kit::empty_state` (`apps/win/src/features/files/states.rs`, vòng 48). Test `apps/win/tests/fix10b_forms.rs`.
- Orca OP7: hàng cây 26, toolbar 28, header editor 32, thang heading markdown: `features/files/look.rs` (`tree_row`, `tree_toolbar`, `editor_head`, `heading_scale`). Test `files_orca7.rs`.
- Orca FIX11C: chữ trạng thái git trên cây `apps/win/src/features/files/marks.rs` (`GitMarks`, nạp ở `explore.rs::load_marks`), icon theo loại file `kind.rs`, kết quả tìm dùng `gpui::list` (file 28 / match 20), markdown bảng / code cuộn ngang trong khối (`md_view.rs`, `Doc.tables`). Test `files_fix11c.rs`.
- FIX12C: `marks.rs::MarksGate` gộp git status (không chạy chồng); `md_inline::shown_upper` + `inline_cased` cho tiêu đề bảng in hoa, giữ offset; màu M / D qua `FileMark::modified/deleted` (`ui/tokens/parts_doc.rs`). `kind.rs::file_icon` gọi `Icon::for_file`.
