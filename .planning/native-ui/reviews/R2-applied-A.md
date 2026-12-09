# R2 applied A: PLAN, SPEC-00 đến SPEC-04

Agent A vòng sửa 2, 09/12/2026. Phạm vi: `PLAN-native-ui.md`, `SPEC-00-architecture.md`, `SPEC-01-host-core.md`, `SPEC-02-ui-api-core-vm.md`, `SPEC-03-terminal.md`, `SPEC-04-design-system.md`. Chuẩn: `RESOLUTIONS-R2.md` (Y1 đến Y18), `RESOLUTIONS-R1.md`. Không sửa code, không commit.

## 1. Dòng Y

| Y | Áp / không | File + mục |
|---|---|---|
| Y1 | Áp | SPEC-01 mục 13: ghi rõ là nguồn duy nhất P4.0; thêm cột `id` (khoá cờ), "Nhóm (mức 08a)", "SVC 08a", "WP"; giữ D7, D22; thêm D23 `remotePush` (SVC-004), D24 `orreryActions` (SVC-007), D25 `deepLinks` (SVC-020); handler crash gộp vào D11 (SVC-013); 25 dòng D ứng 1-1 SVC-001 đến SVC-025 theo bảng 08a của agent C; một tên cờ `__ccmShell.native.<id>`, bỏ `hostGlobals`; toast CI D8 ở P4.0; khối "Điều kiện xong P4.0" (dời từ 08a). WP-08.P4.0a đến e gộp vào WP-01.14, 01.15a, 01.15b, 01.16 (mục 8). PLAN mục 2, 4 (P4.0), 6 (G4) trỏ về đây |
| Y2 | Áp | SPEC-00 A15, mục 2.4 bước 2 đến 7, 3.1 ràng buộc thêm, 5.2 bảng bước, 9, 12; SPEC-01 WP-01.17 (`pty-session.json`, thứ tự khởi động, kiểm `proto` / `channel`, `crossAttach`, `forceQuit`, test `adopt_rejects_other_proto`, `expiry_does_not_touch_instance_json`); SPEC-03 mục 2.2; PLAN mục 2, 8. Phần SPEC-10 thuộc agent khác |
| Y3 | Áp | PLAN mục 2 (nguyên tắc dịch vụ nền), 3 điểm 3, 4 (P4, P5), 6 (G4, G5); SPEC-01 mục 13 quy tắc chung; SPEC-00 F8 |
| Y4 | Áp phần PLAN | PLAN mục 3 điểm 3 (workspace luôn mount, nhiều vùng pane từ 1 instance). Thiết kế chi tiết thuộc SPEC-07 / 08a |
| Y5 | Không thuộc file A | 08a, 08b |
| Y6 | Áp | SPEC-02 mục E: WP-02.0f (khung `ffi-swift` + façade tối thiểu: `prepare`, `attach`, `shutdown`, `log_line`, `web_boot`, frame stream rỗng), WP-02.16 chỉ mở rộng, dòng thứ tự; PLAN P2, P3 (mac thêm WP-02.0f, WP-06.0 / 06.3 không chờ trọn G2). Sửa phụ thuộc WP-06.x thuộc agent SPEC-06 |
| Y7 | Áp | SPEC-00 A1, A13, A14 (mới), 1.1, 1.2 (`core-instance`, `URGENT_EVENTS` ở `ui-base`, `core-vm` gọi `core-syntax`), 3.1 (hàng `core-instance`, cạnh `core-vm -> core-syntax`, `host-core` / `apps/win` / `apps/shell` dùng `core-instance`), T7, 5.2 (`ShellKind`, 1 chữ ký `attach`), 5.3 mới (façade đủ hàm); SPEC-01 mục 5.3, 6, WP-01.2, 01.13, 01.14a; SPEC-02 D8, WP-02.21. SPEC-05 / 06 đổi theo chữ ký `attach(ui, ShellKind::Native(fx))` là việc của agent khác |
| Y8 | Áp phần SPEC-01 | SPEC-01 WP-01.7 bước 5 (`cargo test -p host-core remote::` trong `apps/core`, 0 test pass = FAIL, test bộ lọc sai phải FAIL), mục 9, mục 13; PLAN G3 đến G12 |
| Y9 | Áp phần PLAN | PLAN G5, G12 (soak 2 lượt QA / release). Chi tiết thuộc SPEC-09 |
| Y10 | Áp | SPEC-01 mục 5.1 (25 = 12 + 13, từ G3), 9, 13; PLAN P4.0, G3, G4 đến G11 |
| Y11 | Áp phần file A | SPEC-00 1.1 cây `apps/win` theo SPEC-05 1.2; SPEC-01 mục 8 (mỗi việc 1 WP: WP-01.V chủ vault, WP-01.14 đến 01.16 chủ dịch vụ nền); SPEC-02 mục E (chủ WP model `core-vm`). Phần 05, 06, 08a, 08b, 09, 10 thuộc agent khác |
| Y12 | Áp | SPEC-02 C3 (`revs` theo key, dòng "Flush khi panic" `try_lock` 200 ms + `ArcSwap`), C4 (`flush_on_panic`, `key_rev`, `ccm:prefs-changed` mang `revs`), C5 bước 2, C6 dòng Kiểm; SPEC-00 mục 5.2. Phần SPEC-10 thuộc agent khác |
| Y13 | Áp phần SPEC-02 | SPEC-02 D7, mục D2 (case `"source": "handwritten"` + `sourceRef`, review như code, `env` cố định, so theo `env.tz`, cờ `tz_free`, spike proxy `asserted`), WP-02.6 |
| Y14 | Áp phần PLAN | PLAN G4 đến G11 (cột "kiểm bằng" ghi `e2e/<nhóm>/<tên>`) |
| Y15 | Áp phần PLAN | PLAN mục 7 (bộ nhanh ≤ 10 phút, bộ đầy đủ 2 đến 3,5 giờ) |
| Y16 | Không thuộc file A | SPEC-10, 09 |
| Y17 | Áp phần PLAN | PLAN G4 đến G11 (mỗi dòng parity có cách kiểm máy chấm, dòng chỉ QA tay ghi lý do) |
| Y18 | Áp | Xem mục 2, 3 |

