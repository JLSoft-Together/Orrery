# R2: Review test, độ phủ, dữ liệu user, phát hành (sau khi sửa R1)

Review vòng 2, góc B + C, 09/12/2026. Reviewer độc lập, chỉ đọc: không sửa spec, không sửa code, không commit.

Đã đọc: `PLAN-native-ui.md` (mục 1, 3 đến 7, 11), `SPEC-09` (đủ), `SPEC-10` (mục 3, 4, 5.5 đến 5.7, 7, 9), `SPEC-01` (mục 5.1, 8, 9, 13), `SPEC-02` (C3 đến C6, D), `SPEC-00` mục 2.4, `SPEC-08a` (mục 0.1, P4.0, cột "Kiểm bằng" toàn file), `SPEC-08b` (cột "Kiểm" toàn file), `SPEC-07` mục 5.3, `reviews/R1-testing-data.md`, `R1-coverage.md`, `RESOLUTIONS-R1.md`, `R1-applied-{A,B,C}.md`. Không tin bảng applied: mọi kết luận "đạt" dưới đây đã đọc nội dung spec.

Kiểm chéo code (nhánh `feat/new_engine_ui`): `scripts/qa-remote.mjs`, `apps/pwa/e2e/run.mjs`, `apps/pwa/e2e/peer/{Cargo.toml,src/main.rs}`, `apps/core/crates/core-desk/src/update/pick.rs`, `apps/core/crates/core-desk/src/mcp/tools.json`, `apps/shell/e2e/` (131 file).

Script đếm đã chạy (lưu ở scratchpad, không vào repo): đếm id parity theo mẫu `^\| [A-Z]+-[0-9]{3}[a-z]? \|`, đếm trùng, so prefix 08a / 08b, phân loại cột "Kiểm bằng" theo `G:` `E:` `S:` `Q:` `U:`.

Quy ước mức giữ như R1: **Cao** = mất dữ liệu user, phá "tuyệt đối không được phá", hoặc cổng không chứng minh được hành vi chính. **TB** = lỗ test có thể lọt lỗi thấy được, hoặc spec mâu thuẫn nhau. **Thấp** = cải thiện, không chặn phase.

## 1. Tóm tắt

- R1 xử lý thật phần lớn: vault (WP-01.V), khoá một bản (`core-instance` + mutex / socket plugin), asset cầu 4.2, định nghĩa RAM A / A1 / B / C, golden bằng spy, prefs `rev` + flush, `--os-input`, id parity không còn trùng (664 dòng 08a, 426 dòng 08b, 0 id trùng, 0 prefix chung).
- 4 lỗ mới mức Cao: (1) `qa-remote.mjs` không chạm app desktop (dùng peer giả `pwa-e2e-peer` tự xưng "Orrery Desk"), phần Rust của nó sẽ chạy 0 test sau khi `remote/` dời sang `host-core` mà vẫn báo xanh, nên "qa-remote ở mọi cổng từ G4" là cổng giấy cho cả dịch vụ phone P4.0; (2) soak G5 / G12 chạy bản release không có bridge nên không chấm được A1 ≤ 250 (chính tiêu chí C15 của chủ nhân), `latency.key` và "nội dung pane không rác"; (3) 2 bản kê dịch vụ nền lệch nhau (SPEC-01 D1 đến D22 nhóm A / B, SPEC-08a SVC-001 đến SVC-020 mức R / Rd) và điều kiện xong WP-08.P4.0a mâu thuẫn với việc ghim page tới P5; (4) số tool trong `mcp-tools-matrix` 3 chỗ 3 số (12, 15, 25) và lịch chạy 3 chỗ 3 khác (G3 đến G11, G4 đến G12, chỉ G3 / G4 / G5 cho `qa-remote`).
- Sửa X1 sinh xung đột: `instance.json` có 2 bên ghi (SPEC-00: `orrery-core` ghi và xoá khi hết hạn; SPEC-10: app ghi `ctlToken` + mục `pty`), chưa có quy tắc gắn chéo kênh / chéo bản.
- Thời gian bộ test không thực tế: khoảng 430 kịch bản E2E mỗi nền tảng với mục tiêu "toàn bộ < 45 phút" ở `--jobs 2` nghĩa là trung bình 12,5 giây mỗi kịch bản gồm cả mở app; thêm 2 kịch bản bắt buộc chờ ẩn 10 phút, phạm luật "kịch bản > 60 s phải tách". Chưa có ngân sách thời gian cho bộ nhanh mỗi commit.

## 2. Bảng findings

### 2.1 Mức Cao

