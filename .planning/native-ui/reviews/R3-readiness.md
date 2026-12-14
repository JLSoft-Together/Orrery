# R3: sẵn sàng thực thi + nhất quán cuối

Reviewer vòng 3 (cuối), 09/12/2026. Góc: agent code nhận 1 WP là làm được, không phải hỏi lại. Đọc: PLAN, DECISIONS, PROGRESS, SPEC-00 đến SPEC-10, `reviews/RESOLUTIONS-R1.md`, `reviews/RESOLUTIONS-R2.md`. Không sửa spec.

Cách quét: script parse mọi bảng WP của 13 spec (273 hàng WP, gồm hàng trỏ) ra JSON, đo độ dài từng cột, quét tham chiếu `WP-*` treo; rồi đọc chi tiết 57 WP mẫu. Kết luận chung: **P1 (SPEC-01, SPEC-10) và phần lớn P5 đến P7 (SPEC-08a) đã đủ để giao thẳng**; chưa giao thẳng được ở **P0** (S8 không có WP, 3 spike có 2 đến 3 chủ, thư mục spike lệch), ở **quyền build / máy chạy** (không WP nào nói ai build, máy nào), và ở **mấy hàng P8 đến P11 quá mỏng** (bước 2 đến 5 chữ, phụ thuộc kiểu "WP-04 gauge").

Thang điểm mỗi tiêu chí: 2 đủ, 1 một phần, 0 thiếu. Tổng max 12. Dưới 8 = chưa giao được.

## 1. Bảng chấm WP mẫu

(a) file chạm, (b) bước, (c) test, (d) xong khi, (e) phụ thuộc, (f) không mâu thuẫn.