## 2. Finding R2A

| Id | Áp / không | File + mục | Ghi chú |
|---|---|---|---|
| R2A-01 | Áp | SPEC-01 mục 13, mục 8; PLAN P4.0 | Theo Y1; phần 08a, SPEC-07 thuộc agent khác |
| R2A-02 | Áp | SPEC-01 mục 13 (quy tắc + D8) | SVC-019 sửa ở 08a |
| R2A-03 | Áp | SPEC-00, 01, 03, PLAN | Tên file theo Y2 là `pty-session.json` (không dùng `pty.json` reviewer đề xuất) |
| R2A-04 | Áp theo Y3 | PLAN mục 2, 3, 4, 6; SPEC-01 mục 13 | Không dùng đề xuất tách `installHostGlobals()` cho `EmbedRoot`: Y3 chốt giữ `embed=app` suốt P4 nên dịch vụ vẫn chạy trong `App.vue` |
| R2A-05 | Áp phần PLAN | PLAN mục 3 | Thiết kế SPEC-07 thuộc agent khác |
| R2A-06 | Không thuộc file A | 08a, 08b | |
| R2A-07 | Áp | SPEC-00 A1, 1.1, 1.2, 3.1 | `autostart` đặt ở `host-core::autostart` (SPEC-00 1.2); agent SPEC-10 cần đổi chữ `core-instance::autostart` ở SPEC-10 mục 3.5 |
| R2A-08 | Áp | SPEC-02 WP-02.0f, thứ tự; PLAN P2, P3 | Đặt tên WP-02.0f theo Y6 (không dùng 02.7b); WP-02.0f không phụ thuộc 02.7 |
| R2A-09 | Áp | SPEC-00 A14, 5.2; SPEC-01 5.3, 6, WP-01.14a mới (P3) | `enum ShellKind { Page(Arc<dyn WorkspaceHost>), Native(Arc<dyn UiEffects>) }` |
| R2A-10 | Áp phần file A | SPEC-00 1.2, 3.1, T7, 5.3; SPEC-01 D14; SPEC-02 D8, WP-02.21 | `URGENT_EVENTS` sang `ui-base` theo Y7 (không sang `host-core` như reviewer đề xuất). SPEC-06 5.2, SPEC-09 4.5 / 9.1, 08a EDT-007 thuộc agent khác; `tray_state` giữ là hàm `HostCore` (SPEC-01 4.1), có trong façade |
| R2A-11 | Áp phần file A | SPEC-01 mục 8, SPEC-02 mục E | Cặp SPEC-05 / 06 với 09 / 10 thuộc agent khác |
| R2A-12 | Áp phần SPEC-01 | SPEC-01 mục 13, rủi ro | 08a thuộc agent khác |
| R2A-13 | Không thuộc file A | 08a, 08b, 09 | |
| R2A-14, R2A-15 | Không thuộc file A | 08b, 08a | SPEC-01 D7 ghi rõ giữ 4.1.x theo câu `shareMode` |
| R2A-16 | Áp phần SPEC-00 | SPEC-00 1.1 | |
| R2A-17 | Áp phần PLAN | PLAN mục 1 điểm 3, rủi ro | Bỏ "cộng mọi webview", host nhàn P0 trên 4.1.x / G1 trên 4.2, chỉ 1 bảng ngân sách (SPEC-09 6.6) |
| R2A-18 | Áp | SPEC-01 mục 5.1 | |
| R2A-19 | Áp phần SPEC-01 | SPEC-01 WP-01.15a, 01.15b, 01.16 phụ thuộc WP-02.18 | Phần 08a thuộc agent khác |
| R2A-20 | Không thuộc file A | 08b | |
| R2A-21 | Áp | SPEC-00 F8, SPEC-01 D17 | Chọn: suốt P4 nguồn summary là page qua `Route::Page`, P5 đổi `core-vm::workspace`; D17 vẫn nhóm B |
| R2A-22, R2A-23 | Không thuộc file A | 06, 10 | |
| R2A-24 | Áp phần file A | PLAN mục 1 (190 key), mục 9 (22 + 4 alias); SPEC-04 mục 1.7 | `DECISIONS.md` ngoài phạm vi được giao, không sửa |
| R2A-25 | Áp phần file A | SPEC-00 1.1, 2.1; PLAN mục 2 | `Orrery.exe` / `Orrery Preview.exe` |
| R2A-26 đến R2A-29 | Không thuộc file A | 05, 06, 07, 09 | |