| ID | Mức | Spec + mục | Vấn đề | Bằng chứng | Sửa cụ thể |
|---|---|---|---|---|---|
| R2B-01 | Cao | SPEC-09 T14, mục 7 (G4 đến G12); SPEC-01 mục 13 (D15, D17, D18); SPEC-08a P4.0 (SVC-001 đến SVC-004, WP-08.P4.0a), SPEC-08b REM-027, REM-028 | **`qa-remote.mjs` không kiểm app desktop**, nên mọi chỗ dùng nó làm bằng chứng cho dịch vụ phone P4.0 là cổng giấy. Phần `e2e` chạy PWA với peer giả `pwa-e2e-peer` (chỉ phụ thuộc `core-remote-proto`, tự đặt `NAME = "Orrery Desk"`); phần `rust` chạy `cargo test -j 6 remote::` trong `apps/shell`, sau WP-01.7 (`git mv shell/src/remote host-core/src/remote`) bộ lọc khớp 0 test, cargo vẫn exit 0 và script báo `OK`. Summary, `ws.*`, push choice, start remote không cần page (ngoại lệ 7, 8) của app native chưa có E2E thật nào | `scripts/qa-remote.mjs:72-78` (`cwd: apps/shell`, `ok: r.code === 0`), `:81-87`; `apps/pwa/e2e/run.mjs:27-28` (`peerExe` trong `apps/core/target/debug`); `apps/pwa/e2e/peer/Cargo.toml` (chỉ `core-remote-proto`), `peer/src/main.rs` (`pub const NAME: &str = "Orrery Desk"`); SPEC-01 WP-01.7 bước 1 | (a) Sửa `qa-remote.mjs` phần `rust`: chạy `cargo test -p host-core remote::` trong `apps/core` và fail khi tổng pass = 0 (WP-01.7 sửa luôn script). (b) Kịch bản mới `remote-host-real` (WP-09.11, nhóm `remote`): build `e2e` của app native thật, PWA headless (Playwright WebKit / Chromium của `apps/pwa/e2e`) ghép qua relay local, kiểm `ws.snapshot` sau khi cửa sổ ẩn và mọi view đóng, `ws.patch` khi `seed workspace` đổi, push có 3 nhãn masked khi có menu chờ, tap nhãn gõ đúng phím. (c) G4 đến G12 ghi rõ "`qa-remote.mjs` (phone) + `remote-host-real` (host)"; REM-027, REM-028 thêm `E:remote-host-real` |
| R2B-02 | Cao | SPEC-09 mục 6.4 (T-0, điều kiện 1, 4, 6), mục 7 (G5, G12); PLAN mục 1.3, G5 | **Soak G5 / G12 không chấm được tiêu chí C15 chính**. Mục 6.4 chọn bản release đã ký cho G5 / G12 và tự ghi "khi bridge không sống chỉ chấm số A"; A1 ≤ 250 (UI, đúng câu của C15) cần `host_core_bytes` từ allocator đếm chỉ có ở build `e2e`. Điều kiện 4 (`latency.key` mỗi wake) và 6 (so tổng dòng scrollback qua `terminal.text`) cũng là lệnh bridge, không chạy được trên bản release. Kết quả: 2 cổng quan trọng nhất chỉ chấm A ≤ 350 | SPEC-09:459 (A1 cần build `e2e`), :490 (`host_core_mb` "chỉ có khi bridge sống"), :522 (G5 / G12 bản release), :526 (wake gọi `latency.key`), :531 ("chỉ chấm số A"), :534, :536 | Chạy 2 lượt ở G5 / G12: lượt **R** bản release đã ký 8 giờ, sampler ngoài, chấm A, CPU, độ dốc, crash, gõ bằng PresentMon / Instruments; lượt **Q** build `qa` (bridge, tối ưu như release) 8 giờ cùng kịch bản, chấm A1, điều kiện 4, 6. Hoặc tách A1 khỏi allocator: đo bằng `vmmap` / ETW heap theo module (ghi rõ phương pháp). Sửa bảng G5 / G12 mục 7 ghi đủ 2 lượt; thêm thời gian vào kế hoạch (R2B-13) |
| R2B-03 | Cao | SPEC-01 mục 13 (D1 đến D22, nhóm A / B); SPEC-08a P4.0 (SVC-001 đến SVC-020, mức R / Rd, WP-08.P4.0a đến e); SPEC-07 mục 4.3 | **2 bản kê dịch vụ nền lệch nhau, cổng G4 không biết chấm theo bản nào**. Không có bảng ánh xạ D sang SVC. Lệch cụ thể: D7 share mode và D22 chip workflow không có dòng SVC; D8 toast CI "A, P4.0" (Rust nhận) nhưng SVC-019 "toast CI giữ ở webview tới P7"; D17 summary "B, bật P5" nhưng SVC-003 mức "R"; D18 `ws.*` "B, bật P5" nhưng SVC-001 "Rd" bật ở P4.0. WP-08.P4.0a "xong khi `qa-remote.mjs` xanh khi Vue `embed=app` đóng" trái với chính quy tắc Rd / nhóm B (page ghim sống, là bên thực thi tới P5). Cờ tắt composable cũng 2 tên: `__ccmShell.native.<service>` (SPEC-01, SPEC-07 `nativeOwns`) và `ccm.native.hostGlobals` + query `chrome=none` (SPEC-08a), trong khi E2E "1 nguồn badge / tray / notification" dựa vào cờ này | SPEC-01:635-666; SPEC-08a:56-97 (`:59` cờ `ccm.native.hostGlobals`, `:91` WP-08.P4.0a, `:85` SVC-019); `rg -c hostGlobals` chỉ có ở 08a, `__ccmShell.native` chỉ ở SPEC-01, 07 | Chọn SPEC-01 mục 13 làm nguồn duy nhất (D1 đến D22); SPEC-08a P4.0 thêm cột `D#` cho mỗi SVC, thêm 2 dòng cho D7, D22, sửa mức theo nhóm (SVC-001, 002, 003 thành "B, code P4.0, bật P5"); SVC-019 tách toast CI (bật P7) khỏi checkpoint / checklist; WP-08.P4.0a đổi điều kiện thành "golden + `remote-host-real` xanh với `Route::Page`; lặp lại với `Route::Native` ở G5". Một tên cờ: `__ccmShell.native.<service>`; `scripts/parity-ids-check.mjs` kiểm thêm mọi D# có ít nhất 1 SVC |
| R2B-04 | Cao | SPEC-09 mục 4.9 (`mcp-tools-matrix`), mục 7 G3, G4, G12; SPEC-01 mục 5.1, 13; SPEC-07:524; PLAN mục 6 G3 | **`mcp-tools-matrix` và `qa-remote` không có định nghĩa thống nhất**. Số tool: SPEC-01 5.1 "12 tool phía workspace" (đã gồm 3 `run_*`); SPEC-09 4.9 "15 tool (12 workspace + 3 `run_*`, tổng 25)" đếm `run_*` 2 lần; SPEC-01 mục 13 và SPEC-07 "gọi đủ 25 tool". Lịch: SPEC-09 G4 đến G12; SPEC-07 `mcp-tools-matrix` G3 đến G11, `qa-remote` G3, G4, G5; PLAN G3 có `qa-remote xanh` nhưng SPEC-09 hàng G3 không có. G3 là bản Preview đầu tiên chủ nhân dùng hằng ngày, MCP đi qua bridge embed mới, nhưng không cổng nào kiểm 12 tool ở G3 | SPEC-01:342-352, :626, :637; SPEC-09:406, :591-592, :600; SPEC-07:524; PLAN:118; `tools.json` có 25 tool | Chốt ở SPEC-09 4.9: `mcp-tools-matrix` gọi **đủ 25 tool** (`tools.json`), kiểm riêng 12 tool workspace có route đúng phase; chạy **G3 đến G12**. `qa-remote` + `remote-host-real` (R2B-01) chạy G3 đến G12. Sửa SPEC-01, SPEC-07, PLAN trỏ về SPEC-09 4.9, không tự ghi số |

### 2.2 Mức TB