| WP | Phase | a | b | c | d | e | f | Tổng | Thiếu gì | Đề xuất sửa |
|---|---|---|---|---|---|---|---|---|---|---|
| **S8** | P0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | Không có WP nào. PLAN mục 5, G0, SPEC-09 G0 đòi S8; WP-01.17 và WP-06.6 phụ thuộc "S8" | Thêm WP-01.S8 (xem R3-01) |
| 03.S1 | P0 | 1 | 1 | 1 | 2 | 1 | 0 | 6 | Thư mục `spikes/native/s1/*` lệch SPEC-00 (`s1-term-win`); "đo theo bảng" không có script; WP-05.2 cũng nhận S1 cùng thư mục | Chủ duy nhất 03.S1; 05.2 chỉ còn S5 phần khung hoặc gộp hẳn vào 07.0; phụ thuộc ghi `WP-05.0` |
| 03.S2 | P0 | 1 | 1 | 1 | 2 | 1 | 0 | 6 | Phụ thuộc "UniFFI 0.33 setup (SPEC-06)" không phải WP; 06.S2 lại ghi phụ thuộc 06.0 (P3) | Phụ thuộc: không (spike tự dựng `ffi-swift` tối thiểu như PLAN mục 5); 06.S2 sửa phụ thuộc thành "không" |
| 03.S3 | P0 | 1 | 2 | 2 | 1 | 2 | 2 | 10 | "đạt hoặc bản vá được duyệt" không nói ai duyệt, lưu đâu | Xong khi: `spikes/native/s3-ime/REPORT.md` + video, chủ nhân ghi "duyệt" trong REPORT |
| 05.0 | P0 | 2 | 2 | 2 | 1 | 2 | 2 | 11 | Chờ câu `gpui` | Ghi: làm theo mặc định, đổi khi chủ nhân trả lời |
| 05.1 (S4) | P0 | 1 | 1 | 0 | 1 | 2 | 2 | 7 | Test chỉ "QA tay + log"; "8 mục" nằm ở mục 9.3 | Test: `qa-do.mjs` kịch bản tray / toast (SPEC-09 G0 đã nhắc), lưu log `spikes/native/s4-tray-win/REPORT.md` |
| 05.2 | P0 | 1 | 1 | 1 | 0 | 2 | 0 | 5 | Trùng chủ S1 (03.S1) và S5 (07.0, 06.S5); xong khi "đạt hoặc phương án được duyệt" | Bỏ 05.2, nội dung S5 Windows về 07.0 (đã "Win + mac") |
| 06.S2 | P0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | Hàng trỏ, phụ thuộc 06.0 (P3, cần WP-02.0f P2): spike P0 chờ P2, phá X8 | Phụ thuộc "không"; ghi rõ dòng 7 đến 9 mục 7.1 làm trong `spikes/native/s2-term-mac` |
| 06.S6 | P0 | 1 | 2 | 1 | 2 | 2 | 2 | 10 | Thư mục `s6-uniffi-mac` lệch SPEC-00; test "Instruments + log" không có tên file kết quả | Ghi `REPORT.md` + file `.trace` tên cố định |
| 06.S7 | P0 | 1 | 2 | 1 | 1 | 2 | 2 | 9 | "chủ nhân chọn" đã có câu `editor`; L cỡ | Xong khi: bảng so trong REPORT + kết luận theo mặc định câu `editor` |
| 07.0 | P0 | 1 | 2 | 1 | 1 | 1 | 0 | 6 | Thư mục `s5-webview/**`; kết quả ở `research/S5-result.md` (spike khác ở `spikes/.../REPORT.md`); phụ thuộc "rev GPUI" (X21 đã bỏ git rev) | Chủ duy nhất S5 (Win + mac); phụ thuộc `WP-05.0`; kết quả `spikes/native/s5-webview/REPORT.md` |
| 09.0 | P0 | 2 | 2 | 0 | 1 | 1 | 1 | 7 | Không có cột Test; CSV chưa ghi cột `applies_embed` (chỉ WP-09.11 nhắc); cần bản 4.1.0 đã build, không nói ai build | Bước thêm: "CSV cột `script, run1, run2, run3, result, applies_embed, reason`"; phụ thuộc "bản 4.1.0 cài sẵn từ Releases" |
| 09.8 | P0 | 1 | 1 | 0 | 2 | 1 | 1 | 6 | Không cột Test; soak có 3 chủ (09.8, 03.13, 08.P5.18) | 09.8 chủ script; 03.13 và 08.P5.18 chỉ "chạy 09.8 với nhóm X" |
| 09.9 | P0 | 2 | 1 | 0 | 1 | 2 | 2 | 8 | "con số thay bảng BACKLOG" không rõ bảng nào | Xong khi: `docs/perf/native/baseline-4.1-<os>.csv` + `.json` commit, SPEC-09 6.5 điền số |
| 01.V | P1 | 2 | 2 | 2 | 1 | 2 | 2 | 11 | Bước 3, 4 "kiểm lại khi mở WP" | Ghi kết quả kiểm vào hàng (đã có hay chưa) trước khi giao |
| 01.0 | P1 | 2 | 2 | 2 | 1 | 2 | 2 | 11 | "2 workspace build" không có lệnh | `cargo test --locked -j 4` ở `apps/core` và `apps/shell` xanh, `cargo test -p layer-rules` xanh |
| 01.2 | P1 | 2 | 2 | 2 | 2 | 2 | 2 | 12 | | |
| 01.7 | P1 | 2 | 2 | 2 | 2 | 2 | 1 | 11 | `scripts/jin-scripts.json` mục `qa-remote` vẫn tả "`cargo test remote::` của shell (-j 6)" | Thêm file chạm `scripts/jin-scripts.json` |
| 01.17 | P1 | 2 | 2 | 2 | 2 | 0 | 1 | 9 | Phụ thuộc S8 không có WP | Phụ thuộc `WP-01.S8` |
| 02.5 | P1 | 2 | 1 | 2 | 1 | 1 | 2 | 9 | Cỡ L, bước 1 dòng (chi tiết ở mục C); "G1 mục prefs đạt"; phụ thuộc "SPEC-01" mơ hồ | Bước: "theo SPEC-02 mục C1 đến C6 + SPEC-09 7.2 (a) đến (f)"; phụ thuộc "không" |
| 10.1 | P1 | 2 | 2 | 2 | 2 | 1 | 2 | 11 | Phụ thuộc 01.17 kéo theo S8 | Giữ, sau khi có WP-01.S8 |
| 10.3 | P1 | 2 | 2 | 2 | 2 | 2 | 2 | 12 | | |
| 02.0f | P2 | 2 | 2 | 2 | 2 | 1 | 1 | 10 | Nhãn "đầu P2" nhưng phụ thuộc WP-01.14a (nhãn P3) | Đổi nhãn 01.14a thành "cuối P1" (sau 01.13) trong SPEC-01 và PLAN P3 |
| 02.6 | P2 | 2 | 2 | 2 | 2 | 2 | 2 | 12 | Có spike 1 ngày bên trong: kết quả quyết định cả L1 | Ghi rõ: spike fail thì dừng, báo main trước khi mở 02.7 đến 02.22 |
| 02.7 | P2 | 2 | 1 | 1 | 2 | 2 | 2 | 10 | "24 case batch" không nói lấy từ đâu | Trỏ test nguồn (`patch.test.ts` ...) |
| 02.10 | P2 | 2 | 1 | 1 | 2 | 2 | 2 | 10 | Bước chỉ "Port" | "Port theo B1 dòng usage / pricing / recap / timeline" |
| 02.14 | P2 | 1 | 2 | 1 | 1 | 1 | 2 | 8 | Phụ thuộc "SPEC-04 xuất JSON" | Phụ thuộc `WP-04.6` |
| 04.1 | P2 | 2 | 2 | 1 | 2 | 1 | 2 | 10 | Chặn bởi câu `themes`, `legacyShape`; test ±1/255 "tay" | Làm theo mặc định; test so CDP thành script `tokens-verify.mjs --cdp` |
| 04.6 | P2 | 2 | 2 | 2 | 2 | 2 | 2 | 12 | | |
| 03.2 | P2 | 2 | 2 | 2 | 1 | 2 | 2 | 11 | "chạy thay `ptyClient.ts` trong test" chưa đo được | Tên test: `term-core/tests/client_hub.rs` xanh, 4 case đặt tên |
| 01.14a | P3 | 2 | 2 | 2 | 1 | 2 | 1 | 10 | Nhãn P3 lệch với 02.0f | Như 02.0f |
| 05.3 | P3 | 2 | 2 | 1 | 2 | 1 | 2 | 10 | Phụ thuộc "SPEC-01 G1" (cả cổng) | Liệt kê WP: 01.13, 01.17, 10.1 |
| 06.0 | P3 | 2 | 1 | 1 | 0 | 2 | 2 | 8 | Xong khi "chủ nhân build": agent không tự kết thúc được | Xem R3-02 |
| 06.3 | P3 | 1 | 1 | 1 | 2 | 2 | 2 | 9 | Đường dẫn không có `apps/mac/Sources/` | Ghi đủ đường dẫn |
| 06.4 | P3 | 1 | 0 | 0 | 1 | 0 | 2 | 4 | Bước 1 dòng, test "XCTest", phụ thuộc "02 (domain typed)" | Phụ thuộc `WP-02.3`, `WP-02.4`; test `ApiGatewayTests` gọi 28 kênh P3 qua `FakeCore` |
| 07.2 | P3 | 2 | 2 | 2 | 2 | 2 | 2 | 12 | | |
| 07.5 | P3 | 2 | 2 | 2 | 2 | 2 | 1 | 11 | `apps/web-host/` chưa có trong cây SPEC-00 1.1 | Thêm vào SPEC-00 1.1 ngay (không đợi PR) |
| 09.4 | P3 | 1 | 2 | 0 | 2 | 1 | 2 | 8 | Không cột Test; phụ thuộc "SPEC-05 (khung app), SPEC-04 Kit" | Phụ thuộc `WP-05.3`, `WP-05.5`, `WP-04.8` |
| 01.14 | P4.0 | 2 | 2 | 2 | 1 | 2 | 0 | 9 | Trùng 08.P5.5: cùng `WorkspaceService`, file khác (`workspace_svc/` vs `workspace_service.rs`) | Chủ duy nhất 01.14 (và một WP SPEC-01 cho phần bật P5); 08.P5.5 chỉ còn `ui-api` workspace + test MCP |
| 01.15a | P4.0 | 2 | 1 | 2 | 2 | 2 | 1 | 10 | 08a ghi "WP-01.15 (nhóm A, D1 đến D16)" | Sửa 08a (R3-07) |
| 02.18 | P4.0 | 2 | 1 | 2 | 2 | 2 | 2 | 11 | | |
| 08.P4.2 | P4 | 2 | 2 | 2 | 2 | 0 | 2 | 10 | Phụ thuộc "P2 (`derive::rail`...)" | `WP-02.8`, `WP-02.9`, `WP-02.11` |
| 08.P4.4 | P4 | 1 | 0 | 2 | 2 | 2 | 0 | 7 | Ghi "`derive::header` ... chưa có WP trong SPEC-02" trong khi WP-02.8 / 02.19 đã nhận | Xoá câu đó, trỏ 02.8 + 02.19 |
| 08.P4.15 | P4 | 2 | 2 | 2 | 2 | 1 | 1 | 10 | Kết quả cổng lưu đâu chưa rõ | Thêm `docs/qa/native/gates/G4-<os>.md` (R3-11) |
| 08.P5.1 | P5 | 2 | 2 | 2 | 2 | 1 | 0 | 9 | Trùng WP-02.11 (cùng `core-vm/src/workspace/*`, cùng golden) | 08.P5.1 thành hàng "= WP-02.11 + 02.20" như 08.P4.1 |
| 08.P5.5 | P5 | 1 | 1 | 1 | 2 | 1 | 0 | 6 | Xem 01.14 | Như 01.14 |
| 08.P5.11 | P5 | 2 | 2 | 2 | 2 | 2 | 2 | 12 | | |
| 08.P5.18 | P5 | 2 | 1 | 1 | 1 | 1 | 0 | 6 | "RAM UI <= 250 MB tổng", soak 1 lượt: lệch X7 + Y9 | Xong khi: A ≤ 350 ở lượt R, A1 ≤ 250 ở lượt Q (SPEC-09 G5); chạy WP-09.8 |
| 03.10W-a | P5 | 2 | 1 | 2 | 2 | 1 | 2 | 10 | Phụ thuộc "SPEC-05 khung app" | `WP-05.3`, `WP-05.5` |
| 08.P6.2 | P6 | 2 | 2 | 2 | 2 | 1 | 2 | 11 | | |
| 08.P7.3 | P7 | 2 | 2 | 2 | 2 | 1 | 2 | 11 | Phụ thuộc "`term-core` client (P5)" | `WP-03.2` |
| 08.P7.12 | P7 | 1 | 1 | 1 | 1 | 2 | 2 | 8 | Hàng mac "Như P7.11" | Chấp nhận được; ghi test XCTest + kịch bản cụ thể |
| 08.P8.8 | P8 | 1 | 0 | 1 | 1 | 0 | 2 | 5 | Bước "gauge, 3 dialog"; xong khi "CTX-* đạt"; phụ thuộc "WP-04 gauge" | Liệt kê id dòng parity; phụ thuộc WP-04.x có số |
| 08.P9.6 | P9 | 1 | 0 | 1 | 2 | 0 | 1 | 5 | Phụ thuộc **P11 (BuildClean)**: G9 không đóng được trước P11 | Xem câu hỏi 3 |
| 08.P10.14 | P10 | 1 | 1 | 1 | 2 | 1 | 2 | 8 | "tất cả WP P10" | Liệt kê 08.P10.1 đến 13 |
| 08.P11.12 | P11 | 1 | 1 | 1 | 1 | 1 | 0 | 5 | "soak 8 giờ" 1 lượt, "tổng UI <= 250" | Theo G11 SPEC-09: A1 ≤ 250 và A ≤ 350, 2 lượt nếu chạy soak |
| 10.12 | P12 | 0 | 1 | 1 | 2 | 1 | 2 | 7 | File chạm "mục 6" | Liệt kê thư mục gỡ (từ mục 6.2) |
| 09.16 | P12 | 2 | 1 | 0 | 1 | 0 | 2 | 6 | Phụ thuộc "SPEC-10 (`core-instance`), SPEC-01 (WP vault)" | `WP-10.1`, `WP-01.V`, `WP-01.17` |