## 3. Finding R2B

| Id | Áp / không | File + mục | Ghi chú |
|---|---|---|---|
| R2B-01 | Áp phần SPEC-01 | SPEC-01 WP-01.7, mục 13 (D15, D17, D18, D23 dùng `remote-host-real`) | Kịch bản `remote-host-real` thuộc SPEC-09 WP-09.11 |
| R2B-02 | Áp phần PLAN | PLAN G5, G12 | |
| R2B-03 | Áp | SPEC-01 mục 13 | `parity-ids-check.mjs` kiểm D / SVC ghi ở điều kiện xong P4.0 |
| R2B-04 | Áp phần file A | SPEC-01 5.1, 9, 13; PLAN | |
| R2B-05 | Áp | SPEC-00 2.4, 5.2; SPEC-01 WP-01.17; SPEC-03 | Gắn chéo kênh theo câu `crossAttach` (mặc định cho gắn khi `proto` khớp) |
| R2B-06, R2B-07 | Áp phần PLAN | PLAN mục 7 (theo Y15) | Bảng chi tiết thuộc SPEC-09 |
| R2B-08 | Áp phần PLAN | PLAN G3 | |
| R2B-09, R2B-10 | Áp phần PLAN | PLAN G4 đến G11 | Sửa cột parity thuộc 08a / 08b / 09 |
| R2B-11 | Áp | SPEC-02 mục D2, WP-02.6 | Golden viết tay theo Y13 (không đi đường "viết vitest trước" reviewer đề xuất) |
| R2B-12 | Áp | SPEC-02 C3 đến C6 | |
| R2B-13 | Áp phần PLAN | PLAN G3 (ma trận không có 5.0) | Bảng thời gian thuộc SPEC-09 |
| R2B-14 | Không thuộc file A | 08a, 09 | |
| R2B-15 | Áp phần SPEC-01 | SPEC-01 D19 | Fixture `telegram` thuộc SPEC-09 |
| R2B-16 | Không thuộc file A | SPEC-10, 09 | |
| R2B-17 | Áp phần file A | PLAN mục 1, 9; SPEC-04 mục 1.7 | |
| R2B-18, R2B-19, R2B-21 | Không thuộc file A | SPEC-09 | |
| R2B-20 | Áp phần SPEC-01 | SPEC-01 mục 8 | |
| R2B-22 | Áp | SPEC-01 D2 | |