| ID | Mức | Spec + mục | Vấn đề | Bằng chứng | Sửa cụ thể |
|---|---|---|---|---|---|
| R2B-05 | TB | SPEC-00 mục 2.4 bước 2, 3; SPEC-10 mục 3.1; SPEC-01 WP-01.17, WP-10.1 | **`instance.json` có 2 bên ghi** (vấn đề mới từ X1). SPEC-00: `orrery-core` ghi file (pid, cổng, token reattach, hạn) và xoá khi hết hạn. SPEC-10: app ghi `{pid, channel, version, ctlToken, startedAt, pty?}` sau khi ctl nghe. Hệ quả: app mới ghi đè file trước khi đọc mục `pty` cũ thì mất token, không `adopt` được; `orrery-core` cũ hết hạn xoá file đang chứa `ctlToken` của app mới, bản mở sau không `link` / `show` được. Chưa có quy tắc gắn chéo: Preview crash, chủ nhân mở 4.2 Tauri trong 10 phút thì 4.2 có `adopt` `orrery-core` của Preview (giao thức `term-proto` có thể khác) không | SPEC-00:145-146; SPEC-10:90; SPEC-10 WP-10.1 bước 2 ("ghi `instance.json` (gồm mục `pty`)") | Tách 2 file: `instance.json` (app, `core-instance`) và `pty-session.json` (`orrery-core`, 0600). Thứ tự khởi động: lấy khoá, đọc `pty-session.json`, kiểm `proto` + `channel`, rồi mới ghi `instance.json`. `adopt` gửi `proto_version`; lệch thì `stop` session cũ có hỏi chủ nhân (hoặc theo câu hỏi mục 7). Test L0 `core-instance` + `core-pty`: `adopt_rejects_other_proto`, `expiry_does_not_touch_instance_json`; thêm hàng "crash Preview rồi mở 4.2 / 5.0" vào `instance-matrix.mjs` |
| R2B-06 | TB | SPEC-09 mục 2 (L5 "toàn bộ < 45 phút / nền tảng"), 4.9, mục 11 (kịch bản > 60 s phải tách); SPEC-08a, 08b cột Kiểm | **Ngân sách thời gian E2E không khớp số kịch bản**. Đếm cột Kiểm: 08a 104 id `E:` khác nhau (382 dòng có E), 08b 308 id `E:` khác nhau; cộng smoke khung + 9 kịch bản mục 4.9 ra khoảng 430 kịch bản mỗi nền tảng. 45 phút ở `--jobs 2` nghĩa là trung bình 12,5 s mỗi kịch bản gồm mở app sandbox + seed + thoát. `mcp-tools-matrix` và `services-always-on` mỗi cái chờ ẩn cửa sổ 10 phút, phạm luật 60 s, chạy ở 9 cổng x 2 nền tảng | script đếm (mục 5); SPEC-09:107, :406-407, :755 | Ghi số thật: ước 30 đến 45 s mỗi kịch bản, toàn bộ 2 đến 3,5 giờ mỗi nền tảng ở `--jobs 2`. Cho chạy nhiều kịch bản trong 1 lần mở app khi cùng `seed` (runner `--reuse-app` theo nhóm). Thay chờ 10 phút bằng lệnh bridge `app op:"evict"` / đồng hồ giả để kích hoạt điều kiện pool và hẹn giờ; giữ 1 lần chờ thật 10 phút chỉ ở G5, G12 |
| R2B-07 | TB | SPEC-09 mục 9 (`npm run qa`), mục 2 | **Không có bộ "nhanh mỗi commit" có ngân sách**. Mục 9 chỉ có map file sang test, không có thời gian max; rule `^apps/win/src/views/monitor/` kéo E2E nhóm `monitor` + `shots`, nghĩa là mỗi commit UI build app native (cargo `apps/win` hoặc `xcodebuild`) rồi chạy E2E. Không phân biệt "bộ commit" và "bộ cổng" (`--gate=G4`) về thời gian | SPEC-09:672-712 | Thêm bảng 3 bộ: **commit** (≤ 5 phút: L0 crate đổi, golden module đổi, L2 nếu chạm `ui-api`, typecheck; không build app, không E2E trừ cờ `--e2e`), **PR / tối** (≤ 45 phút: + L3 + E2E nhóm đổi), **cổng** (`--gate=Gn`, bảng thời gian ở R2B-13). `qa-fast.mjs` in ước lượng trước khi chạy và dừng khi vượt |
| R2B-08 | TB | SPEC-09 mục 7 G1, G3; PLAN mục 6 G1, G3; WP-09.0 | **So mốc E2E 4.1 theo đếm, không theo từng script**. PLAN G1 đúng: "mọi script pass ở mốc phải pass". SPEC-09 G1 / G3 ghi "số script pass ≥ mốc 4.1": 1 script hỏng bù bằng 1 script khác pass là đạt. G3 chạy 131 script trên embed của app native, nhưng nhiều script dựa vào Tauri (`desktop-only`, `csp`, `window-restore`, `v111q-launch-argv`) hoặc chỉ classic (`CLASSIC_ONLY` 6 script), không có danh sách "áp dụng được ở embed" nên G3 hoặc chắc chắn fail hoặc bị miễn tay. 131 file còn gồm helper `cdp.cjs`, `run.cjs` | SPEC-09:37, :81, :589, :591; PLAN:117-118 | WP-09.0 ra CSV theo tên script, cột `applies_embed` (yes / no + lý do). G1, G3 chấm theo tập: mọi script `pass` ở mốc và `applies_embed=yes` phải pass; script mới đỏ là fail cổng. Loại `cdp.cjs`, `run.cjs` khỏi mẫu số |
| R2B-09 | TB | SPEC-08a cột "Kiểm bằng" (E: tên kịch bản dạng `monitor-card`); SPEC-08b cột "Kiểm" (E: dạng test id `agent.turn-review.open`); SPEC-09 mục 4.3, 4.4, 4.8 | **Mã E2E trong 2 file parity không cùng loại**, `e2e-coverage.mjs` không ánh xạ được. 08a dùng id kịch bản (374 tham chiếu dạng `-`, 1 dạng `.`); 08b dùng dạng test id node (310 tham chiếu, toàn dạng `.`), mà SPEC-09 4.3 quy định `.` là test id phần tử, file kịch bản đặt tên `<nhóm>-<luồng>.e2e.mjs`. Ngoài ra các id dùng trong P4.0 (`telegram.unpaired-ignored`, `mcp.run`, `mcp.notify`, `notify-basic`, `toast-basic`, `inbox-answer`, `shell-links`) không có trong bảng 4.8 / 4.9 của SPEC-09 | script đếm; SPEC-09:265, :303, :373-412; `rg -c` các tên trên chỉ ra ở 08a / 08b | Chốt: cột Kiểm ghi `E:<meta.id kịch bản>`; 08b đổi 308 mã sang `<nhóm>-<luồng>` (script thay hàng loạt, báo số chỗ). `e2e-coverage.mjs` đọc `meta.id` mọi file trong `apps/e2e-native/scenarios`, fail khi mã trong cột Kiểm không có file hoặc có file mà không dòng parity nào trỏ tới |
| R2B-10 | TB | SPEC-08a, 08b cột Kiểm; SPEC-09 G4 ("mỗi dòng parity có id + kịch bản E2E hoặc lý do") | **Dòng parity chưa có cách kiểm, và id parity mới thêm kiểm yếu**. Không có mã kiểm: EXT-011, EXG-007, FPN-025, FPN-030 ("chưa kiểm"), ICO-005; 08a còn 34 dòng chỉ QA tay, 40 dòng chỉ snapshot, 136 dòng chỉ golden. Id R1 thêm: PHD-013 (`AgentStatusChip`) chỉ `S:` + `Q:`, không golden dù SPEC-01 D22 ghi golden; MON-037 "G:agentStatus (viết mới nếu chưa có test)"; ZMH-001 kiểm bằng `E:shell-done` (kịch bản thông báo shell xong, không liên quan zoom) + `Q:QA-MON-25`; LPRV-014 chỉ `E:flutter.states` | `rg` dòng parity: SPEC-08a:1014 (EXT-011), :1060 (EXG-007), :1114, :1119, :1201, :143, :253 | Bắt buộc mỗi dòng không phải "Bỏ" có ít nhất 1 mã máy chấm (G / E / S / U); dòng chỉ Q phải ghi lý do. EXT-011, EXG-007, FPN-025, FPN-030 thêm `E:` khi P7 / P9 xong (ghi cổng thật). ZMH-001 đổi `E:shell-zoom-hud`; PHD-013 thêm `G:agentStatus` + `E:workspace-status-chip` (fixture `.orrery/status.json`). `parity-ids-check.mjs` báo dòng thiếu mã |
| R2B-11 | TB | SPEC-02 mục D (D7, `asserted` qua proxy `expect`), SPEC-09 mục 3.1 bước 6 đến 8; SPEC-08a cột Kiểm (`G:<x> (viết mới)` 10 chỗ) | **Golden spy (X14) còn 3 chỗ chưa chạy được**. (a) `asserted` "lấy bằng proxy ghi lại truy cập trong `expect`": `expect(fn(x)).toEqual(obj)` so cả object nên mọi trường thành asserted; giá trị nguyên thuỷ không giữ được danh tính để nối với output của spy; chưa có spike. (b) Bước 7 đòi chạy 2 TZ "kết quả phải trùng", nhưng module theo ngày (`usage`, `recap`, `away`, break reminder) phải khác nhau theo TZ; ghi `env` mà lại đòi trùng là mâu thuẫn. (c) 10 chỗ golden "viết mới" (MON-030, MON-033, MON-036, MON-037...) không có test gốc để spy, quay lại đúng tình trạng R1B-08 (input chép tay) | SPEC-02:15, :513-515; SPEC-09:142-144; `rg -c 'viết mới'` SPEC-08a = 10 | WP-02.6 thêm spike 1 ngày trên 3 module (`commitGraph`, `usage`, `sessionSort`): đo tỉ lệ trường asserted bắt đúng; không đạt thì `asserted` khai tay theo từng `it` trong `targets.ts`. Bước 7 đổi: case có `env.tz` so với chính TZ đó; chỉ module đánh dấu `tz_free` mới đòi trùng 2 TZ. Golden "viết mới": viết test vitest trước trên code TS (vẫn chạy), rồi spy; ghi luật này vào SPEC-02 D7 |
| R2B-12 | TB | SPEC-02 C3 dòng `rev`, C5 bước 2; SPEC-10 4.1 bước 8; SPEC-09 7.2 (b), (c) | **`rev` toàn cục làm `Merge {newer:true}` có thể đè thay đổi mới hơn** (vấn đề mới từ X15). Khi localStorage có `prefsRev` lớn hơn file, page gửi mọi key khác file; key A do native / Rust đổi gần đây nhưng page giữ bản cũ cũng khác file, nên bị đè ngược. Thêm: flush "trong panic hook trước abort" khi panic xảy ra ở thread đang giữ khoá prefs thì hook chờ khoá, app treo thay vì thoát | SPEC-02 C3 (`rev` một số cho cả file), C5 bước 2 ("gom key khác nhau gửi ... `newer: true`") | Ghi `rev` theo key (`revs: {key: n}` trong `prefs.json` và `ccm-shell.prefsRevs` trong localStorage); merge chỉ nhận key có rev page > rev file của key đó. Panic hook dùng `try_lock` + bản sao `ArcSwap` snapshot cuối, không chờ khoá. Test: `newer_merge_does_not_override_newer_native_key`, `panic_while_prefs_locked_still_exits` |
| R2B-13 | TB | SPEC-09 mục 7, 6.4, 7.1; SPEC-10 WP-10.1, 10.5 | **Không có bảng thời gian + tài nguyên cho bộ đầy đủ mỗi cổng**. G5 gộp: 2 soak 8 giờ (2 nền tảng, thêm lượt Q ở R2B-02 thành 4), kịch bản "dùng thật", 1 lần lạnh thật sau khởi động máy, term-parity, ma trận instance 5 bản x 3 thứ tự x 3 kiểu mở x 2 OS (90 tổ hợp, cần VM macOS 14, macOS 15, Windows 10 sạch), 5 ngày dogfood. Ma trận ở G3 còn liệt kê bản 5.0 chưa tồn tại | SPEC-09:538, :588-600, :604; SPEC-10 WP-10.1 | Thêm mục 7.5 "Thời gian và máy": mỗi cổng ghi giờ máy ước tính theo lớp, máy nào (Win, Mac, VM), chạy ngày / đêm; giới hạn 90% CPU / RAM áp cho runner. Ma trận G3 chỉ {4.0.11, 4.1.0, 4.2.N, Preview}; 5.0 vào ở G5 |
| R2B-14 | TB | SPEC-09 mục 8.1 (QA-MON-01 đến 18); SPEC-08a mục P4 QA (QA-MON-01 đến 25) | **2 checklist QA-MON khác nội dung, trùng số**. SPEC-09 QA-MON-10 là share mode, 08a QA-MON-10 là subagent orbit; SPEC-09 QA-MON-11 kill `orrery-core`, 08a QA-MON-11 done list. WP-08.P4.0d chấm "QA-MON-18 và QA-MON-20" theo 08a, SPEC-09 giao file `qa/monitor.md` theo bản của nó | SPEC-09:626-646; SPEC-08a:344-365, :94 | SPEC-08a là nguồn dòng QA nhóm (đúng luật "WP feature viết checklist"); SPEC-09 8.1 đổi thành "mẫu khuôn", chuyển 4 dòng riêng (QA-MON-11, 11b, 16, 17) sang 08a với số mới QA-MON-26 trở đi |
| R2B-15 | TB | SPEC-01 D19, SPEC-08a SVC-005 (E2E `telegram.unpaired-ignored`), SPEC-08b dòng `telegram.*` | **Ngoại lệ 3, 4 (Telegram) không có cách chạy E2E**: không có Bot API giả trong fixture (SPEC-09 4.6 không có `telegram`); SPEC-01 D19 ghi "E2E Telegram hiện có" nhưng `apps/shell/e2e` không có script Telegram nào | `ls apps/shell/e2e` (131 file, không có tên telegram); SPEC-09:349-357 | Thêm fixture `telegram`: server Bot API giả (HTTP loopback, `getUpdates` / `sendMessage` / callback) chọn bằng biến `CCM_TELEGRAM_API` chỉ trong build `e2e`; kịch bản `telegram-paired-submit`, `telegram-unpaired-ignored`, `telegram-send-button` ở G4 (Rd qua page) và G5 (Native). Sửa D19 bỏ chữ "hiện có" |
| R2B-16 | TB | SPEC-10 mục 4.4, D4 của R1B; SPEC-10 WP-10.9 | **Dữ liệu user còn 3 dòng của bảng 21 chưa có kế hoạch test**: D8 (profile WebView2 dùng chung: thoát bản chính rồi mở Preview ngay khi process WebView2 cũ còn sống, env option khác), D12 (Codex `config.toml`, DeepSeek `~/.codewhale` có ghi đường dẫn exe tuyệt đối không: đổi thư mục cài 4.x sang 5.x làm hỏng), D5 (sessionStorage mất queue / resume khi "Thoát và mở" đổi kênh, chưa ghi vào hộp thoại). D4 màn chặn mac "cài 4.2 mở 1 lần" chưa có test | `rg` không ra "đường dẫn tuyệt đối", "mở Preview ngay" trong mọi spec; `sessionStorage` chỉ ở SPEC-02, 08a (không ở SPEC-10 3.2) | SPEC-10 4.6 thêm 3 dòng: (16) profile WebView2 chéo kênh, test mở liền trong 2 s; (17) `rg` các chỗ ghi đường dẫn exe vào file ngoài data dir (WP-10.4), test đổi thư mục cài; (18) hộp thoại đổi kênh liệt kê "prompt queue, lịch resume trong phiên sẽ mất". WP-10.9 thêm E2E màn chặn mac |
| R2B-17 | TB | SPEC-09 mục 6.7, mục 7 G11; PLAN mục 1.4, 9 | Số cũ còn sót sau X7, X26: báo cáo vẽ "vạch ngưỡng 250 MB" (phải 2 vạch A 350, A1 250); G11 "ngân sách tổng ≤ 250" không nói A hay A1; PLAN 1.4 "~191 key", mục 9 "Token 23 theme"; 08a QA-MON-25, EDT-007, QA-FIL-23 "23 theme"; SPEC-04 / 08b SET-031 "24 tập" trong khi SPEC-09 G2 ghi "22 theme thực + 4 alias" | SPEC-09:577, :599; PLAN:13, :167; SPEC-08a:365, :1134, :1326; SPEC-04:172, :504 | Thay hết theo SPEC-09 1.1; ghi rõ "24 tập resolved = 9 tập next + 15 cũ" là đơn vị test contrast, khác "22 theme chọn được" |
| R2B-18 | TB | SPEC-09 bảng T7 (mục 0) | T7 vẫn ghi "chỉ giai đoạn parity mới so với ảnh baseline web (`docs/qa/baseline`, 68 ảnh)", trái X13 và mục 5.3 (bỏ so pixel với web) | SPEC-09:15 vs :434 | Sửa T7 theo 5.3 |

