# QA Monitor (G4)

Checklist mẫu của SPEC-09 mục 8.1. Id `QA-MON-nn` thuộc SPEC-09. Checklist theo dòng parity SPEC-08a dùng tiền tố `QA8A-MON-nn` (25 dòng, ở `SPEC-08a-feature-port-p4-p7.md` từ dòng 343), SPEC-08b dùng `QA8B-<nhóm>-nn`, nên không trùng. Khuôn: `qa/_template.md`.

Chạy trên Windows và macOS, ghi `OK` / `FAIL <bug>` / `N/A <lý do>` vào cột kết quả. Thời gian chạy dự kiến 30 phút. Ký: dòng `OK <tên> <yyyy-mm-dd>` trong `docs/qa/native/gates/G4-<os>-<yyyymmdd>.md`, rồi `node scripts/gate.mjs G4 --part manual`.

Chuẩn bị: `node scripts/demo-fixture.mjs --sessions=6 --subagents=3` (hoặc dữ liệu thật của chủ nhân); bản build: Orrery Preview hoặc build QA.

| ID | Việc kiểm | Kỳ vọng | Win | Mac |
|---|---|---|---|---|
| QA-MON-01 | Mở app lạnh | thấy Monitor < 1,5 s, không nháy trắng | | |
| QA-MON-02 | Board có 6 session, mỗi session 3 subagent | thẻ đủ, thứ tự theo trạng thái, đúng như bản 4.1.x | | |
| QA-MON-03 | Một session chuyển running, waiting, done | màu + icon + chữ đổi (không chỉ màu), `aria` / VoiceOver đọc đúng | | |
| QA-MON-04 | Session chờ trả lời | xuất hiện Inbox, badge tray / dock tăng, toast có nút | | |
| QA-MON-05 | Bấm nút choice trên toast | phím chuẩn gõ vào đúng pane (ngoại lệ 6), không tự trả lời khi chủ nhân chưa bấm | | |
| QA-MON-06 | Live rail: lọc, sắp xếp, kéo đổi thứ tự cụm | giữ thứ tự sau khởi động lại | | |
| QA-MON-07 | Chế độ compact | cửa sổ compact đủ nội dung, không cuộn ngang | | |
| QA-MON-08 | Peek rail, hover | đúng như bản web; không giật | | |
| QA-MON-09 | Header + footer: quota, sys sample, account chip | số đúng; không hiện token khi không có dữ liệu thật | | |
| QA-MON-10 | Share mode bật (X20) | chỉ che tooltip, QR và nội dung notification (`app/composables/useNotifications.ts:158-161`); board, popover quota, Inbox KHÔNG đổi, đúng hành vi 4.1.x (mở rộng phạm vi che chỉ khi chủ nhân duyệt SPEC-08a Q4-8) | | |
| QA-MON-11 | Kill `orrery-core` (giết server PTY, mọi session mất; R2A-28) | pane `disconnected` có chữ, khôi phục theo `restoreMode` + `claude --resume`, không gắn lại session cũ, không crash | | |
| QA-MON-11b | Tiêm `Lagged` qua bridge (`app op:"lag"`, chỉ build `e2e`) | trạng thái stale đánh dấu rõ bằng chữ, gửi `resync`, hết stale khi có snapshot (monitor stream native chạy trong process, không qua `orrery-core`) | | |
| QA-MON-12 | 30 session x 6 subagent (`demo-30x6`) | cuộn mượt; CPU khi ẩn < 1% một nhân | | |
| QA-MON-13 | 22 theme, 2 locale | không chữ tràn, không mất tương phản | | |
| QA-MON-14 | Chỉ dùng bàn phím | tab qua mọi thành phần, phím tắt trong menu (mac), focus ring thấy rõ | | |
| QA-MON-15 | VoiceOver (mac) / Narrator (Win) | đọc tên + trạng thái thẻ; mức Narrator theo giới hạn GPUI (C11) | | |
| QA-MON-16 | Ẩn cửa sổ 10 phút | CPU < 1% một nhân (Task Manager / Activity Monitor) | | |
| QA-MON-17 | Đổi DPI / kéo sang màn khác | không vỡ layout | | |
| QA-MON-18 | Tắt app, mở lại | cửa sổ, theme, pref khôi phục | | |

Điều kiện đạt G4 phần tay: 19 dòng trên (18 + 11b) mỗi nền tảng `OK` hoặc `N/A <lý do>` đã duyệt, cộng 25 dòng `QA8A-MON-*`. Mọi `FAIL` có entry `bug_pool` (khu `ui`) và test tái hiện.
