# ANSWERS-applied-C: áp trả lời R3 (09/12/2026) vào SPEC-08a, 08b, 09, EXECUTION

Nguồn chuẩn: `reviews/ANSWERS-R3.md`, `docs/core-principle.md` (ngoại lệ 10).

| Câu | File | Đã làm |
|---|---|---|
| C3 | 08b | P9 chỉ còn phương án B: xoá WP-08.P9.7a, P9.2 thành mục chốt, LPRV-001 đến 014 chỉ widget native, bỏ `group webview` và `webview_private_mb` của preview |
| C9 | 08b, 09, EXECUTION | P11 treemap / sunburst port native: DSK-060 đến 064, WP-08.P11.7 (`core-vm::disk::{treemap,sunburst}` + chart canvas), E2E, route, ngân sách RAM; 09 bỏ webview treemap khỏi số B; EXECUTION bỏ STTextView, chỉ TextKit 2 |
| C4 | 08a | MON-019, MON-024 đến 026, WP-08.P4.6 / P4.11: đổi tên bấm tên trên card / rail, ghi chú qua menu chuột phải, bỏ Sheet; `session-detail` đổi thành `monitor-card-focus`; Q4-2, R11 đóng |
| C6 | 08a, 09 | NTF-011 (ô gõ chữ, gõ vào pane + Enter, ngoại lệ 10), NTF-012 (pane đóng thì từ chối, chữ không ghi log); WP-08.P4.9 / P4.14; 09: lệnh bridge `toast-reply`, kịch bản `toast-reply`, `toast-reply-closed`, `toast-reply-nolog`, WP-09.11 thêm `scenarios/toast` |
| C20 | 09, EXECUTION | `--os-input` chạy theo lịch đêm; Q10 đóng |
| C24, C25, C27, C29, C30, C33, C34 | cả 4 file | bỏ nhãn chờ, giữ đề xuất (C30: dòng fixture dữ liệu thật chỉ giữ trên máy; C29: có đủ máy và điện thoại; C34: lệch tối đa 1 phase) |
| C26 | 08a, 08b | FTR-007 (chip tài khoản footer / rail, đổi 1 chạm), HDR-011, Q4-6 đóng; WP-08.P4.16 mới (`accounts::{view,pick}` tối thiểu); WP-08.P4.8 / P4.13 / P4.15 thêm phụ thuộc; WP-08.P10.11 chỉ nghiệm thu chip |
| C31 | 09, EXECUTION, 08a, 08b | agent tự build debug / QA + E2E nhóm WP; EXECUTION 4.6 bỏ nhánh B, ghi quyền ở `.jin/config.json` key `build.agentBuild`; mọi dòng WP "(C31, agent tự build)" |
| C32 | 09, EXECUTION, 08a, 08b | duyệt ảnh từng màn khi xong (Telegram / trang duyệt), không gom theo cổng; 09 mục 5.5, EXECUTION 6.3 |
| C13 | EXECUTION, 09 | sau G5 dừng Preview: bảng pipeline, 09 mục 8.2, instance matrix |
| C23 | 09 | Q13 đóng, instance matrix: không gắn chéo, `--resume` |
| C11, C8, C1 | 09, EXECUTION, 08b | bỏ nhãn chờ ngưỡng 350 MB, pin gpui, 22 theme (SET-028) |
| C10 + C22 | 09, EXECUTION | giữ nguyên phần giữ session, nhãn `[chờ chủ nhân: C10/C22 mâu thuẫn, đã hỏi]` ở `CCM_PTY_GRACE` (09 mục 4.2, Q11), WP-01.S8 (EXECUTION) |
| Pipeline | EXECUTION | `v110-modules` đã finish, có thể `init native-ui` ngay |

Kiểm: `node scripts/wp-index.mjs --quiet` còn 1 lỗi `missing_ref` WP-07.11 (SPEC-07, ngoài phạm vi). id parity 08a / 08b không trùng.

Chưa làm (ngoài phạm vi): C7 (SPEC-03 / 05 / 06), C17, C18 (SPEC-05 / 06 / 10), C2 (SPEC-04), SPEC-01 / 05 / 06 cho đường gửi chữ toast (chỉ đã ghi yêu cầu ở NTF-011).