### 2.3 Mức Thấp

| ID | Mức | Spec + mục | Vấn đề | Bằng chứng | Sửa |
|---|---|---|---|---|---|
| R2B-19 | Thấp | SPEC-09 mục 7.4 | `parity-ids-check` "fail khi một id xuất hiện 2 lần ở bất kỳ chỗ nào": id được nhắc trong văn bản nhiều lần (SVC-001 6 lần, BRW-015 4 lần), đọc theo chữ thì script luôn fail | `rg -n SVC-001` 6 chỗ | Ghi rõ: chỉ đếm ở vị trí đầu hàng bảng |
| R2B-20 | Thấp | SPEC-01 WP-01.V, SPEC-10 WP-10.0, SPEC-09 WP-09.16 | Sửa / test vault có 3 WP chủ | 3 dòng WP | Giữ WP-01.V làm chủ; WP-10.0 và 09.16 chỉ tham chiếu |
| R2B-21 | Thấp | SPEC-09 mục 10 | WP-09.15 nằm sau 09.16; số WP lệch thứ tự | SPEC-09:743-744 | Đổi số |
| R2B-22 | Thấp | SPEC-01 mục 13 D2 | "E2E kiểm `FakeUi::badge`": `FakeUi` là fake của L0, không có trong E2E | SPEC-01:647 | Đổi thành L0 + E2E đếm qua bridge `status-item` |