## 4. Mục khác

- PLAN mục 11 thay bằng bảng 30 câu chép từ mảng `const Q` của trang r3 (đúng thứ tự, `id`, đề xuất mặc định). Câu 21 `vault`: trang đề xuất 4.1.x kế tiếp, spec hiện ghi 4.2.0 theo X12; ghi rõ trong bảng.
- SPEC-00 câu hỏi mở thêm 8 (`crossAttach`), 9 (`forceQuit`).
- SPEC-01 tách WP-01.15 thành 01.15a / 01.15b, thêm WP-01.14a; tổng 21 WP (S 5, M 11, L 5).

- Theo tin nhắn điều phối giữa vòng: SPEC-00 mục 5.3 thêm `flush_prefs`, `handle_link`, `login_item_get` / `login_item_set`; SPEC-01 cột `id` cũng là khoá `native-services.json` (SPEC-07); WP-01.V ghi xong phần code (commit `41545980`), còn test máy thật; SPEC-02 WP-02.19 nhận `sys_sample`, `cli_version`, `agent_touches`, `derive::header` / `attention` ở WP-02.8 (thêm dòng B1b).

## 5. Việc agent khác cần khớp

| Spec | Việc |
|---|---|
| SPEC-05, SPEC-06 | Gọi `attach(ui, ShellKind::Native(fx))` (SPEC-00 mục 5.2); SPEC-06 2.1 khớp bảng façade SPEC-00 mục 5.3; WP-06.0 / 06.3 phụ thuộc WP-02.0f; ghi `pty-session.json` thay mục `pty` trong `instance.json` (SPEC-05 mục 5 crash, SPEC-06 3.5) |
| SPEC-07 | Khoá cờ lấy từ cột `id` SPEC-01 mục 13 (vd `__ccmShell.native.notify`) |
| SPEC-08a | Đổi cột D: SVC-004 -> D23, SVC-007 -> D24, SVC-020 -> D25 (các SVC khác đã khớp cột "SVC 08a" của SPEC-01 mục 13); tên module theo cột "Chủ module đích"; WP-08.P4.0a đến e gộp hoặc chỉ còn phần UI |
| SPEC-09 | Case golden viết tay dùng `"source": "handwritten"` + `sourceRef` (SPEC-02 mục D2); `qa-remote` + `remote-host-real` + `mcp-tools-matrix` từ G3 |
| SPEC-10 | `instance.json` không có mục `pty`; `autostart` ở `host-core::autostart`; E2E không khoá vẫn ghi `pty-session.json` |
