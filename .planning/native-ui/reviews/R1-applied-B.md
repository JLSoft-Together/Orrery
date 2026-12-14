# R1 applied B: SPEC-05, SPEC-06, SPEC-07, SPEC-10

Agent B, 09/12/2026. Chuẩn: `RESOLUTIONS-R1.md` (X1 đến X26). Phạm vi chỉ 4 file trên. Mỗi file có mục cuối `## Lịch sử sửa`.

## 1. RESOLUTIONS

| Id | Áp | File + mục |
|---|---|---|
| X1 | Áp: bỏ câu "PTY sống qua crash UI", chế độ giữ session `CCM_PTY_GRACE` [chờ chủ nhân], gắn lại bằng mục `pty` trong `instance.json`, S8, E2E `shell-crash-recover` | SPEC-05 4.7a, R11, Q9; SPEC-06 3.1, 3.5, R3a, Q8; SPEC-10 3.1, 3.2 |
| X2 | Áp: `ui-base` (i18n, token), pump ở `host-core`, `ffi-swift` chỉ gọi `host_core::facade` | SPEC-05 1.1, 1.3, 5.4; SPEC-06 2.1, 3.1 |
| X4 | Áp: bỏ `WinWorkspace` / `MacWorkspace`, app cài `UiEffects` (`WinEffects` / `MacEffects`, `UiEffectsCallback`); `WorkspaceService` + `RoutedWorkspace` trong `host-core` | SPEC-05 1.2, 1.3, WP-05.5; SPEC-06 1.2, 2.1, WP-06.2; SPEC-07 4.5, 5.3 |
| X5 | Áp: 1 instance Vue fallback, router nội bộ, luật không huỷ | SPEC-07 W11, 4.1, 6.2, 6.3; SPEC-05 5.1; SPEC-06 6.1 |
| X6 | Áp: `embed=view&view=workspace&chrome=none`, bridge `workspace.snapshot` / `menu.queue`, cờ tắt **tên chốt `__ccmShell.native.<service> = true`** (giữ tên SPEC-01 mục 13) | SPEC-07 4.1, 4.2, 4.3 |
| X7 | Áp: số A (process app gồm host) / số B (webview) theo SPEC-09 6.1; A ≤ 350 MB [chờ chủ nhân]; pane mac 20 MiB | SPEC-05 9.5, Q10; SPEC-06 7.1, 7.5; SPEC-07 6.3 |
| X9 | Áp: Browser pane Windows overlay popup HWND (c) nếu S5.5 đạt; S5.5 đo cả (a) và (c), ngưỡng Ctrl+K < 50 ms | SPEC-07 W5, 2.1, 3.3, 7.1, S5.5; SPEC-05 5.1, 9.4 |
| X10 | Áp: `core-instance` là thiết kế duy nhất; Windows giữ mutex `dev.ccm.monitor-sim` + cửa sổ `-sic`; thêm mac nghe socket `/tmp/dev_ccm_monitor_si.sock` của plugin (đã đọc source plugin 2.5.5 `macos.rs:63-97`); ma trận chéo | SPEC-05 4.4; SPEC-06 3.2; SPEC-10 3.1, 3.2, WP-10.1 |
| X11 | Áp: asset cầu 4.2.N trong release `v5.x`; asset 5.x đổi mẫu `_` để không khớp regex lỏng 4.0 / 4.1 (`pick.rs:12-19`); áp cả Windows; giữ bộ đọc LevelDB + lớp tương thích tới khi bỏ đường 4.0 / 4.1; số ngày [chờ chủ nhân] | SPEC-10 2.1, 4.4, 5.1, 5.5, 5.6, 6.1, WP-10.3, 10.10; SPEC-05 8.4; SPEC-06 9.2 |
| X12 | Áp: WP-10.0 sửa vault trong 4.2.0 (`vault.rs:172-180`), test denied, test máy thật đổi chữ ký | SPEC-10 F9, 2.3, 4.3, WP-10.0; SPEC-06 F5, R5, WP-06.15 |
| X13 | Áp phần thuộc file: chạy lại bộ CDP cũ trên webview embed, snapshot native duyệt ảnh đầu | SPEC-05 WP-05.9; SPEC-06 8.2, WP-06.14 |
| X15 | Áp: flush đồng bộ khi quit / panic hook / trước installer, `rev`, > 4 MB báo lỗi, test 190 key | SPEC-10 4.1 bước 8 đến 10; SPEC-05 3.5, 4.7a; SPEC-06 3.3, 3.4 |
| X16 | Áp: build e2e không lấy focus, `os:true` chỉ với `--os-input` [chờ chủ nhân] | SPEC-05 7.1; SPEC-06 8.1 |
| X17 | Áp: đường dẫn Swift theo SPEC-06 1.2 (thêm target `WebHost/`); SPEC-07 thay 9 đường dẫn `apps/mac/Orrery/...` | SPEC-06 F8, 1.2; SPEC-07 toàn file |
| X18 | Áp: `AgentChoice` P5, `TextCompare` P7, pane `log` P7, thêm `ProjectSwitcher`, `WorktreeCleanup`, `WorktreeCompare`, `DiscardConfirm` (đã kiểm có file); tổng 48 | SPEC-07 4.6 |
| X19 | Áp: highlight editor qua `core-syntax` | SPEC-06 7.3 |
| X21 | Áp: pin cặp gpui-kit 0.13.0 + `gpui-pre =0.3.16` [chờ chủ nhân] | SPEC-05 0, Q1, WP-05.0 |
| X22 | Áp | SPEC-10 4.1 |
| X23 | Áp: bỏ câu "chưa cần", liệt kê dịch vụ nền, P4.0, không `embed=services` | SPEC-07 4.3 |
| X25 | Áp: `ccm:forward-key` (`guest_ipc.rs:85` phát, `App.vue:96` nhận) giữ tới P5, sau P5 vào keymap native | SPEC-07 2.9, 7.1, WP-07.10 |
| X26 | Áp: 35 push event, 10 trang Settings (`uiTypes.ts:13`), theme 22 + 4 alias, 131 E2E / 58 tên, 25 tool | SPEC-05 7.3, 9.1; SPEC-06 4, 8.2; SPEC-07 W8, 4.6 |
| X3, X8, X14, X20, X24 | Không thuộc 4 file (PLAN, SPEC-01/02/08/09) | |