## 3. Trạng thái finding R1B, R1C mức Cao / TB (đọc nội dung spec)

| Id | Kết quả | Chỗ (đã đọc) | Ghi chú |
|---|---|---|---|
| R1B-01 vault | Đạt | SPEC-01 WP-01.V; SPEC-10 4.3, WP-10.0; SPEC-09 7.3 | 3 WP chủ (R2B-20) |
| R1B-02 PTY crash | Một phần | SPEC-00 2.4; SPEC-01 WP-01.17; SPEC-09 4.9 `shell-crash-recover`; PLAN S8 | `instance.json` 2 bên ghi, chưa có quy tắc gắn chéo (R2B-05) |
| R1B-03 khoá một bản | Đạt | SPEC-10 3.1 (lớp tương thích mutex + socket plugin), WP-10.1; SPEC-09 7.1 | Ma trận G3 có bản 5.0 chưa tồn tại (R2B-13) |
| R1B-04 lai MCP / toast / push | Một phần | SPEC-01 5.1, 5.3 (`RoutedWorkspace`), 13; SPEC-08a P4.0; SPEC-09 4.9 | Số tool, lịch chạy lệch (R2B-04); `qa-remote` không kiểm host (R2B-01) |
| R1B-05 nâng cấp 4.0 / 4.1 | Đạt | SPEC-10 5.5, 5.6 (asset cầu, mẫu `_`), 4.4, WP-10.3, 10.10 | |
| R1B-06 RAM | Một phần | SPEC-09 6.1, 6.6 | Còn "250" ở 6.7, G11 (R2B-17); A1 không chấm được ở G5 / G12 (R2B-02) |
| R1B-07 cổng giấy | Một phần | SPEC-09 T12, G1, G3, 5.3 | Đếm thay vì theo tập (R2B-08); T7 còn so web (R2B-18); dòng parity thiếu mã (R2B-10); mã E không ánh xạ được (R2B-09) |
| R1B-08 golden | Một phần | SPEC-02 D7, D; SPEC-09 3.1 bước 6 đến 9 | 3 chỗ chưa chạy được (R2B-11) |
| R1B-09 prefs mất ghi | Một phần | SPEC-02 C3, C5, C6; SPEC-10 4.1 bước 8 đến 10; SPEC-09 7.2 | `rev` toàn cục, panic hook chờ khoá (R2B-12) |
| R1B-10 phím thật | Đạt | SPEC-09 T13, 4.4, 4.4a | |
| R1B-11 feed | Đạt | SPEC-10 5.4, WP-10.10 (`feed-*` prerelease, kiểm `releases/latest`) | |
| R1B-12 dmg universal | Đạt | SPEC-10 5.6 bước 7, WP-10.10 `release-assets-check.mjs` | |
| R1B-13 hạ cấp 5.0 | Đạt | SPEC-10 mục 7, WP-10.14 | Cờ `rollback` chờ chủ nhân (đã có trong 21 câu) |
| R1B-14 lag monitor | Đạt | SPEC-09 QA-MON-11, 11b, `monitor-stale-resync` | Trùng số QA-MON (R2B-14) |
| R1B-15 crash trong process | Đạt | SPEC-09 4.2 `app crash {where}`, 4.9 | |
| R1B-16 IME | Đạt | SPEC-09 4.8 dòng Terminal (`ime.replay`), SPEC-05 7.3 | |
| R1B-17 bàn phím | Đạt | SPEC-09 4.9 `a11y-tab-walk` | |
| R1B-18 DPI | Đạt | SPEC-09 4.9 `display-dpi`, 5.3 | |
| R1B-19 theme / i18n | Một phần | SPEC-09 4.8, 4.9 `i18n-no-raw-keys`, `theme-switch-all` | 22 / 23 / 24 còn lẫn (R2B-17) |
| R1B-20 không WebView2 | Đạt | SPEC-10 WP-10.5 | |
| R1B-21 checklist 4 chỗ | Đạt | SPEC-10 4.6 dòng 12 đến 15, WP-10.2 | Còn D5, D8, D12 (R2B-16) |
| R1B-22 đo trên bản qa | Một phần | SPEC-09 6.3, 6.4 | Sửa sang bản release làm mất A1, `latency.key` (R2B-02) |
| R1B-23 flaky | Đạt | SPEC-09 mục 11 | |
| R1B-24 khoá Preview | Đạt | SPEC-10 5.7 bước 3 | |
| R1B-25 Gatekeeper | Đạt | SPEC-10 5.6 bước 7 | |
| R1B-26 bridge chung | Đạt | SPEC-09 4.5 (`compile_error!`, job CI) | |
| R1B-27 HOME sandbox | Đạt | SPEC-09 mục 2, 4.9 `sandbox-no-write-home` | |
| R1C S1 dịch vụ nền | Một phần | SPEC-01 13, SPEC-08a P4.0 | 2 bản kê lệch (R2B-03) |
| R1C S2 nguồn `ws.*` | Một phần | SPEC-02 B1b `derive::remote_summary` P4.0; SPEC-08a SVC-002, 003 | Mức / phase lệch, E2E host không có (R2B-01, 03) |
| R1C S3 chip workflow | Một phần | SPEC-08a MON-037, PHD-013; SPEC-01 D22 | PHD-013 không golden, MON-037 golden "viết mới" (R2B-10) |
| R1C S4 rule Sensitive | Đạt | SPEC-08b SET-054a (`G:sensitiveRules E:settings.access-sensitive`) | Mã E dạng test id (R2B-09) |
| R1C S6 27 chuỗi action | Đạt | SPEC-01 5.1 bảng Viewer / Telegram; WP-01.0 test inventory | |
| R1C S7 `forward-key`, `fwp-state` | Đạt | SPEC-08a BRW-015; SPEC-08b LPRV-014; SPEC-07 2.9 | |
| R1C T1 id trùng | Đạt | 08b đổi prefix; SPEC-09 7.4 | Script đếm: 0 trùng, 0 prefix chung |
| R1C T2, T3, T4 | Đạt | SPEC-08a P4.0 (SVC-003, 005, 013) | |
| R1C T5 toast CI | Một phần | SPEC-08a SVC-019 vs SPEC-01 D8 | Lệch phase (R2B-03) |

