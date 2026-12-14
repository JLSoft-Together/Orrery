# R2-applied-C: sửa vòng 2 cho SPEC-08a, SPEC-08b, SPEC-09

09/12/2026. Phạm vi: `SPEC-08a-feature-port-p4-p7.md`, `SPEC-08b-feature-port-p8-p11.md`, `SPEC-09-testing-qa.md`. Chuẩn: `RESOLUTIONS-R2.md` (Y1 đến Y18), `RESOLUTIONS-R1.md`, SPEC-01 mục 13 (D1 đến D22).

## 1. Đã áp theo file

| File | Y đã áp | Finding R2A / R2B đã áp |
|---|---|---|
| 08a | Y1, Y3, Y4, Y5, Y11, Y14, Y17 | R2A-01, 02, 04, 05, 06, 10 (`ui-base::theme`, `ui-base::i18n`), 12, 13, 15, 16, 19 (EDT-017), 21, 24; R2B-03, 09, 10, 11, 14 |
| 08b | Y5, Y11, Y14, Y17 | R2A-14, 16, 20; R2B-09, 15, 17 |
| 09 | Y2, Y8, Y9, Y10, Y11, Y12, Y13, Y14, Y15, Y16 | R2A-10, 13, 16, 17, 25, 26, 28, 29; R2B-01, 03, 04, 05, 06, 07, 08, 09, 10, 11, 13, 14, 15, 16, 17, 18, 19, 20, 21 |

### SPEC-08a
- P4.0: thay toàn bộ bảng cũ bằng bảng parity **SVC-001 đến SVC-025**, cột "Id D" trỏ 1 id của SPEC-01 mục 13. Thêm SVC-021 (D7 share mode), SVC-022 (D22 chip workflow), SVC-023 (D6 Inbox), SVC-024 (D9 checkpoint), SVC-025 (D21 checklist). SVC-019 chỉ còn toast CI (D8, Rust ở P4.0). Bỏ mức R / Rd, bảng WP P4.0a đến e, tên module riêng. Một tên cờ `__ccmShell.native.<service>` (bỏ `hostGlobals` ở 8 chỗ).
- Y3: P4 là `embed=app` kèm `chrome=none`, `EmbedRoot` từ P5. Y4: workspace web luôn mount, thêm `E:services-workspace-stays-mounted`.
- Y5: 0 chỗ `embed=pane`, `embed=dialog`, "tắt slot" (đổi thành vùng pane web trong route `panes`, route `dialog:<id>`, thêm id vào `NATIVE_ROUTES`).
- Y11: id QA tay đổi sang `QA8A-<NHÓM>-nn` (231 chỗ); Q4-8, R9 giữ parity 4.1.x, mở rộng chờ câu `shareMode`; đường dẫn Win `apps/win/src/features/<f>` (22 chỗ), mac `Sources/Feature<X>`; WP-08.P4.1, P4.3, P4.4 thành dòng trỏ WP-02.18 / 02.19; WP-08.P4.0a đến e thay bằng dòng trỏ WP-01.14 đến 01.16.
- Y14: cột "Kiểm bằng" ghi `E:<nhóm>-<tên>` = `e2e/<nhóm>/<tên>`; thêm ký hiệu `U:`. Y13: ghi chú `(viết mới)` = vitest viết trước hoặc `source: handwritten`.
- Y17: EXT-011, EXG-007, FPN-025, FPN-030, ICO-005 có mã kiểm (E / G / U / S cụ thể); ZMH-001 đổi `E:shell-zoom-hud`; PHD-013 thêm `G:agentStatus`, `E:workspace-status-chip`.

### SPEC-08b
- Y5: 6 chỗ `embed=pane` / `embed=dialog` đổi. Y11: ACH-001 thành dòng trỏ (AgentChoice ở P5, AGC-001 và bảng P5.3 của 08a), WP-08.P8.11 bỏ AgentChoice; feature mac `Sources/Feature<X>` (37 chỗ), Win `features/<x>` (37 chỗ); SET-021 cột mac dùng LaunchAgent; id QA tay `QA8B-` (74 chỗ), `QA-ALL-01/02` tách `QA8B-SETALL-*`, `QA8B-DSKALL-*`; Q8.4 share mode giữ 4.1.x.
- Y14: 312 mã `E:` dạng test id có dấu chấm đổi sang `E:<nhóm>-<tên>`; 65 chỗ trong bảng WP. REM-027, REM-028, TEL-005, TEL-006 thêm `E:remote-host-real`, `E:telegram-*`. R2B-17: "24 tập" ghi rõ là đơn vị contrast (9 next + 15 cũ).