Tổng hợp: 57 WP, 28 WP đạt 10 đến 12, 12 WP 8 đến 9, **17 WP dưới 8** (tập trung P0 và P8 đến P11). Theo cả 273 hàng (đo độ dài cột): bước ≤ 15 ký tự ở 26 hàng (SPEC-02 02.4, 02.10, 02.13, 02.19, 02.20, 02.22; SPEC-03 spike; SPEC-04 04.9, 04.10 không có mục Bước; SPEC-05 05.1, 05.8, 05.11; SPEC-06 06.5, 06.8, 06.13; 08a P7.9; 08b P8.8, P9.6, P11.10; SPEC-10 10.12, 10.13), toàn bộ 17 WP SPEC-09 không có cột Test.

## 2. Bảng sót RESOLUTIONS

Đã biết (không nhắc lại chi tiết): 08a SVC-004 (dòng 70, đang D15), SVC-007 (dòng 73, D20), SVC-020 (dòng 86, D20) phải là D23, D24, D25; DECISIONS chưa sửa R2A-24; SPEC-09 4.5 tên build QA; cột `applies_embed` WP-09.0.

| Mục | Chỗ còn sót | Sửa |
|---|---|---|
| Y1 | 08a dòng 34, 54, 93, 259, 409, 423: "D1 đến D22"; dòng 54, 259: "WP-01.15 (nhóm A, D1 đến D16), WP-01.16 (nhóm B, D17 đến D22)" (SPEC-01 đã chia 01.15a / 01.15b, D23, D25 thuộc nhóm A, D24 ở 01.14) | "D1 đến D25"; "WP-01.15a (D1 đến D7, D10, D23), WP-01.15b (D8, D9, D11 đến D15, D25), WP-01.14 (D16, D24), WP-01.16 (D17 đến D22)"; dòng 93 bỏ câu "nếu SPEC-01 thêm D23 ..." |
| Y1 | SPEC-09 dòng 422 (`services-always-on`) và 623 (G4): "D1 đến D22" | "D1 đến D25" |
| Y11 (mỗi việc 1 WP) | S1: 03.S1 + 05.2; S5: 05.2 + 06.S5 + 07.0; `WorkspaceService`: 01.14 + 08.P5.5; workspace model: 02.11 + 08.P5.1; soak: 09.8 + 03.13 + 08.P5.18 | R3-03 |
| X7, Y9 | 08.P5.18 "RAM UI <= 250 MB tổng", soak 1 lượt; 08.P11.12 "tổng UI <= 250 MB", soak 1 lượt | Viết theo SPEC-09 G5 / G11 |
| X8 | 06.S2 phụ thuộc 06.0 (P3); 03.S2 phụ thuộc "UniFFI 0.33 setup (SPEC-06)" | Phụ thuộc "không" |
| X1 | S8 không có WP (chỉ có tên trong PLAN mục 5, SPEC-09 G0) | R3-01 |
| X21 | "rev GPUI" ở 03.S1, 07.0, SPEC-07 rủi ro dòng 619, SPEC-00 dòng 85 | "cặp pin WP-05.0 (`GPUI_PIN.md`)" |
| X26, R2A-24 | 08b SET-027 và WP-08.P10.5: "8 palette"; DECISIONS C3 "8 palette next" | "7 palette" (hoặc theo câu `themes`) |
| X17, Y11 | SPEC-00 1.1 `spikes/native/s1-term-win ... s8-pty-keep` lệch tên thư mục trong WP (`s1/*`, `s4/*`, `s5/*`, `s5-webview/**`, `s5-webview-mac/*`, `s6-uniffi-mac/*`, `s7-editor-mac/*`, `s0-pin/*`) | R3-10 |
| Y11, R2A-29 | SPEC-09 4.5 và Q7 dùng id `bridgeAgent`; trang r3 và PLAN dùng `e2eAgent` | Đổi thành `e2eAgent` |
| Y3 / Y4 | Không thấy sót (`embed=pane`, `embed=services`, `hostGlobals` chỉ còn trong dòng lịch sử) | |
| X20, X22, X24, X13, Y2, Y5 | Không thấy sót | |
| Y14 | 08b cột "Test" của WP dùng tên ngắn (`agent-perm`, `usage-*`, `run-multi`), không theo `e2e/<nhóm>/<tên>` | Đổi khi viết `wp.json`, `e2e-coverage.mjs` sẽ bắt |
| Y6 | 02.0f phụ thuộc 01.14a (nhãn P3) | Nhãn 01.14a thành cuối P1 |