## 4. Cổng G0 đến G12

"Khách quan" = có số / exit code máy chấm. "Giấy" = điều kiện ghi trong spec nhưng không đo được hoặc đo sai đối tượng.

| Cổng | Kiểm tra cụ thể | Khách quan | Lệnh / script / file | Còn giấy |
|---|---|---|---|---|
| G0 | S1 đến S8 (số: 100 MB `cat`, 60 fps, < 16 ms, FFI < 1 ms / 64 KB, 2 000 event/s, 20k dòng < 300 ms, 6 pane gắn lại trong 30 s); baseline Tauri; mốc E2E 4.1 | Phần lớn có | `apps/e2e-native/perf/soak.mjs --target tauri`, `scripts/e2e-baseline.mjs`, `docs/qa/native/e2e-baseline-4.1.csv` | S3 IME chỉ video QA tay; S5 "Ctrl+K < 50 ms" chưa nói đo bằng công cụ nào |
| G1 | cargo test core + shell, `npm test`, so mốc E2E, `headless.rs`, `inventory` / `contract`, prefs 190 key + kill -9, vault, `stdin_eof_keeps_session` | Có | `cargo test --locked -j 4`, `host-core/tests/headless.rs`, `ui-api/tests/*`, WP-09.16 | So mốc theo số đếm (R2B-08) |
| G2 | golden `asserted`, replay, i18n 8 452 x 2, contrast, `golden.lock`, ratchet | Có | `cargo test -p core-vm --test golden`, `golden-export.mjs --check` | Cơ chế `asserted` chưa chứng minh (R2B-11) |
| G3 | smoke khung, `ids_coverage`, CDP cũ trên embed, `instance-matrix.mjs`, `shell-crash-recover`, L6 lần đầu, update Preview cũ lên mới, `i18n-no-raw-keys`, `display-dpi`, `sandbox-no-write-home` | Một phần | `run.mjs --group shell`, `scripts/instance-matrix.mjs` | Không có `mcp-tools-matrix` / `qa-remote` dù PLAN, SPEC-07 có (R2B-04); CDP embed không có danh sách áp dụng (R2B-08); ma trận có bản 5.0 (R2B-13); "update từ Preview cũ" không có ở Preview đầu tiên |
| G4 | parity 100% (122 dòng + 20 SVC), `group monitor`, ảnh, QA-MON, `qa-remote`, `mcp-tools-matrix`, `services-always-on`, `monitor-stale-resync`, `parity-ids-check`, `budget.mjs` | Một phần | `run.mjs --gate G4`, `scripts/parity-ids-check.mjs`, `perf/budget.mjs --group monitor` | `qa-remote` không chạm host (R2B-01); 2 bản kê dịch vụ (R2B-03); 2 checklist QA-MON (R2B-14); Telegram không chạy được (R2B-15) |
| G5 | + workspace / terminal, `term-parity` 30 case, `latency.key` + PresentMon / Instruments, throughput, soak 8 giờ x 2, "dùng thật", 5 ngày dogfood, S8 trên app thật, `vmmap` | Một phần | `perf/term-parity.mjs`, `perf/soak.mjs`, `perf/startup.mjs` | A1, điều kiện 4, 6 không chấm được trên bản release (R2B-02) |
| G6 | `group files`, golden `fileLinks` / `jsonTree` / `markdown`, 20k dòng < 300 ms, gõ < 16 ms | Một phần | `run.mjs --group files` | EXT-011, EXG-007, FPN-025, FPN-030 không có mã kiểm nên "100%" chỉ đạt khi miễn (R2B-10) |
| G7 | `group git`, golden diff / graph, 10 diff thật, conflict 3 chiều, `fixtures/git-repo` | Có | `run.mjs --group git`, `fixtures/git-repo.mjs` | |
| G8 | `group agent / chat / mcp`, ngoại lệ 1, 5, 6 | Có | `run.mjs --group agent,chat,mcp` | |
| G9 | `group run / devices / webview`, overlay S5 | Một phần | `run.mjs --group webview` | "Overlay xử lý đúng theo SPEC-07" không có số (nên dùng ngưỡng S5: Ctrl+K < 50 ms, không nháy đo bằng `frames`) |
| G10 | `group settings / remote`, `qa-remote`, pairing giữ sau migrate | Một phần | `run.mjs --group settings,remote` | Pairing / push với điện thoại thật tuỳ Q10.4 của 08b; `qa-remote` dùng peer giả (R2B-01) |
| G11 | `group disk / usage / history`, treemap, đủ ảnh theme, ngân sách | Một phần | `run.mjs --group disk,usage,history` | "Ngân sách tổng ≤ 250" không rõ A / A1 (R2B-17) |
| G12 | L0 đến L5 đủ 2 nền tảng, soak 8 giờ x 2 bản release, migrate 4.1.x / 4.2.x (qua asset cầu), `check-no-bridge.mjs`, không còn Tauri / CodeMirror / xterm | Một phần | `scripts/check-no-bridge.mjs`, `cargo tree -i tauri`, WP-09.15 `scenarios/migrate/*` | A1 không chấm (R2B-02); SPEC-09 G12 chưa ghi rõ "qua 4.2.N" như PLAN |

