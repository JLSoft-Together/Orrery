# win-attach: dialog Đính kèm (`AgentTool::Attach`)

Model: `features/agent/prefill.rs::AttachSheet` (nguồn: `pick-files`, nút Dán / Ctrl+V nhận ảnh hoặc file copy từ Explorer, kéo thả). Khung sheet: `win-agent.md`.

- `ui/kit/sheet_thumb.rs`: model trả `files()` thì mỗi dòng (id = path) có ô `Size::THUMB`, nhận kéo thả (`dropped`) và Ctrl+V (act `paste`).
- `sync_thumbs` chạy sau mỗi `run`, giải mã nền tuần tự `vm/image_load.rs::thumbnail` (max 256 px), bỏ dòng / đóng dialog thì `drop_image`; không phải ảnh, ảnh lỗi hoặc quá giới hạn thì hiện icon file.
- `Root::drop_files` bỏ qua khi có dialog nên dialog phải tự nhận drop.
- Test `tests/attach_preview.rs`.