## 3. Bảng cổng G0 đến G12

Nguồn lệnh: PLAN mục 5, 6; SPEC-09 mục 7 (bảng đủ lớp + bộ + ngưỡng). Lệnh / script **có tên ở mọi cổng**. Thiếu chung: **không cổng nào ghi ai chạy** (SPEC-09 9.3 chỉ nói "`npm run qa` do chủ nhân chạy"), **không có 1 lệnh chạy cổng**, kết quả chỉ có chỗ lưu ở G0 (một phần), G5, G12.

| Cổng | Lệnh / script | Ai chạy (hiện ghi) | Kết quả lưu (hiện ghi) | Thiếu |
|---|---|---|---|---|
| G0 | 8 spike, `perf/soak.mjs` rút gọn, adapter CDP 09.9, `e2e-baseline.mjs`, `qa-do` S4 | không ghi | REPORT spike rải rác (`spikes/native/s3/REPORT.md`, `research/S5-result.md`); CSV baseline | S8 không WP; thống nhất `spikes/native/<sN-tên>/REPORT.md` + `docs/qa/native/gates/G0.md` (bảng 8 spike: đạt / phương án / ai duyệt) |
| G1 | `cargo test --locked -j 4` 2 workspace, `npm test`, CDP so mốc, `headless.rs`, `inventory` / `contract`, prefs 7.2, vault 7.3, L0 `core-pty` | không ghi | `e2e-baseline-4.1.csv` (mốc), không có báo cáo cổng | E2E CDP cần build Tauri (R3-02); file kết quả |
| G2 | `cargo test -p core-vm --test golden`, `-p term-core`, `-p ui-api`, replay, `golden-export.mjs --check`, i18n parity, contrast | không ghi | `golden.lock` | file kết quả (nhẹ, agent chạy được) |
| G3 | smoke `group shell`, CDP trên embed, `instance-matrix.mjs`, `shell-crash-recover`, `qa-remote`, `remote-host-real`, `mcp-tools-matrix`, `services-always-on`, L6 | không ghi | `gate-times.csv` | cần VM sạch, 2 máy, build QA; file kết quả |
| G4 | golden `derive::*`, `group monitor`, ảnh, `QA-MON`, `qa-remote`..., `parity-ids-check`, `e2e-coverage`, `budget.mjs --group monitor` | QA tay: chủ nhân + `jin-qa` | `.planning/native-ui/qa/monitor.md` | báo cáo cổng; duyệt ảnh đầu (X13) ai, ở đâu |
| G5 | G4 + `group workspace`, `group terminal`, `term-parity`, `latency.key`, soak 2 lượt x 2 nền tảng, ma trận 5 bản | không ghi | `docs/qa/native/g5-perf.md` | 4 đêm soak: ai bật, máy nào |
| G6 đến G11 | `group <nhóm>`, golden nhóm, `budget.mjs`, QA tay | chủ nhân (QA tay) | `.planning/native-ui/qa/<nhóm>.md` | báo cáo cổng |
| G12 | toàn bộ L0 đến L7, `check-no-bridge.mjs`, migrate máy thật, `cargo tree -i tauri` | không ghi | `docs/qa/native/g12.md` | |

