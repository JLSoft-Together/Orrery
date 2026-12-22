# MAC-N1: Run: công cụ dự án (mac, 2026-12-23)

Luật chung bắt buộc: `.planning/native-ui/mac-kit/rules.md`. Bản mẫu hành vi: `apps/win/src` (chỉ đọc). Kiểm từng mục trong code mac trước khi viết: mục nào đã có thì ghi "đã có" kèm file:line, không viết lại.
Không sửa `apps/win`, không sửa `apps/core` trừ `crates/ffi-swift`; cần đổi core chung thì ghi vào báo cáo.

## Việc
1. Toolchain / SDK của project: `ccm:run-toolchain`, `run-project-sdk-set`, `run-settings`.
2. Danh sách script: `ccm:scripts`. Thư viện cũ / có lỗ hổng: `ccm:libs-check`, `libs-vulns` (chỉ gọi mạng khi chủ nhân bấm, giống Windows).
3. Biến môi trường: `ccm:env-check`, `env-reveal` (giá trị che mặc định, hiện theo đúng luật Windows, không log, không giữ trong store sau khi đóng).
4. Quét i18n: `ccm:i18n-scan`. Kiểm code: `ccm:check-run`, `check-cancel` (GAP nói M5 đã có một phần, kiểm lại).
5. Lịch sử Run: ghim / xoá (`run-history-pin`, `run-history-delete`). `ccm:build-event`. Gửi bản release `ccm:release-send` (chỉ khi bấm, có confirm như Windows).
6. Panel HTTP: `ccm:http-send`, `http-cancel`, mở từ file `.http` hoặc chỗ Windows đang mở. Che secret trong header / phản hồi như Windows.
## Phạm vi
`FeatureRun`, bridge / Router extension liên quan; panel HTTP đặt theo chỗ Windows (nếu thuộc Files thì chỉ thêm file mới).
