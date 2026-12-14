# R2 applied B: SPEC-05, SPEC-06, SPEC-07, SPEC-10

Vòng sửa 2, 09/12/2026. Chuẩn: `RESOLUTIONS-R2.md` (Y1 đến Y18), `RESOLUTIONS-R1.md`. Chỉ sửa 4 file trên; mỗi file có dòng R2 ở `## Lịch sử sửa`.

## 1. Dòng Y đã áp

| Y | File | Chỗ sửa |
|---|---|---|
| Y1 | SPEC-07 | Đầu file + mục 4.3: SPEC-01 mục 13 là nguồn duy nhất; `<service>` = cột id của dòng D; 1 tên cờ `__ccmShell.native.<service>`, bỏ tên khác; `apps/web-host/native-services.json` + test đối chiếu; S5.14 dùng id của D2 |
| Y2 | SPEC-10, 05, 06 | SPEC-10 mục 3.1 tách `instance.json` (`core-instance`) và `pty-session.json` (`orrery-core`, 0600, nguyên tử); thứ tự khởi động khớp SPEC-00 mục 2.4 bước 3; kiểm `proto`; mục 3.2, 3.3 (E2E vẫn ghi `pty-session.json`); WP-10.1 test `adopt_rejects_other_proto`, `expiry_does_not_touch_instance_json`. SPEC-05 mục 4.7a, SPEC-06 mục 3.1 bước 6, 3.5 |
| Y3 | SPEC-07, 05, 06 | Suốt P4 `embed=app&chrome=none` mount `App.vue` đầy đủ; `embed=root` (`EmbedRoot`) chỉ từ P5 khi nhóm A + B đã native, có chốt chặn đủ khoá (SPEC-07 W7, 4.1, 4.3, 4.8, 6.3, WP-07.5; SPEC-05 mục 5.1, WP-05.9; SPEC-06 mục 3.1, 6.1, WP-06.14) |
| Y4 | SPEC-07 | Mục 4.1 luật giữ mount workspace kiểu `v-show` tới P5, E2E `e2e/shell/route-keeps-workspace`, vitest `embedRoute.test.ts`; nhiều vùng pane từ 1 instance giữ S5.13 |
| Y6 | SPEC-06 | WP-06.0, 06.3 phụ thuộc SPEC-02 WP-02.0f (đã có ở SPEC-02) + 02.7, không chờ 02.16; thứ tự |
| Y7 | SPEC-05, 06 | `attach(ui, ShellKind::Native(fx))` theo SPEC-00 mục 5.2; `URGENT_EVENTS` ở `ui-base`; SPEC-06 mục 2.1 trỏ bảng façade SPEC-00 mục 5.3 |
| Y9 | SPEC-05, 06 | Soak G5 / G12 2 lượt QA / release (SPEC-05 mục 9.5, SPEC-06 mục 7.5) |
| Y10 | SPEC-07 | Mục 6.3: 25 tool, từ G3 trở đi mọi cổng, trỏ SPEC-09 4.9 |
| Y11 | SPEC-05, 06, 10 | SPEC-05 mục 1.2 quy ước đường dẫn Windows duy nhất; socket `/tmp` mac: `0600`, `getpeereid`, chỉ URL `agent-monitor://` / `--hidden`, `LinkRate` (SPEC-06 mục 3.2, SPEC-10 mục 3.1), cùng bộ lọc cho `WM_COPYDATA` (SPEC-05 mục 4.4) trong `core-instance::compat`; LaunchAgent qua `host-core::autostart`; WP trùng thành tham chiếu: 05.12 -> 09.4, 05.13 -> 10.5 + 10.6, 05.14 -> 09.8, 06.15 -> 10.7 + 10.8, 06.16 -> 09.5, 06.17 -> 09.8, 10.0 -> 01.V (phần đặc thù nền tảng giữ ở SPEC-05 mục 7, 8; SPEC-06 mục 8.1, 9) |
| Y12 | SPEC-10, 05, 06 | SPEC-10 mục 4.1 bước 8 `rev` theo key + panic hook `try_lock` 200 ms; panic hook SPEC-05 mục 4.7a, SPEC-06 mục 3.4; SPEC-07 mục 6.3 |
| Y16 | SPEC-10, 07 | SPEC-10 mục 4.6 dòng 16 (profile WebView2 chung, E2E mở liền ≤ 2 s), 17 (đường dẫn exe trong config Codex / DeepSeek / Claude, `external-paths-check.mjs`, WP-10.4), 18 (sessionStorage, hộp thoại "Thoát và mở" mục 3.2); SPEC-07 mục 2.4 backoff tạo env + cùng env option |

