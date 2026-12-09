# Áp chốt C10 / C22 (09/12/2026)

Quyết định (`ANSWERS-R3.md` mục "Chốt C10 / C22"): PTY không giữ terminal khi app crash lẫn khi buộc thoát, bỏ hẳn chế độ giữ session. `orrery-core` chết theo app như bản Tauri hiện tại (stdin EOF thì đóng mọi PTY); mở lại app khôi phục bằng `--resume` như 4.1.x. `instance.json` / single instance (`core-instance`) giữ nguyên.

Kết quả: bỏ spike S8 và WP-01.S8; WP-01.17 thu gọn thành "PTY đóng cùng app, khôi phục `--resume`" (size S, phụ thuộc 01.5; test `stdin_eof_closes_all_sessions`, `no_orphan_after_host_kill`, `stop_then_eof_exits_now`, E2E crash rồi mở lại khôi phục bằng `--resume`). Các WP trỏ tới WP-01.17 (03.2, 05.3, 06.6, 09.16, 10.1) giữ phụ thuộc. Số WP: 270 thành 269, P0: 13 thành 12. `node scripts/wp-index.mjs --quiet`: 0 lỗi.

| File | Chỗ sửa |
|---|---|
| `DECISIONS.md` | Đoạn "Còn chờ" thành "Chốt C10 / C22"; lịch sử |
| `PLAN-native-ui.md` | Đầu file; mục 1 (tuyệt đối không phá); mục 2 PTY viết lại; mục 4 P0 (7 spike), P1; mục 5 bỏ hàng S8 ở 2 bảng, G0 bỏ câu S8; G1, G5; rủi ro (bỏ dòng file trạng thái PTY); bảng spec; mục 11 "Không còn câu chờ"; lịch sử |
| `EXECUTION.md` | Đầu file bỏ nhãn chờ; luật WP sẵn sàng; model; G0 7 spike; bảng phase P0 / P1; `pipeline.mjs done P0` 12 WP; bỏ hàng 13 WP-01.S8, đánh số lại, hàng đợi Mac / Windows; lịch sử |
| `SPEC-00-architecture.md` | A4, A15; cây `spikes/` bỏ `s8-pty-keep`; bảng crate `host-core`, `core-instance`; mục 2.4 viết lại (PTY đóng cùng app, 6 bước, test L0 mới); luật quét file bỏ `pty-session.json`; mục 5.2 bỏ dòng `prepare` có `pty-session.json`, `shutdown` bỏ `detached`; câu PTY sau 5.2; panic; env bỏ `CCM_PTY_GRACE`; token; bảng spec SPEC-01, 03, 10; rủi ro (bỏ dòng mồ côi / token); câu 6, 7, 9 đã chốt; lịch sử |
| `SPEC-01-host-core.md` | Mục 1 điều kiện 7; xoá hàng WP-01.S8; WP-01.17 viết lại; thứ tự; tổng 23 WP (S 6, M 12, L 5); mục 9 dòng test; mục 10 bỏ rủi ro giữ session; lịch sử |
| `SPEC-03-terminal.md` | Đầu file bỏ S8; mục 2.2 dòng crash; WP-03.2 bỏ gắn lại sau `adopt`, test `detached_hub_replays_ring_on_attach` (còn 3 case); rủi ro; lịch sử |
| `SPEC-05-win-gpui.md` | Mục 4.7a viết lại (bỏ `CCM_PTY_GRACE`, `pty-session.json`, gắn lại, `cross_channel_never_attaches`, buộc thoát); luật cột WP; WP-05.3 bước 5; R11; Q9, Q11, Q12; lịch sử |
| `SPEC-06-mac-swiftui.md` | Đầu file bỏ S8; mục 3.1 bước 6; mục 3.5 viết lại; mục 7 bỏ `s8-pty-keep`; luật cột WP; WP-06.6 (bỏ phụ thuộc 01.S8); R3a; Q8, Q10, Q11; lịch sử |
| `SPEC-09-testing-qa.md` | Lệnh bridge `app crash`; kịch bản `shell-crash-recover`; G0 (S1 đến S7, 7 spike); G1 test L0 mới; mục 7.1 ma trận instance; bảng ai chạy cổng G0; WP-09.16 (file test, lệnh); Q11; lịch sử |
| `SPEC-10-release-migration.md` | Bảng 3.1 bỏ dòng `pty-session.json`, `instance.json` ghi sau spawn; khoá nhả; thứ tự khởi động viết lại; bảng 3.2 (khoá process chết, buộc thoát); mục 3.3 E2E; WP-10.1 bước 6 + test; Q12, Q13, Q15; ghi chú 8; lịch sử |
| `WP-INDEX.md`, `wp.json` | Sinh lại bằng `scripts/wp-index.mjs` |

Không sửa: `SPEC-04` (chỉ có id review "R1C S8"), `SPEC-08a` (chỉ có `grace` của Peek / menu, reattach 4001), `research/R0-digest.md` (reattach 4001), `PROGRESS.md` (nhật ký). Giữ nguyên các chỗ không thuộc quyết định: reattach 4001 của client WS, "không tự gắn lại sau sleep / wake" (C7), `mac_adopt_login_shell_path`. Dòng lịch sử cũ nhắc `WP-01.S8` đổi thành `01.S8 (đã bỏ, C10/C22)` để `wp-index` không báo `missing_ref`.