## 2. R1A

| Id | Áp / không | File + mục / lý do |
|---|---|---|
| R1A-01 | Áp (X1) | SPEC-05 4.7a; SPEC-06 3.5 |
| R1A-02 | Áp (X2) | SPEC-05 1.1, 1.3; SPEC-06 2.1 |
| R1A-03 | Áp (X3 phần SPEC-07) | SPEC-07 4.3 |
| R1A-04 | Áp (X4) | SPEC-05, 06, 07 |
| R1A-05 | Áp (X5) | SPEC-07 W11, 5.3, 6.3 |
| R1A-06 | Áp: bảng cấu hình màn từng phase | SPEC-07 4.8 |
| R1A-07 | Áp (X7) | SPEC-05 9.5; SPEC-06 7.5 |
| R1A-08 | Không áp ở file B: cổng và thứ tự P0 thuộc PLAN / SPEC-09 (agent A, C) | |
| R1A-09 | Áp (X9) | SPEC-07 3.3, S5.5; SPEC-05 9.4 |
| R1A-10 | Áp: giao thức SPEC-09 (WS + subprotocol, `e2e-proto`), server `e2e-host`, adapter `src/e2e/` và `Sources/E2EBridge/`, test id `<feature>.<phần>.<khoá>`, `screenshot` ghi file, `metrics`; đề nghị SPEC-09 thêm `vm`, `menu`, `status-item`, `answer`, `notify-log` | SPEC-05 7; SPEC-06 8.1, 6.4, WP-06.16 |
| R1A-11 | Áp: 1 khoá, id debug `dev.ccm.orrery.shell` cả 2 nền tảng, cờ `ORRERY_E2E_NO_SINGLE` | SPEC-05 4.4; SPEC-06 1.3, 3.2 |
| R1A-12 | Áp: Preview mac `dev.ccm.monitor.preview` [chờ chủ nhân] | SPEC-06 F4, 1.3, 9.4, Q3; SPEC-07 W4, 2.4; SPEC-10 2.1, Q9 |
| R1A-14 | Áp: ngoại lệ FFI có tên `WebBootDto` qua `host_core::facade::web_boot` | SPEC-06 2.1; SPEC-07 4.1, 5.5 |
| R1A-15 | Áp: `Pump::snapshot()` không khoá | SPEC-05 5.3 |
| R1A-16 | Áp: `confirm_quit` async trên host-rt | SPEC-05 3.5; SPEC-06 3.3 |
| R1A-17 | Áp một phần: `core-syntax` + ghi hướng dùng chung buffer ở Rust; chi tiết `editor-core` thuộc SPEC-08a P6 | SPEC-06 7.3 |
| R1A-19 | Áp: mirror vendor + phương án B | SPEC-05 2.3, WP-05.0 |
| R1A-21 | Áp: kế hoạch quay lui, bản 4.2.N rollback | SPEC-10 7 |
| R1A-25 | Áp: gom 1 chỗ `HostCore::emit` | SPEC-05 1.3; SPEC-06 2.1 |
| R1A-26 | Áp: `Frame` / `FrameDto` SPEC-02 B4, code mẫu Swift sửa theo trường `changes.upserted / removed`, `terminal_order` optional | SPEC-05 5.3; SPEC-06 2.2 |
| R1A-27 | Áp: allowlist license mới | SPEC-05 WP-05.0 |
| R1A-29 | Áp ở SPEC-05 (E2E offset ngang = 0); SPEC-06 không thêm vì quy tắc Kit thuộc SPEC-04 và E2E chung SPEC-09 | SPEC-05 5.1 |
| R1A-30 | Áp: quét theo tên cụ thể | SPEC-06 2.1 |
| R1A-31 | Áp: `tray_state` ở `HostUi` SPEC-01 | SPEC-06 5.2, WP-06.2 |
| R1A-32 | Áp: tự ghi lại scheme (HKCU khi thiếu / trỏ exe mất; mac bản chính tự đặt handler) | SPEC-05 4.5; SPEC-06 5.6; SPEC-10 3.4 |
| R1A-33 | Áp: Settings cửa sổ riêng cả 2 nền tảng | SPEC-05 5.1; SPEC-06 4 |
| R1A-34 | Áp: display link chỉ khi có byte | SPEC-06 2.5 |
| R1A-35 | Áp: 1 sơ đồ feed GitHub Releases `feed-*` | SPEC-05 8.3; SPEC-06 1.3, 9.4; SPEC-10 5.4 |
| R1A-36 | Áp (X17) | SPEC-07 |
| R1A-13, 18, 20, 22, 23, 24, 28 | Không thuộc 4 file (SPEC-00/01/02/03, DECISIONS) | |

