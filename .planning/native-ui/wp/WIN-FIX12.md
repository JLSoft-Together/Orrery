# WIN-FIX12: gom lỗi nhỏ có sẵn của app Windows

1. `features/agent/turn.rs:170` gửi `ccm:git-push` thiếu `ref`, nên Push ở màn turn luôn bị từ chối. Mở đúng dialog Push có xem trước của Git Log (WIN-REFS13), không push thẳng. Gộp PSH-001: mở dialog đó từ Changes và màn PR.
2. Hộp xác nhận quá 300 giây (`host/bridge.rs` `DIALOG_WAIT`): core đã coi là huỷ mà hộp còn trên màn, bấm không tác dụng. Phải tự đóng và báo.
3. `core-vm/src/focus.rs` `trap_tab`: Dialog từ 3 điểm dừng thì Tab đứng im ở giữa. Sửa ở kit, bỏ cách vá riêng `cycle_tab` trong gitlog.
4. Màu chọn chữ ở theme tối gần màu nền dòng xoá (Inline + Split): đổi qua token theo COLOR-SYSTEM, đủ tương phản trên nền thêm / xoá / thường, chụp ảnh tối + sáng.
5. `desk:gh-ci-push` theo dõi CI theo tên ref, có thể nhầm commit chen vào: gửi hash đã push (core-desk, chỉ thêm trường tuỳ chọn).
- Model: sonnet. Mỗi mục test đỏ trước, có test bấm chuột / phím thật. Report: `WIN-FIX12-report.md`.

## Nhật ký