Đề xuất (đưa vào `EXECUTION.md`):
- `scripts/gate.mjs G<n> --os win|mac [--part fast|night|manual]` đọc `docs/qa/native/gates.json` (mỗi cổng: danh sách lệnh, ngưỡng, máy, ai), chạy theo thứ tự, ghi `docs/qa/native/gates/G<n>-<os>-<yyyymmdd>.md` + `.json` (lệnh, exit code, số test, link CSV / ảnh diff), in OK / FAIL.
- Ai chạy: `--part fast` (L0, L1, L2, `parity-ids-check`, `e2e-coverage`) agent tự chạy; `--part night` (E2E đầy đủ, soak, ma trận VM) chủ nhân bật hoặc agent nếu được cho phép (câu hỏi 1); `--part manual` (QA tay, duyệt ảnh) chủ nhân ký trong file kết quả.
- Checklist QA tay giữ ở `.planning/native-ui/qa/<nhóm>.md` (mẫu); kết quả mỗi lần chạy ghi vào file cổng, không sửa mẫu.

## 4. Tài liệu agent code cần mà chưa có

| # | Tài liệu | Hiện có | Cần thêm |
|---|---|---|---|
| 1 | `EXECUTION.md` | PROGRESS ghi "kế" | Thứ tự WP từng phase (đồ thị từ `wp.json`), mẫu prompt giao WP (gồm rule không comment, `-j`, không em dash, không build bản phát hành), mẫu báo cáo WP, nhịp commit / push trên `feat/new_engine_ui` (nhánh tạm `wp/*` + squash), máy chạy từng WP, lệnh cổng (mục 3) |
| 2 | `WP-INDEX.md` + `wp.json` | chưa | Parser phải xử lý: bảng gãy ở SPEC-01 dòng 575, SPEC-02 dòng 584 (dòng trống giữa bảng); SPEC-04 viết dạng danh sách; SPEC-09 thiếu cột Test; 10 hàng trỏ hoặc cột rỗng (05.12 đến 05.14, 06.15 đến 06.17, 06.S2, 10.0, 08.P4.1 / P4.4 "Cỡ -"). Mỗi WP thêm trường `os: win|mac|both|rust|web`, `machine`, `blockedBy` (câu hỏi `id`) |
| 3 | Quy ước Rust native | Rule chung trong đầu bảng WP từng spec; "≤ 400 dòng" chỉ ở SPEC-05 1.2 (apps/win) | Một mục chung (SPEC-00 mục 10 hoặc `docs/native/conventions.md`): theo skill `rust-conventions`, file ≤ 400 dòng cho **mọi crate mới** (`host-core`, `core-vm`, `ui-api`, `term-core`...), không comment, error model SPEC-00 mục 6, log SPEC-00 mục 7, `-j 4`; script kiểm dòng cho Rust (hiện chỉ có `mac-arch-check.mjs` cho Swift) |
| 4 | Quy ước Swift | SPEC-06 đầu file + mục 1.2, `mac-arch-check.mjs` | Format / lint (swift-format có hay không), đặt tên test, `@MainActor`, cách gọi façade; đủ để agent không phải đọc cả SPEC-06 |
| 5 | Chạy dev từng app | Không có | `docs/native/dev.md` + mục trong `scripts/jin-scripts.json`: Windows `cargo run` trong `apps/win` với `CCM_DATA_DIR` tạm, `CCM_WEB_DIST`, `demo-fixture`; mac `node scripts/mac-core.mjs` + `xcodegen generate` + `xcodebuild -scheme Orrery -configuration Debug`; cách bật bridge E2E; cách chạy song song với bản Tauri đang dùng |
| 6 | Cấu trúc repo mới | SPEC-00 1.1 | Thêm ngay `apps/web-host`, `apps/e2e-native`, `docs/qa/native/`, `docs/perf/native/`, bảng tên thư mục spike (R3-10) |
| 7 | Quy trình review sau mỗi WP | Không có | Agent code: tự review + `npm run qa` / `cargo test` crate đổi + báo cáo theo mẫu; main: soát diff, `code-review` mức medium cho WP M / L, opus cho WP chạm consent / vault / PTY / remote / MCP; điều kiện merge |
| 8 | `.code_index/` cho phần native | Mỗi bảng WP ghi "cập nhật `.code_index/`" | Danh sách module file mới (`host-core.md`, `core-vm.md`, `ui-api.md`, `term-core.md`, `native-win.md`, `native-mac.md`, `e2e-native.md`), mỗi file ≤ 8 KB, dòng `lookup.md` mẫu; `index-check.mjs` vào bộ nhanh |
| 9 | Bảng máy | Câu `machines` | Mỗi WP ghi máy: Rust + mac chạy trên Mac; `apps/win` + WebView2 + Narrator chỉ trên Windows; agent ở máy này không biên dịch được `apps/win` |