## 3. R1B

| Id | Áp / không | File + mục / lý do |
|---|---|---|
| R1B-01 | Áp (X12) | SPEC-10 4.3, WP-10.0; SPEC-06 F5 |
| R1B-02 | Áp (X1) | SPEC-05 4.7a; SPEC-06 3.5 |
| R1B-03 | Áp (X10) + ma trận `instance-matrix.mjs` | SPEC-10 WP-10.1 |
| R1B-04 | Áp: định tuyến theo action (`RoutedWorkspace`), ghim instance, `mcp-tools-matrix`, `qa-remote` G3 đến G5 | SPEC-07 5.3, 6.3 |
| R1B-05 | Áp (X11) | SPEC-10 5.6 |
| R1B-06 | Áp (X7) | SPEC-05 9.5; SPEC-06 7.5 |
| R1B-07 | Áp phần thuộc file (X13) | SPEC-05 WP-05.9; SPEC-06 WP-06.14 |
| R1B-09 | Áp (X15) | SPEC-10 4.1 |
| R1B-10 | Áp (X16) | SPEC-05 7.1; SPEC-06 8.1 |
| R1B-11 | Áp: `feed-*` luôn prerelease, kiểm `releases/latest` | SPEC-10 5.4; SPEC-05 8.3 |
| R1B-12 | Áp: 2 dmg theo arch; tên Preview không khớp regex 4.x; `release-assets-check.mjs` | SPEC-06 F2, 9.2; SPEC-10 F10, 2.1, WP-10.10 |
| R1B-13 | Áp: cờ `rollback` [chờ chủ nhân], test hạ cấp | SPEC-10 7, WP-10.14, Q10 |
| R1B-15 | Áp: `app crash {where}`, `shell-crash-recover` | SPEC-05 4.7a, 7.3; SPEC-06 3.5, 8.1 |
| R1B-16 | Áp: `ime.replay` Win / mac | SPEC-05 7.3; SPEC-06 8.1 |
| R1B-17 | Áp ở SPEC-05 (`a11y-tab-walk`); SPEC-06 đã có `performAccessibilityAudit` | SPEC-05 6.3 |
| R1B-18 | Áp: test bounds display giả, đọc / ghi chéo `shell-appearance.json`, QA DPI | SPEC-05 WP-05.4 |
| R1B-20 | Áp: VM không WebView2 + offline | SPEC-05 8.1, WP-05.13; SPEC-10 WP-10.5 |
| R1B-21 | Áp: 4 dòng checklist dữ liệu | SPEC-10 4.6; SPEC-05 4.2 |
| R1B-22 | Áp: soak bản release ký, sampler ngoài | SPEC-05 9.5 |
| R1B-24 | Áp | SPEC-10 5.2, 5.7; SPEC-05 8.3 |
| R1B-25 | Áp: VM macOS 15 sạch ghi hộp thoại | SPEC-10 5.6 |
| R1B-26 | Áp: 1 server Rust `e2e-host`, `compile_error!` kênh release | SPEC-05 7.1; SPEC-06 8.1 |
| R1B-29 | Áp: ghi khác bản chất + `vmmap --summary` | SPEC-06 7.5 |
| R1B-30 | Áp: file version bản chính `5.N.0.65535` | SPEC-10 1; SPEC-05 8.1 |
| R1B-08, 14, 19, 23, 27, 28, 31, 32 | Không thuộc 4 file (SPEC-02 / SPEC-09) | |

