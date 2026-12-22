# MAC-N2: Điện thoại, worktree, Git tự làm mới, chip limit (mac, 2026-12-23)

Luật chung bắt buộc: `.planning/native-ui/mac-kit/rules.md`. Bản mẫu hành vi: `apps/win/src` (chỉ đọc). Kiểm từng mục trong code mac trước khi viết: mục nào đã có thì ghi "đã có" kèm file:line, không viết lại.
Không sửa `apps/win`, không sửa `apps/core` trừ `crates/ffi-swift`; cần đổi core chung thì ghi vào báo cáo.

## Việc
1. Push: cài / gỡ file Firebase (`ccm:remote-push-setup`, `remote-push-remove`). Chủ nhân tự chọn file; app chỉ đưa đường dẫn cho core, không đọc, không hiện nội dung, không log.
2. Trang tải APK app điện thoại (`ccm:remote-install`): QR / link, trạng thái, tắt.
3. `ccm:remote-relay-clipboard`, `ccm:phone-event`. Chia sẻ pane shell trong share link nếu Windows cho phép; không thì ghi rõ.
4. Worktree: xem / tạo / duyệt `.orrery/worktree.json` (`ccm:wt-suggest`), chạy script của checklist. Lệnh lấy từ file repo chỉ chạy sau khi chủ nhân đọc và duyệt, đúng luật duyệt của core.
5. Changes và Git Log tự làm mới khi file đổi (`ccm:changes-updated` và cơ chế watch Windows đang dùng), không polling dày, dừng khi pane ẩn. Không làm mất chữ commit đang gõ hay lựa chọn hiện tại.
6. Chip CI hiện cả khi Git Log chưa mở, theo nhịp gọi của Windows. Chip chờ limit ở tab shell tự chạy `claude`.
## Phạm vi
`FeatureSettings`, `FeatureGit`, bridge / Router extension liên quan. Không đụng `FeatureRun`, `FeatureDisk`.
