# MAC-N3: Disk sunburst, dữ liệu agent, Files còn thiếu (mac, 2026-12-23)

Luật chung bắt buộc: `.planning/native-ui/mac-kit/rules.md`. Bản mẫu hành vi: `apps/win/src` (chỉ đọc). Kiểm từng mục trong code mac trước khi viết: mục nào đã có thì ghi "đã có" kèm file:line, không viết lại.
Không sửa `apps/win`, không sửa `apps/core` trừ `crates/ffi-swift`; cần đổi core chung thì ghi vào báo cáo.

## Việc
1. Biểu đồ sunburst trong bản đồ dung lượng (Windows có; dùng logic core-vm qua FFI). Có bản bảng thay thế cho VoiceOver, màu qua token, đổi kiểu xem như Windows.
2. Dữ liệu agent: kiểm `ccm:agentdata-*` (scan, clean, move, strip, undo, discard) đã nối thật chưa, thiếu thì làm; giữ luật confirm và hoàn tác của core.
3. Files: cây YAML / JSON, F12 tới định nghĩa khi đang chỉ xem, nút Dừng tìm kiếm dừng thật nếu core có kênh.
4. `ccm:pick-files`, `list-dir`, `open-path`, `project-root`, `dev-open-app`, `dev-variant`, `prompts-changed`, `awake-event`: đối chiếu chỗ Windows dùng, mac thiếu hành vi nào thì làm, đã có đường khác thì ghi "đã có".
5. MCP catalog: `unity`, `godot-editor`, `godot-funplay` nếu Windows có.
## Phạm vi
`FeatureDisk`, `FeatureFiles`, phần Devices của mục 4, bridge / Router extension liên quan.
6. `Router/FilesPane.swift`: nút "Chạy check của dự án" đang chiếm hẳn 1 hàng trống trong pane Files. Khi chưa có kết quả thì để thành nút icon trên header pane Files như Windows; chỉ hiện hàng khi đang chọn / đang chạy / có kết quả. Nút HTTP tương tự: đưa lên header, không thêm hàng.
