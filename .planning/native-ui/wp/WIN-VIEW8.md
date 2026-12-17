# WIN-VIEW8 (WP-08.P6.8, phần chỉ đọc, nửa Win)

- Mục tiêu: tab Files của app Windows xem được đúng loại file: ảnh, markdown có định dạng, cây JSON / YAML, và báo rõ khi file quá lớn, nhị phân, mất, bị chặn quyền. KHÔNG có sửa / lưu / HTTP / blame / gửi selection trong gói này.
- Spec: `SPEC-08a-feature-port-p4-p7.md` dòng FPN-001 (trừ chấm dirty), FPN-007, 009, 010, 011, 021, 027, 032; MDV-001, 002, 003, 005; JSN-001..007; ACC-001..003.
- Có sẵn, phải dùng: `core-vm/src/{markdown,json_tree}.rs`, `core-vm/src/file_links/`, `core-vm/src/editor/`, `core-syntax`; đọc file qua kênh `ccm:*` của core-desk (có kiểm root và quyền), không đọc thẳng đĩa từ UI; `apps/win/src/vm/{files,channels}.rs`; `apps/win/src/features/files/{view,render,tree,explore}.rs`. Bộ lọc, hàng ảo hoá, banner, menu: kit.
- Phạm vi: `apps/win/src/features/files/**`, file mới `apps/win/src/vm/file_view.rs`, i18n p11 (key `files.*`), test mới `tests/files_view8.rs`, cảnh trong `tests/scene_support/tools.rs` + `scenes.json` (agent khác cũng thêm vào 2 file này: đọc lại ngay trước khi sửa, Edit nhỏ). Cấm: `features/gitlog/**`, `features/changes/**`, `ui/kit/diff*`, `app/**` (cần nối thì ghi report), `vm/prefs.rs`.
- An toàn: link trong markdown chỉ mở http(s) bằng trình duyệt hệ thống sau khi bấm, đường dẫn tương đối mở trong app và phải nằm trong root, không bao giờ chạy file; HTML thô hiện như chữ; ảnh từ xa không tải; chữ từ file không vào log.
- Hiệu năng: đọc, parse markdown / JSON, giải mã ảnh chạy nền; đổi file nhanh thì kết quả cũ về muộn bị bỏ; có max kích thước ảnh giải mã; file mở đã lâu không giữ nhiều bản.
- Tiêu chí: từng mã spec ở trên ĐẠT / CHƯA; phím và focus; 2 ngôn ngữ; đường nối tới app thật chỉ rõ file:line; ảnh 5 cảnh đã tự xem (ảnh, markdown, json tree, quá lớn, nhị phân), theme tối và sáng.
- Test: `--lib features::files`, `--lib vm::file_view`, `--test files_view8`, `--test find_win6`, `--test arch`.
- Model: sonnet. Nhìn thấy được: có. Report: `WIN-VIEW8-report.md`.

## Nhật ký
- 17/12 Trạng thái lỗi: `vm/file_view.rs` (đọc qua `ccm:read-file`, parse kind), `states.rs` (binary, quá lớn + "Mở bằng editor ngoài" qua `ccm:open-path`, bị chặn quyền + nút cấp quyền qua `ccm:request-access` chỉ khi bấm, probe `ccm:project-root` phân biệt chặn thật với cổng chưa sẵn sàng). Test: `--lib vm::file_view`, `--test files_view8`.
- 17/12 Ảnh: `probe_image` đọc header, max 32 MiB / 24 MP / svg 2 MiB, vẽ bằng `gpui::img(PathBuf)` fit khung; ảnh lớn hiện trạng thái giới hạn.
- 17/12 Markdown: `core_vm::markdown::layout` + `md_view.rs`, link tương đối được viết lại qua `rewrite_relative_links` rồi giải trong root (`link_action`); chỉ http(s) mở trình duyệt.
- 17/12 JSON/YAML: `json.rs` (JsonDoc trên `core_vm::json_tree`), `yaml.rs` (tự viết, tập con, lỗi thì quay về Code kèm lý do), `json_view.rs` (tree ảo hoá, phím, copy path, lọc khóa).
- 17/12 (agent 3) A1 + A4: `yaml.rs` viết lại trên `granit-parser` (đọc theo sự kiện, dựng cây bằng stack riêng), max 100 tầng, max 500.000 giá trị; anchor / alias / tag / `<<` / nhiều document / khóa trùng báo lỗi. Đỏ trước: file `[` x 1 MiB làm tiến trình test chết vì STACK_OVERFLOW.
- 17/12 (agent 3) A2 + A9: bỏ `rewrite_relative_links` và host giả; `core-vm` có `layout_local` (`chat/link_local.rs`) giữ href như trong file, giải link lúc bấm ở `vm/doc_links.rs`. Parser inline chung đổi sang nhớ kết quả tìm kiếm, kết quả bản web không đổi (so 400.000 chuỗi ngẫu nhiên với bản cũ).
- 17/12 (agent 3) A3: `vm/image_load.rs` tự giải mã, không qua asset cache của gpui; ảnh động max 48 MP cộng dồn, quá thì hiện khung đầu; SVG qua resvg với resolver đóng (không đọc file), vẽ max 2048 px.
- 17/12 (agent 3) A5 + LOW: `preview_of` giữ đủ chữ số ngoài miền an toàn; `parsed.rs` ghi chú khóa trùng và số bị làm tròn.
- 17/12 (agent 3) A6 + A7: kiểm `token` ở `ask_access` và `open_external`; test kết quả về muộn gọi thẳng `land` theo thứ tự mới rồi cũ.
- 17/12 (agent 3) A8: markdown vẽ theo hàng ảo hóa (`md_rows.rs` + `gpui::list`).
- 17/12 (agent 3) B10: `vm/file_list.rs` + `browse.rs` liệt kê qua `ccm:list-dir`.
- 17/12 (agent 3) B11: `ccm:preview-changed` vào `FORWARDED`; `watch.rs` giữ đúng 1 thư mục, nạp lại khi nội dung đổi.
- 17/12 (agent 3) Chạy lại cả gói: 47 test tích hợp + 72 test lib + 461 test core-vm pass, clippy sạch, chụp 10 ảnh (xem 5). Report đã thay.
