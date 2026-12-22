# MAC-N4: soát phần chưa đối chiếu với Windows rồi vá (mac, 2026-12-23)

Luật chung bắt buộc: `.planning/native-ui/mac-kit/rules.md`. Không sửa `apps/win`, không sửa `apps/core` trừ `crates/ffi-swift`.

## Bước 1: đối chiếu (đọc code, không đoán)
Với từng mảng: liệt kê hành vi người dùng thấy được ở `apps/win/src`, tìm bản mac, ghi có / thiếu / lệch kèm `file:line` hai bên vào `.planning/native-ui/GAP-mac-round2.md` (max 200 dòng).
1. Terminal: tìm trong pane, dấu lệnh (marks), Ctrl+R lịch sử lệnh, link, menu chuột phải, copy / dán ảnh, kéo thả file, broadcast, composer, zoom chữ, khôi phục pane, đánh thức pane từ điện thoại / MCP.
2. Rail, Quỹ đạo, Inbox, bảng theo dõi: lọc, ghim, nhóm, trả lời, snooze, clash, tài nguyên pane, "Chặn lần sau".
3. History, Usage: tìm prompt, xem lại session, xuất, tool không dùng, resume, giới hạn, giá.
4. Settings: mọi trang và mọi công tắc; phím tắt (đổi phím); công tắc nào có mà không có chỗ dùng.
5. Launch, palette, thông báo, menu bar, status bar, cửa sổ gọn, link `agent-monitor://`.
6. Dev tools trong app (panel devtools / bộ công cụ thiết bị).
Index mac có dòng cũ ghi "chưa có" mà thật ra đã làm: tin code, sửa dòng index sai gặp phải.

## Bước 2: vá
Xếp thứ tự theo mức hay dùng hằng ngày, làm lần lượt từ trên xuống, xong hẳn (code + test) mới sang mục sau. Mục cần đổi core chung, hoặc chỉ có nghĩa trên Windows: ghi lý do, bỏ qua.
Phạm vi: mọi Feature trừ `FeatureDisk`, `FeatureFiles`, `Router/FilesPane.swift`, MCP catalog, phần Devices trong `FeatureRun` (agent khác đang sửa).