## 5. Findings

| ID | Mức | Chỗ | Vấn đề | Sửa cụ thể |
|---|---|---|---|---|
| R3-01 | Cao | PLAN mục 5, G0; SPEC-01 01.17; SPEC-06 06.6; SPEC-09 G0 | Spike S8 không có WP; 2 WP phụ thuộc "S8" | Thêm vào SPEC-01 bảng 8: `01.S8 | Spike giữ session PTY (X1) | spikes/native/s8-pty-keep/* (bản sao tối thiểu core-pty + host giả) | 1. stdin EOF giữ hub 10 phút; 2. pty-session.json 0600; 3. host giả adopt; 4. kill -9 host, mở lại trong 30 s; 5. hết hạn thoát | kịch bản PLAN mục 5 S8, 6 pane (shell + Claude Code), Windows + mac | REPORT.md đủ 4 điều kiện S8 | không | M`. Đổi phụ thuộc 01.17, 06.6 thành `01.S8` |
| R3-02 | Cao | SPEC-09 9.3 dòng 777; SPEC-01 mục 8 đầu bảng; SPEC-05, 06 "chủ nhân build"; mọi cổng | Rule chủ nhân "không tự build để verify" mâu thuẫn với: SPEC-01 bảo agent chạy `cargo test` + `npm run qa`, SPEC-09 bảo agent không chạy test nặng; mọi "xong khi" có E2E / app mở được (06.0 "chủ nhân build") nên agent không tự đóng WP được, không "một mạch" | Chủ nhân chốt (câu hỏi 1); ghi một luật duy nhất vào `EXECUTION.md` và thay câu ở SPEC-09 9.3 |
| R3-03 | Cao | 03.S1 / 05.2; 05.2 / 06.S5 / 07.0; 01.14 / 08.P5.5; 02.11 / 08.P5.1; 09.8 / 03.13 / 08.P5.18 | Còn 5 việc có 2 đến 3 WP (Y11), file đích khác nhau (`host-core/src/workspace_svc/` vs `host-core/src/workspace_service.rs`) | Chủ: S1 = 03.S1 (05.2 bỏ); S5 = 07.0 (06.S5 thành hàng trỏ); `WorkspaceService` = 01.14 + thêm `01.18` "WorkspaceService bên thực thi 38 action (P5)", 08.P5.5 chỉ `ui-api` workspace + test MCP, file theo 01.14; workspace model = 02.11 + 02.20, 08.P5.1 thành hàng "= WP-02.11"; soak = 09.8 |
| R3-04 | Cao | V1-4, mọi WP "Nửa Win / mac", mọi cổng "2 nền tảng" | Không WP nào ghi máy; agent trên Mac không build / test `apps/win` (GPUI, WebView2, `windows` crate) và ngược lại; cổng chờ cả 2 nửa | `wp.json` thêm `machine`; EXECUTION chia 2 hàng đợi (Mac: Rust chung + mac; Windows: win), WP chung Rust chạy `cargo test` trên cả 2 trước khi đóng |
| R3-05 | TB | SPEC-01 dòng 575; SPEC-02 dòng 584 | Dòng trống giữa bảng: 01.14a đến 01.17 và 02.18 đến 02.22 không còn nằm trong bảng khi render, script bảng bỏ sót | Xoá dòng trống |
| R3-06 | TB | SPEC-09 mục 10; SPEC-04 mục 7; 10 hàng trỏ | SPEC-09 không có cột Test (17 WP); SPEC-04 khác khuôn; hàng trỏ để trống cột | Thêm cột Test cho SPEC-09 (vd 09.0: "`node scripts/e2e-baseline.mjs --dry` liệt kê 131 script, CSV đúng cột"); hàng trỏ ghi "xem WP-xx" ở mọi cột |
| R3-07 | TB | 08a (6 chỗ), SPEC-09 (2 chỗ) | Sót D1 đến D22, WP-01.15, SVC-004 / 007 / 020 | Bảng mục 2 |
| R3-08 | TB | 08.P9.6; 06.S2; 03.S2; 06.4; 08.P8.8; 08.P11.8; 08.P4.2; 08.P5.1; 09.16; 02.14; 03.13; 10.12; 05.3 | Phụ thuộc lùi phase (P9 chờ P11; spike P0 chờ P3) hoặc không phải id WP ("P2", "WP-04 gauge", "SPEC-10", "mọi WP trên", "G11") | Mọi ô phụ thuộc chỉ chứa id WP hoặc id spike; script `wp-index.mjs --check` báo id treo và cạnh lùi phase |
| R3-09 | TB | 08.P5.18, 08.P11.12 | Ngưỡng RAM và soak lệch X7 / Y9 | Chép đúng ngưỡng G5 / G11 của SPEC-09 |
| R3-10 | TB | SPEC-00 1.1; WP spike | Tên thư mục spike và nơi lưu kết quả lệch | Chốt: `spikes/native/{s0-pin, s1-term-win, s2-term-mac, s3-ime, s4-tray-win, s5-webview, s6-uniffi-mac, s7-editor-mac, s8-pty-keep}/REPORT.md`; `research/S5-result.md` bỏ |
| R3-11 | TB | SPEC-09 mục 7; PLAN mục 6 | Cổng không có người chạy, không có file kết quả, không có lệnh gộp | Mục 3 của file này |
| R3-12 | TB | DECISIONS V1-1, C3, C12, C15 | Chưa có dấu sửa sau R1 / R2 (đã biết R2A-24) | Thêm cột "Sửa sau review": V1-1 → X21 câu `gpui`; C3 → X26 câu `themes`; C12 → câu `switch`; C15 → X7 câu `ram` |
| R3-13 | TB | SPEC-09 4.5, WP-09.0 | Đã biết. Thêm: dòng "Chặn release" `compile_error!` khi `e2e` + `ORRERY_CHANNEL` preview / stable sẽ chặn luôn bản QA (Y9) nếu QA dùng kênh preview | Ghi: build QA = profile `qa` (kế thừa `release`, `debug-assertions` off) + feature `e2e` + `ORRERY_CHANNEL=qa`; Swift configuration `QA`; `check-no-bridge.mjs` chỉ quét bản `preview` / `stable` |
| R3-14 | Thấp | SPEC-09 4.5, Q7 | `bridgeAgent` khác `e2eAgent` | Đổi tên |
| R3-15 | Thấp | SPEC-04 mục 7; SPEC-10 mục 9 | Thang cỡ khác (SPEC-04: S ≤ 1 ngày, M 2 đến 4, L 5 đến 10; còn lại: S ≤ 2, M 3 đến 6, L > 6; SPEC-10 "S nhỏ") | Một thang ở `EXECUTION.md`, các spec trỏ về |
| R3-16 | Thấp | 08.P4.4 | Câu "chưa có WP trong SPEC-02" đã lỗi thời | Xoá, trỏ 02.8 + 02.19 |
| R3-17 | Thấp | SPEC-01 01.14a; PLAN P3 | Nhãn phase 01.14a (P3) mà 02.0f (đầu P2) cần | Đổi nhãn "cuối P1" |
| R3-18 | Thấp | 03.S1, 07.0, SPEC-07 dòng 619, SPEC-00 dòng 85 | Còn chữ "rev GPUI" | Đổi theo X21 |
| R3-19 | Thấp | `scripts/jin-scripts.json` | `qa-remote` tả cách chạy cũ; chưa có mục native (`gate`, `wp-index`, `dev-win`, `dev-mac`) | Thêm khi làm 01.7 và EXECUTION |
| R3-20 | TB | SPEC-09 L7, 08a, 08b | Chỗ lưu QA tách 2 nơi (`.planning/native-ui/qa/*.md` vs `docs/qa/native/*`) không có luật | Mẫu checklist ở `.planning/native-ui/qa/`; kết quả chạy ở `docs/qa/native/gates/` |
| R3-21 | TB | mọi crate mới | Không có kiểm "file ≤ 400 dòng" cho Rust; `core-vm` port ~100 file TS dễ vượt | `scripts/native-arch-check.mjs` quét `apps/win/src`, `apps/core/crates/{host-core,ui-api,ui-base,core-vm,term-core,core-prefs,core-instance,core-syntax,ffi-swift}`, vào bộ nhanh |
| R3-22 | TB | 04.1, 05.0, 06.S7, 08.P9.7a/b, 01.17 | WP trên đường găng bị câu chờ chủ nhân chặn (`themes`, `legacyShape`, `gpui`, `editor`, `preview`) | `wp.json` trường `blockedBy`; luật chung: làm theo mặc định trang r3, đổi khi có trả lời; riêng 08.P9.7a / 7b chỉ mở 1 nhánh sau câu `preview` |

