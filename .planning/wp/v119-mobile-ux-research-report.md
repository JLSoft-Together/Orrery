# Báo cáo v119 research app điện thoại

- Nghiên cứu: `.planning/RESEARCH-v119-mobile-ux.md` (hiện trạng có số đo, 12 đề xuất, mục Bỏ / ẩn 12 dòng).
- Trang: `docs/research/v119-mobile/index.html` (1 file 300 KB, font + 4 ảnh nhúng, dark/light, wireframe Trước / Sau, ô chọn + Xuất / Copy). check.py ĐẠT.
- Ảnh Codex: có 4/4 (`docs/research/v119-mobile/img/*.webp`, gốc PNG ở `gen/out/`). Riêng `machine-sheet`: danh sách mờ phía sau Codex vẽ thành app nhắn tin, đã ghi chú dưới ảnh.
- Top 5: (1) Mở thẳng Hộp thư, đổi máy bằng pill, S; (2) Trả lời ngay trên dòng "Chờ bạn" (≤ 3 nút + Hoàn tác, nằm trong ngoại lệ 6), M; (3) Header Hộp thư còn 2 nút, bỏ chữ "Hộp thư" 30px, S; (4) Dòng hộp thư sạch: ẩn project trùng tên, strip markdown, S; (5) Header chat gọn: terminal vào "...", context từ 70%, S.
- Phát hiện đáng chú ý: icon spike (bench) hiện ở bản release (`main.dart:195`); "Xem terminal" trùng 3 chỗ, "Shell mới" trùng 3 chỗ; cài đặt rải 3 nơi; `rowLastText` không strip markdown.
- Đo: 34.823 dòng Dart, 28 Page, 33 chỗ mở route / sheet, 656 chuỗi vi. Ảnh máy thật mới nhất là v107 (20/11), cũ hơn code.
- Không sửa `apps/`, không commit. File tạm: `docs/research/v119-mobile/gen/` (prompt, log, ảnh kiểm) xoá được nếu không cần.