## 5. Dịch vụ nền P4.0: test, E2E, cổng bắt đầu

`qa-remote` và `mcp-tools-matrix` theo SPEC-09 có ở G4 đến G12 (hàng G5 đến G11 "như G4", G12 ghi rõ); SPEC-07 ghi khác (R2B-04). Cột "D#" là ánh xạ con dựng từ nội dung, spec chưa có (R2B-03).

| SVC | D# | Test L0 / golden | E2E | Từ cổng | Thiếu |
|---|---|---|---|---|---|
| 001 remote phone | D15, D18 | L0 routing | `qa-remote` | G4 | Không E2E host thật (R2B-01) |
| 002 board `ws.*` | D18 | golden summary, L0 `ws.patch` | `qa-remote` | G4 | như trên |
| 003 summary | D17 | golden `remoteSummary.test.ts` | `qa-remote` | G4 (mức R) / bật P5 (D17) | Phase lệch |
| 004 push + guard | D5 (phần push) | L0 che secret, 120, 3 nhãn | `push` (script cũ classic-only, viết lại ở G10) | G10 | Không E2E ở G4 |
| 005 Telegram inbound | D19 | L0 unpaired | `telegram.unpaired-ignored` | G4 | Không có Bot API giả (R2B-15) |
| 006 12 tool MCP | D16, D20 | L0 `workspace_routing_matrix` | `mcp-tools-matrix` | G4 | Số tool lệch (R2B-04) |
| 007 executor action | (38 action + 27 chuỗi) | inventory `viewer_map.rs` | không | G1 | |
| 008 `run_*` | D16 | L0 mirror | `mcp.run` | G4 | Tên không có trong SPEC-09 (R2B-09) |
| 009 badge | D2 | golden `notify` | đếm qua `shell-done` | G4 | |
| 010 tray waiting | D3 | golden | không | G4 | |
| 011 notification | D1 | golden `notify`, `projectNotify` | `notify-basic` | G4 | |
| 012 menu toast + Inbox | D5, D6 | golden `menuToast`, `menuQueue` | `menu-queue`, `inbox-answer` | G4 | |
| 013 crash + nhắc báo lỗi | D11 | L0 crash file | `shell-crash-recover` | G3 | |
| 014 nhắc nghỉ | D10 | golden đồng hồ | `toast-basic` | G4 | |
| 015 check update | D13 | L0 máy trạng thái | không | G4 | |
| 016 away | D12 | golden `away` | không | G4 | |
| 017 resources | D14 | L0 poll gate | không | G4 | |
| 018 toast | D4 | golden `toasts` | `toast-basic`, `mcp.notify` | G4 | |
| 019 CI, checklist, checkpoint | D8, D9, D21 | L0 checkpoint | `v111-checklist` | G4 | Toast CI lệch phase |
| 020 deep link, phím guest | (SPEC-01 links) | không | `shell-links`, `webview-browser` | G3 | |
| (không có) | D7 share mode | golden `shareMode` | `share-mode` (G4) | G4 | Thiếu dòng SVC |
| (không có) | D22 chip workflow | golden (D22) | không | G5 | Thiếu dòng SVC, PHD-013 yếu |

## 6. Dữ liệu user: bảng 21 dòng của R1B

| # | Nơi | Giữ / migrate | Test | Rollback | Spec | Trạng thái |
|---|---|---|---|---|---|---|
| D1 | `ccm/` | không đổi định dạng | băm trước / sau, `data-snapshot` G3, G5, G12 | 4.2 bỏ qua file mới, WP-10.14 | SPEC-10 4.2, 4.5, 4.6 | Đạt |
| D2 | `prefs.json` | import 4.2 | 190 key, kill -9, `rev`, TS reader | v1 giữ tên key | SPEC-02 C, SPEC-10 4.1, SPEC-09 7.2 | Một phần (R2B-12) |
| D3 | LevelDB WebView2 | đọc khi thiếu `prefs.json` | fixture thật WP-10.9 | 4.1 thấy dữ liệu cũ | SPEC-10 4.4 | Đạt |
| D4 | WKWebView mac | spike, màn chặn chỉ 4.2.N | spike WP-10.9 | như D3 | SPEC-10 4.4 | Một phần (màn chặn chưa test) |
| D5 | sessionStorage | không | không | | | Chưa (R2B-16) |
| D6 | keyring `Orrery` | không đổi, sửa vault 4.2.0 | L0 `Secrets` giả + máy thật G3 | | SPEC-01 WP-01.V, SPEC-10 4.3 | Đạt |
| D7 | Keychain Electron | giữ tới P12 | test `vault.rs` | | SPEC-10 4.3 | Đạt (không đo còn user Electron, chấp nhận) |
| D8 | profile WebView2 | dùng chung | không | | SPEC-10 4.4 | Chưa (R2B-16) |
| D9 | WKWebView cookie mac | mất ở Preview | release notes | | SPEC-10 2.3, 4.4 | Đạt |
| D10 | `orrery-bridge` + hook | `bridge-migrate` | đổi kênh 3 lần, file đang khoá | | SPEC-10 4.6 dòng 12 | Đạt |
| D11 | env MCP vào pane | cổng 4317 | `mcp-tools-matrix` | | SPEC-09 4.9 | Một phần (R2B-04) |
| D12 | Codex / DeepSeek config | không đổi | chưa kiểm đường dẫn exe | | | Chưa (R2B-16) |
| D13 | autostart | 1 mục chung | 4.6 dòng 11, `StartupApproved` | | SPEC-10 3.5, 4.6 | Đạt |
| D14 | scheme `agent-monitor` | installer ghi, tự ghi lại | ma trận instance (deep link) | | SPEC-10 3.4, 7.1 | Đạt |
| D15 | AUMID | theo kênh | 4.6 dòng 14 | | SPEC-10 | Đạt |
| D16 | TCC mac | hỏi lại | dòng QA | | SPEC-10 4.6 dòng 15 | Đạt |
| D17 | thư mục cài | cài đè, hook dọn sau lần chạy đầu | VM sạch WP-10.5 | cài tay NSIS Tauri, WP-10.14 | SPEC-10 5.5, 7 | Đạt |
| D18 | `updates/pending.json` | giữ | 4.6 dòng 13 | | SPEC-10 | Đạt |
| D19 | pairing, khoá E2E, push token | không đổi | `v97-device` tương đương, G10 pairing | | SPEC-10 4.2, SPEC-09 G10 | Một phần (host thật chưa kiểm, R2B-01) |
| D20 | userData Electron | không đọc | | | | Chấp nhận (Thấp) |
| D21 | `instance.json`, `ctl.sock` | theo phiên | L0 `core-instance` | | SPEC-10 3.1 | Một phần (2 bên ghi, R2B-05) |