## 6. Đường găng và chỗ dễ kẹt

Đường găng (theo phụ thuộc WP thật):
`05.0` → `03.S1` / `03.S3` / `07.0` / `01.S8` (P0) → `01.0` → `01.1` → ... → `01.6` (7 WP nối tiếp) → `01.7` (L, `git mv` 118 file) → `01.11` → `01.13` → `01.14a` → `02.0f` → `06.0` → `06.2` → `06.3` (mac P3). Nhánh Windows: `01.17` → `10.1` → `05.3` → `05.5` → `07.2` → `09.4` → `09.11` (G3). Song song: `02.6` (golden, có spike) → `02.8` / `02.11` (L) → `01.14` → `01.15a/b`, `01.16`, `02.18` (P4.0) → P5 (`03.10W-a/b`, `03.10M-a/b`, `08.P5.*`).

Chỗ agent code dễ kẹt nhất, xếp theo mức:
1. **Không tự đóng WP được** vì luật build (R3-02): gần như mọi WP P3 trở đi có "xong khi" là E2E / app mở.
2. **Một máy, hai nền tảng** (R3-04): WP "W+M" ở 08b giao 1 agent sẽ kẹt nửa kia.
3. **02.6 golden spy**: proxy `asserted` chưa chứng minh; fail thì toàn bộ L1 (cổng G2, G4 đến G7) đổi cách. Cần kết quả spike trước khi giao 02.7 trở đi.
4. **GPUI chưa rõ API**: `#[gpui::test]` cần GPU hay không (SPEC-09 Q6), API input / chụp ảnh cho bridge (09.4 "xác nhận API input"), IME. Agent sẽ phải đọc mã `gpui-pre`; nên có 1 WP spike nhỏ "bridge GPUI" trong P0 cùng 05.0.
5. **01.7 và 01.9**: diff lớn, xung đột với việc khác trên `apps/shell` (SPEC-01 rủi ro đã ghi); cần khoá nhánh lúc làm.
6. **Duyệt ảnh native đầu tiên từng màn** (X13): mỗi cổng hàng chục màn x theme, chờ chủ nhân; dễ thành nút cổ chai (câu hỏi 2).
7. **Hàng P8 đến P11 mỏng** (08.P8.8, 08.P9.6, 08.P11.8...): agent phải tự đọc bảng parity để suy bước; chấp nhận được vì bảng parity chi tiết, nhưng phụ thuộc phải sửa (R3-08).