### SPEC-09
- Y8: mục 4.10 viết lại `qa-remote.mjs` chạy host thật, 0 test khớp = FAIL, ratchet `qa-remote.min.json`, fixture `phone`, cờ `--real-phone` theo câu `machines`.
- Y9: soak G5, G12 hai lượt Q (A1, `latency.key`, nội dung pane) và R (A, CPU, dốc, crash); mục 6.2, 6.4, 6.7, G5, G12.
- Y10: `mcp-tools-matrix` gọi đủ 25 tool, chạy từ G3; T14, mục 4.9, G3 đến G12. Thêm `remote-host-real`, `telegram-*`, fixture `telegram` (R2B-15).
- Y11: lệnh bridge chung `vm`, `menu`, `status-item`, `answer`, `notify-log` (mục 4.2); tên cấu hình build `QA` (mục 4.1, nguồn duy nhất cho SPEC-05 / 06); WP-09.4, 09.5, 09.8 là chủ adapter E2E và đo RAM đầu (SPEC-05 05.12 / 05.14, SPEC-06 06.16 / 06.17 chỉ trỏ); WP vault chỉ trỏ WP-01.V; QA-MON giữ ở SPEC-09 (08a đổi tiền tố).
- Y13: mục 3.1 bước 7 (TZ, `tz_free`), 8 (spike `asserted`), 8a (`source: handwritten`).
- Y14: T16, mục 4.3 (2 loại mã), 4.8 (`e2e-coverage.mjs` ánh xạ id parity sang kịch bản), 7.4 (`parity-ids-check.mjs` đếm đầu hàng, thêm id QA).
- Y15: T15, mục 2 (thời gian L0, L5), 7.5 (bảng thời gian và máy theo cổng), 9.3 (bộ nhanh ≤ 10 phút, `--fast`). Chờ ẩn 10 phút thay bằng `app op:"evict"` và `clock`.
- Y16: mục 7.2a test D5, D8, D12. Y2 (`pty-session.json`), Y12 (`rev` theo key, panic hook `try_lock`) cập nhật ở mục 4.2, 7.1, 7.2.
- Khác: T7 theo mục 5.3; G1, G3 so mốc E2E 4.1 theo tập script (`applies_embed`); G11 "A1 ≤ 250 và A ≤ 350"; ma trận instance G3 chỉ 4 bản, 5.0 vào G5; QA-MON-11 sửa theo R2A-28; bridge `type` / `key` vào pane agent chờ câu `bridgeAgent` (R2A-29); `secretMask` ở `ui-base`; `Orrery.exe`; 09.15 / 09.16 đúng thứ tự.

## 2. Câu chờ chủ nhân (đã đánh dấu trong spec)
`shareMode` (08a Q4-8, R9; 08b Q8.4; 09 Q14), `machines` (09 mục 4.10, 7.5, Q12), `crossAttach` (09 mục 7.1, Q13), `bridgeAgent` (09 mục 4.5, Q7).

## 3. Chưa áp hoặc cần file khác xử lý
- SVC-007 (executor 38 action) và SVC-020 (deep link, phím guest) không có D riêng trong SPEC-01 mục 13: gắn tạm D20. Đề nghị SPEC-01 thêm D23 nếu muốn tách.
- `cli_version`, `sys_sample`, `derive::header`, kênh `ui-api` đọc (trước đây WP-08.P4.4) chưa có WP trong WP-02.18 / 02.19: đề nghị SPEC-02 thêm.
- Số "20 dịch vụ / 20 dòng SVC" nay là 25 (08a, SPEC-09 đã sửa); PLAN, SPEC-01, SPEC-07 còn câu cũ nếu có, ngoài phạm vi.
- SPEC-07 4.3 viết `chrome=none` mount `EmbedRoot`, còn Y3 chốt P4 vẫn `embed=app` (mount `App.vue`): SPEC-07 cần sửa theo Y3.
- SPEC-05 05.12 / 05.14, SPEC-06 06.16 / 06.17 còn WP trùng WP-09.4, 09.5, 09.8: phía họ chỉ trỏ (ngoài phạm vi).
- SPEC-01 D19 còn chữ "E2E Telegram hiện có" (R2B-15), D2 `FakeUi::badge` (R2B-22): file khác.
- Kịch bản mới mà 08a / 08b nhắc, chưa có file (WP-09.11 tạo): `run-explorer-mark`, `workspace-status-chip`, `shell-zoom-hud`, `git-checkpoint`, `services-workspace-stays-mounted`, `remote-host-real`, `telegram-*`.
- R2B-11 (spike `asserted`) chỉ ghi cách làm; kết quả spike thuộc WP-02.6. R2B-12 `rev` theo key thực thi ở SPEC-02 / 10, SPEC-09 chỉ cập nhật test.
- Kiểm: 0 id parity trùng và 0 prefix chung giữa 08a và 08b (`rg`); 0 id QA tay trùng giữa 08a, 08b, SPEC-09; 0 em dash, 0 chấm giữa, 0 "trần", 0 "watchdog" trong 3 file.