Các điểm được giao kiểm riêng:
- **Vault (WP-01.V)**: đủ bước, đúng file:line (`vault.rs:17-18`, `:27-28`, `:168-187`, `:206-207`), test L0 + máy thật G3. Đạt.
- **Prefs 190 key + flush**: fixture 190 key, kill -9 3 mốc, flush quit / panic / installer / relaunch, > 4 MB báo lỗi, TS reader. Còn `rev` toàn cục và panic hook chờ khoá (R2B-12).
- **Giữ session PTY (S8, `CCM_PTY_GRACE`)**: S8 ở G0, L0 4 test ở WP-01.17, E2E `shell-crash-recover` G3, G5. Còn R2B-05.
- **Bắt buộc qua 4.2 + asset `_`**: `pick.rs:12-19` xác nhận regex lỏng chỉ khớp mẫu `-`; tên `Orrery_5.0.0_arm64.dmg` không khớp, asset cầu 4.2.N khớp. `release-assets-check.mjs` chạy `pick_asset` của `v4.0.0`, `v4.1.0`, 4.2.N, HEAD. Đạt.
- **Downgrade**: 5.x về 4.2 có `downgrade_roundtrip`, VM WP-10.14 cả 2 đường; 5.x về 4.1 ghi rõ mất chỉnh sau nâng cấp. Đạt (cờ `rollback` thuộc câu 16 đã có).

## 7. Độ phủ id parity (kết quả script)

| Kiểm | Kết quả |
|---|---|
| Số dòng parity | 08a 664 (gồm 20 SVC), 08b 426 |
| Id trùng trong 1 file | 0 |
| Prefix có ở cả 2 file | 0 (08b dùng `ACCT`, `ATCH`, `CLSH`, `XTN`, `SKEY`, `LPRV`, `STAT`) |
| 08b còn nhắc prefix cũ 08a | 0 |
| Dòng có `E:` | 08a 382 / 664, 08b 310 / 426 |
| Dòng không mã kiểm (bỏ dòng "Bỏ") | EXT-011, EXG-007, FPN-025, FPN-030, ICO-005 |
| Id R1 thêm | MON-037 (G viết mới + S), MON-038 (G + S), PHD-013 (S + Q), BRW-015 (E + Q), LAY-011 (G + E), NTF-010 (G + E), ZMH-001 (E sai kịch bản + Q), SET-054a (G + E), LPRV-014 (E); SVC-001 đến 020 xem mục 5 |

## 8. Thời gian chạy trên máy chủ nhân (giới hạn 90% CPU / RAM)

| Bộ | Spec ghi | Ước tính của reviewer | Nhận xét |
|---|---|---|---|
| L0 `apps/core` | < 4 phút (build ấm) | 4 đến 8 phút sau khi `host-core` nhận `remote/` (393 test), disk, golden | Khả thi nếu chỉ chạy crate đổi |
| L5 toàn bộ | < 45 phút / nền tảng | 2 đến 3,5 giờ / nền tảng (khoảng 430 kịch bản, 30 đến 45 s gồm mở app, `--jobs 2`) + 20 phút 2 kịch bản chờ ẩn | Không thực tế (R2B-06) |
| Bộ mỗi commit | không có | | Thiếu (R2B-07) |
| Bộ cổng G4 | không ghi tổng | khoảng 3 đến 5 giờ / nền tảng (L1, L3, L4, L5 nhóm, soak 1 giờ, `qa-remote` khoảng 10 phút) | Cần bảng (R2B-13) |
| Bộ cổng G5 | không ghi tổng | 2 x 8 giờ soak (4 x nếu thêm lượt Q) + ma trận 90 tổ hợp trên VM + 5 ngày dogfood | Cần lịch đêm và VM (R2B-13) |
| WP-09.0 mốc 4.1 | cỡ S | 131 x 3 lượt, mỗi lượt 10 đến 60 s mở Tauri: 1 đến 6,5 giờ mỗi nền tảng | Khả thi, chạy đêm |

## 9. Vấn đề mới do sửa R1 sinh ra

1. X1 giữ session: `instance.json` 2 bên ghi, gắn chéo kênh / bản chưa có quy tắc (R2B-05).
2. X15 `rev`: merge `newer` đè key mới hơn, panic hook có thể treo (R2B-12).
3. X3 + X23: 2 bản kê dịch vụ nền, 2 tên cờ tắt, điều kiện xong WP-08.P4.0a tự mâu thuẫn (R2B-03); `qa-remote` được nâng thành bằng chứng cho dịch vụ host mà nó không chạm (R2B-01).
4. R1B-22 (đo trên bản release) làm mất A1 và 2 điều kiện soak ở G5 / G12 (R2B-02).
5. X14 golden spy chưa giải được case không có test gốc và case phụ thuộc TZ (R2B-11).
6. X24 + X25: mã E 2 kiểu (kịch bản và test id) giữa 08a / 08b (R2B-09).

## 10. Câu hỏi cần chủ nhân quyết

Chỉ quyết định sản phẩm, không trùng 21 câu trong `migrate-engine/r3`.

1. **Buộc thoát có chủ ý** (Task Manager "End task", Force Quit, tắt máy khi app đang mở): coi như crash và giữ terminal trong thời gian giữ session, hay coi như thoát và đóng mọi pane ngay?
2. **Gắn chéo bản**: Preview crash rồi chủ nhân mở bản chính (hoặc ngược lại) trong thời gian giữ session: cho bản kia gắn vào terminal đang chạy (agent không chết, cần 2 bản cùng giao thức), hay đóng hết terminal cũ và khôi phục bằng `--resume`?
3. **Máy và thiết bị cho cổng**: chủ nhân có sẵn máy Windows + Mac chạy đêm, VM sạch (Windows 10 không WebView2, macOS 14, macOS 15) và 1 điện thoại cắm máy cho E2E remote thật không? Phần nào không có thì chấp nhận thay bằng QA tay ở cổng nào?
4. **Fixture từ dữ liệu thật** (190 key localStorage, thư mục `ccm/`, `Local Storage` LevelDB của máy chủ nhân, đã ẩn dữ liệu riêng): được commit vào repo, hay chỉ giữ trên máy chủ nhân và test đọc từ đường dẫn ngoài repo?