## 7. Câu hỏi cần chủ nhân

Chỉ quyết định chủ nhân phải chốt, không trùng 30 câu trang r3.

1. **Quyền build / chạy test của agent trong dự án native** (`agentBuild`). Đề xuất: agent được chạy `cargo test`, `cargo build` debug / QA, `xcodebuild` Debug / QA, `npm run qa`, E2E nhóm của WP mình; bản phát hành (Preview / stable, ký, notarize) và soak 8 giờ vẫn chủ nhân bật. Không cho thì mọi WP P3 trở đi dừng ở "báo lệnh", không chạy một mạch được.
2. **Duyệt ảnh native đầu tiên** (`snapshotApprove`). Đề xuất: duyệt theo lô mỗi cổng trên 1 trang HTML (ảnh Win + mac cạnh nhau, nút OK / sửa), không duyệt từng màn khi đang làm WP.
3. **RUN-043 đến 045 (build clean nối từ Run) chờ BuildClean của P11** (`buildCleanPhase`). Đề xuất: dời phần BuildClean dùng chung lên P9 (cùng 08.P9.6) để G9 không chờ P11.
4. **Một nền tảng xong trước** (`gateSplit`). V1-4 chốt song song và nghiệm thu cùng lúc. Nếu một nửa chậm hơn 1 cổng: chờ, hay cho cổng đạt riêng nền tảng đó và phát Preview riêng nền tảng đó? Đề xuất: chờ (giữ V1-4), nhưng cho phát Preview riêng nền tảng xong trước để dogfood.
