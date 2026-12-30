# win-attach: dialog Đính kèm (`AgentTool::Attach`)

Model: `features/agent/prefill.rs::AttachSheet` (nguồn: `pick-files`, nút Dán / Ctrl+V nhận ảnh hoặc file copy từ Explorer, kéo thả). Khung sheet: `win-agent.md`.

- `ui/kit/sheet_thumb.rs`: model trả `files()` thì mỗi dòng (id = path) có ô `Size::THUMB`, nhận kéo thả (`dropped`) và Ctrl+V (act `paste`).
- `sync_thumbs` chạy sau mỗi `run`, giải mã nền tuần tự `vm/image_load.rs::thumbnail` (max 256 px), bỏ dòng / đóng dialog thì `drop_image`; không phải ảnh, ảnh lỗi hoặc quá giới hạn thì hiện icon file.
- `Root::drop_files` bỏ qua khi có dialog nên dialog phải tự nhận drop.
- Test `tests/attach_preview.rs`.
- Ảnh (hoặc file ảnh) dán bằng Ctrl+V thẳng vào pane agent: `term/clip.rs::paste` phát `TermEvent::Pasted` -> `workspace/ops.rs::keep_pasted` lưu theo tab vào `vm/pasted.rs::PastedImages` (max 50, mất khi đóng tab hoặc tắt app). Dialog mở ra liệt kê sẵn, nhãn "Đã gửi"; xoá trong dialog là xoá luôn khỏi danh sách của tab.
- "Chèn" khi không tick dòng nào chỉ chèn mục chưa gửi (`AttachSheet::chosen`); muốn chèn lại mục đã gửi thì tick.