## 2. Finding R2A / R2B đã áp

R2A-03, 04, 05, 07 (vị trí `core-instance`, autostart sang `host-core`), 08, 09, 10 (`tray_state` là hàm `HostCore` qua façade, SPEC-06 mục 5.2, WP-06.2), 11, 12, 16, 17 (bỏ bảng chia RAM riêng ở SPEC-05 / 06, trỏ SPEC-09 6.6; host nhàn đo P0 rồi G1), 22, 23 (06.S6, 06.S7 tự đủ), 26 (build QA `--profile qa --features e2e`, mac `QA` id `dev.ccm.orrery.shell`, "dời" CDP giả), 27 (SPEC-07: đặt 4.7 lên trước 4.8 giữ nguyên số mục để không gãy tham chiếu; S5.10; luật huỷ chỉ sau P5). R2B-02, 03, 04, 05, 06 (thay chờ 10 phút bằng lệnh bridge), 08 (WP-05.9, 06.14 chấm theo tập `applies_embed`), 12, 13 (ma trận G3 không có 5.0), 16 (E2E màn chặn mac WP-10.9), 20. Ghi chú agent C: số dịch vụ nền SPEC-07 mục 4.3 không ghi số cố định, trỏ SPEC-01 mục 13 + SVC-001 đến 025.

Không áp (không thuộc 4 file): R2A-01, 02, 06, 13, 14, 15, 18, 19, 20, 21, 24, 25 (tên exe 4 file đã là `Orrery.exe`), 28, 29; R2B-01, 07, 09, 10, 11, 14, 15, 17, 18, 19, 21, 22.

## 3. [chờ chủ nhân] trỏ id r3

SPEC-05: `gpui`, `sleep`, `grace`, `ram`, `forceQuit`, `crossAttach`, `winsign`, `osinput`. SPEC-06: `apple`, `editor`, `bundle`, `sleep`, `ram`, `grace`, `forceQuit`, `crossAttach`, `loginItem`, `osinput`. SPEC-07: `preview`, `bundle`. SPEC-10: `bundle`, `upgrade`, `downgrade`, `winsign`, `apple`, `previewAfter`, `feed`, `vault`, `fixtures`, `crossAttach`, `forceQuit`, `loginItem`, `grace`. SPEC-10 Q11 (bỏ đường 4.0 / 4.1) chưa có câu trên r3.

## 4. Cần agent khác xử lý

- SPEC-00 mục 5.3: thêm 3 hàm façade SPEC-06 gọi: `flush_prefs`, `handle_link`, `login_item_get` / `login_item_set` (SPEC-06 mục 2.1).
- SPEC-01 mục 13: cần cột id camelCase cho từng D (SPEC-07 mục 4.3 dùng làm khoá cờ).
- SPEC-09 mục 4.5: ghi tên build QA (`--profile qa --features e2e`, mac `QA`) làm nguồn; WP-09.0 CSV cột `applies_embed`; WP-09.4, 09.5, 09.8 nhận phần chung từ WP-05.12/05.14, 06.16/06.17.
- Lệch mặc định: r3 câu `vault` đề xuất sửa ở 4.1.x kế tiếp, spec vẫn ghi "muộn nhất 4.2.0"; câu `downgrade` mặc định không tự động, SPEC-10 Q10 đã đổi theo.