## 4. R1C

| Id | Áp / không | File + mục |
|---|---|---|
| S1 | Áp (X3, X23) | SPEC-07 4.3 |
| S7 | Áp `ccm:forward-key` (X25); `ccm:fwp-state` thuộc SPEC-08b P9 | SPEC-07 2.9 |
| T3 | Áp qua P4.0 | SPEC-07 4.3, 4.8 |
| T8 | Áp (X26) | SPEC-05, 06, 07 |
| S2, S3, S4, S5, S6, S8, S9, S10, T1, T2, T4 đến T7 | Không thuộc 4 file | |

## 5. Điểm cần agent khác / main khớp

1. SPEC-08a (agent C) còn dùng `embed=pane` nhiều webview (PNK-001, PNK-002, bảng route mục 726 đến 731, 1171 đến 1179): theo X5, SPEC-07 4.1 đổi thành **vùng pane trong route `panes` của instance fallback duy nhất** (cắt vùng `SetWindowRgn` / mask, spike S5.13; lùi về webview theo pane focus + ảnh chụp). Cần sửa câu chữ ở 08a.
2. SPEC-09: đề nghị thêm lệnh chung `vm`, `menu`, `status-item`, `answer`, `notify-log` (trả `unsupported` ở nền tảng không có); SPEC-09 4.1 ghi adapter mac "chỉ có trong cấu hình E2E", SPEC-06 gọi cấu hình là `QA` (+ Debug), cùng nghĩa, nên thống nhất 1 tên.
3. SPEC-03 mục 4.6: hạ RAM pane mac về 20 MiB (X7).
4. SPEC-01: `instance.json` có mục `pty { pid, port, token, graceUntil }` (SPEC-10 3.1) cho gắn lại sau crash; `HostUi::tray_state` (đã có theo R1-applied-A).
5. Cờ tắt dịch vụ: SPEC-07 chốt `__ccmShell.native.<service> = true`, helper `nativeOwns(service)`; khớp SPEC-01 mục 13.
6. Mới so với RESOLUTIONS (main duyệt): lớp tương thích socket plugin trên mac (cùng tinh thần X10); asset 5.x đổi sang mẫu `_` và bắt buộc qua 4.2 cả trên Windows; macOS login item giữ LaunchAgent plist (không `SMAppService`) để 1 mục chung kênh.
