# R1 áp dụng, agent C: SPEC-08a, SPEC-08b, SPEC-09

09/12/2026. Nguồn: `RESOLUTIONS-R1.md` (X1 đến X26), `R1-architecture.md` (R1A), `R1-testing-data.md` (R1B), `R1-coverage.md` (R1C). File sửa: `SPEC-08a-feature-port-p4-p7.md` (08a), `SPEC-08b-feature-port-p8-p11.md` (08b), `SPEC-09-testing-qa.md` (09). Mỗi file có mục cuối `## Lịch sử sửa`.

## 1. RESOLUTIONS

| Id | Áp / không áp | File + mục |
|---|---|---|
| X1 | Áp | 09: mục 4.2 (lệnh `app crash {where}`, `CCM_PTY_GRACE`), mục 4.9 (`shell-crash-recover`), mục 7 G0 (spike S8), G1 (`stdin_eof_keeps_session`), Q11 |
| X3 | Áp | 08a: mục P4.0 mới (20 dòng SVC-001 đến SVC-020, WP-08.P4.0a đến P4.0e), 0.1 số 1, 10, 12, MCP-008, R13, điều kiện G4. 09: T14, mục 4.9, G4 đến G12 `qa-remote` + `mcp-tools-matrix`. 08b: RUN-021 |
| X4 | Áp (phần 08a) | 08a: WP-08.P5.5 (`WorkspaceService` + `UiEffects`), P4.0 mức R / Rd |
| X5 | Áp (phần 08a) | 08a: P4.0 (page fallback ghim sống khi còn dịch vụ Rd) |
| X6 | Áp | 08a: 0.1 số 1, P4.3 (`embed=view&view=workspace&chrome=none`, bridge `workspace.snapshot`, `menu.queue`) |
| X7 | Áp | 09: mục 6.1 (một định nghĩa, 3 số A / B / C, A <= 350, A1 <= 250 **[chờ chủ nhân]**), 6.6 (có dòng host, cộng đúng, cột Win / mac), soak điều kiện 1, Q1, Q5, T11 |
| X8 | Áp | 09: WP-09.0, WP-09.8 / 09.9 dời P0, thứ tự mục 10, G0, mục 6.5 |
| X10 | Áp | 09: mục 4.4 (`core-instance`, mutex plugin), mục 7.1 (`instance-matrix.mjs`), WP-09.16 |
| X12 | Áp | 09: mục 7.3 (test vault với `Secrets` giả lỗi), G1. Dẫn chứng `apps/shell/src/vault.rs:28,168-187` |
| X13 | Áp | 09: T12, G1 (mốc E2E 4.1), G3 (chạy lại CDP trên embed), mục 5.3 (bỏ so pixel và bounds với web), WP-09.0 |
| X14 | Áp | 09: mục 3.1 mục 6 đến 9 (golden bằng spy, `env`, 2 tầng `asserted` / `observed`, collation vi) |
| X15 | Áp | 09: mục 4.6 (`prefs` 190 key), mục 7.2, G1 |
| X16 | Áp | 09: T13, mục 4.2 (`key`), 4.4 (`--os-input`, `--exclusive`), 4.4a, Q10 **[chờ chủ nhân: lúc nào được chạy]** |
| X18 | Áp | 08a: bảng P5.3 (`AgentChoice` P5, `ProjectSwitcher`, `TextCompare` P7, `WorktreeCleanup` / `WorktreeCompare` / `DiscardConfirm` P7, `Pane(log)` P7, `RunClose` P9), Q5-1, Q5-2, Q7-1 |
| X19 | Không áp | thuộc SPEC-02, 04, 00 (agent khác) |
| X20 | Áp | 08a: 0.1 số 7, 9, Q5-3 (`PaneOverview` thay Mission Control). 09: QA-MON-10 sửa, `share-mode` E2E chuyển G4 |
| X23 | Áp | 08a: P4.0 (SVC-002, SVC-003 `derive::remote_summary`, SVC-005 Telegram inbound, SVC-014, SVC-013, SVC-015 đến SVC-018). 08b: bỏ `remoteSummary` khỏi P10 (mục Rust chung, thứ tự P10.2, REM-001, REM-023), TEL-005, TEL-006, TEL-011 trỏ về P4.0 |
| X24 | Áp | 08b: `ACC`→`ACCT`, `ATT`→`ATCH`, `CLS`→`CLSH`, `EXT`→`XTN`, `KEY`→`SKEY`, `LAY`→`LPRV`, `STS`→`STAT` (hàng parity, WP-08.P8.7, P8.9, P9.7a / b, P10.11 đến P10.13, QA-ACCT-01, QA-XTN-01); đã kiểm không còn prefix trùng giữa 08a và 08b. 09: mục 7.4 `scripts/parity-ids-check.mjs`, WP-09.11 |
| X25 | Áp | 08a: MON-037, MON-038, PHD-013 (`AgentStatusChip`), BRW-015 (`ccm:forward-key`), LAY-011 (`PaneLayoutMore`), ZMH-001 (`ZoomHud`), NTF-010. 08b: SET-054a (rule editor Sensitive), LPRV-014 (`ccm:fwp-state`) |
| X26 | Áp | 09: mục 1.1 "Số liệu chuẩn"; 08b + 09: 22 theme (thay 23 / 24), 190 key (thay 191) |
| Q8.2 (08b) | Áp, đóng | 08b: QUE-008, Q8.2, mục E2E `agent.queue`, QA-AGT-05, bảng rủi ro. Dẫn chứng `apps/web/src/features/workspace/composables/term/useTermQueue.ts:22,29` (chỉ `paste`, không Enter) |

## 2. R1A

| Id | Áp / không áp | Ghi chú |
|---|---|---|
| R1A-01 | Áp (09) | như X1 |
| R1A-03 | Áp (08a) | như X3 |
| R1A-06 | Áp (08a) | như X6 |
| R1A-07 | Áp (09) | như X7; thêm kịch bản "dùng thật" ở G5 (6 terminal + 2 pane web + Browser pane, so baseline Tauri) |
| R1A-08 | Áp (09) | như X8 (WP-09.8 / 09.9 dời P0). Phần PLAN (đường găng P3) thuộc agent A |
| R1A-10 | Áp một phần (09) | 09 chọn nguồn chuẩn: giao thức WS, server Rust dùng chung crate `e2e-host` (không trong `host-core`), adapter Swift `apps/mac/Sources/E2EBridge/`. **SPEC-05 mục 7 và SPEC-06 8.1 / 06.16 phải khớp** (agent B), bảng lệnh đã thêm `ime.replay`, `app lag`. Test id giữ `<feature>.<phần>.<khoá>` |
| R1A-11 | Áp (09) | như X10 (mục 4.4, 7.1). Thống nhất id debug và tên cờ E2E thuộc SPEC-05, 06, 10 |
| R1A-13 | Không áp | SPEC-00, 02 |
| R1A-29 | Áp (09) | quy tắc chung + kịch bản `no-hscroll` (mục 4.9) |
| R1A-36 | Áp một phần (09) | đường dẫn Swift trong SPEC-09 đổi theo SPEC-06 mục 1.2 (`Tests/Feature<X>Tests`, `OrreryUITests`, `Sources/FeatureMonitor`, `Sources/E2EBridge`). SPEC-03, 04, 07 thuộc agent khác. 08a / 08b dùng `apps/mac/Orrery/...` cũ trong cột đích WP: **chưa sửa** (thay hàng loạt rủi ro làm hỏng bảng; đề xuất agent sửa tiếp bằng script theo SPEC-06 1.2) |

## 3. R1B

| Id | Áp / không áp | Ghi chú |
|---|---|---|
| R1B-01 | Áp (09) | mục 7.3, G1 |
| R1B-02 | Áp (09) | như X1 |
| R1B-03 | Áp (09) | mục 7.1, WP-09.16 |
| R1B-04 | Áp (08a, 09) | P4.0 (định tuyến theo action, page ghim sống, mức R / Rd), E2E `mcp-tools-matrix` (mục 4.9, từ G4 thay vì G3 vì P4.0 là phase đầu có dịch vụ; `qa-remote` cũng từ G4 theo X3) |
| R1B-05 | Không áp | SPEC-10 (X11). SPEC-09 G12 "migrate sạch từ 4.1.x" giữ nguyên, chờ SPEC-10 |
| R1B-06 | Áp (09) | như X7 |
| R1B-07 | Áp (09) | như X13 |
| R1B-08 | Áp (09) | như X14 |
| R1B-09 | Áp (09) | như X15 (mục 7.2) |
| R1B-10 | Áp (09) | như X16 |
| R1B-11, 12, 13, 20, 21, 24, 25, 28, 30 | Không áp | SPEC-10 / SPEC-02 (agent khác) |
| R1B-14 | Áp (09) | QA-MON-11 tách 11 / 11b, `app op:"lag"`, kịch bản `monitor-stale-resync`. L0 `core-vm` `Lagged` ghi ở mục 4.9 (WP-02.7 thuộc SPEC-02) |
| R1B-15 | Áp (09) | `app crash {where}`, `shell-crash-recover` |
| R1B-16 | Áp (09) | lệnh `ime.replay`, `term-ime` |
| R1B-17 | Áp (09) | `a11y-tab-walk` |
| R1B-18 | Áp (09) | `display-dpi`, hàng 5.3 |
| R1B-19 | Áp (09) | `i18n-no-raw-keys`, 22 theme, `theme-switch-all` đọc màu qua bridge |
| R1B-22 | Áp (09) | mục 6.3 (số ngoài app làm cổng, "process mới" thay "lạnh"), 6.4 (G5 / G12 bản release đã ký) |
| R1B-23 | Áp (09) | rủi ro flaky (`flaky.lock`, cách ly 14 ngày, 2%) |
| R1B-26 | Áp (09) | mục 4.5 hàng "Chặn release" (`compile_error!`, job CI) |
| R1B-27 | Áp (09) | quy tắc chung (HOME / USERPROFILE tạm), `sandbox-no-write-home` |
| R1B-29 | Áp (09) | mục 6.1 (ghi rõ, `vmmap --summary` ở G5) |
| R1B-31 | Áp (09) | mục 6.4 (pane phát lại fixture Claude Code TUI) |
| R1B-32 | Áp (09) | mục 6.4 điều kiện 5 (định nghĩa crash), 8.2 |

## 4. R1C

| Id | Áp / không áp | Ghi chú |
|---|---|---|
| S1, T3 | Áp (08a) | P4.0 SVC-001 đến SVC-020 |
| S2, T2 | Áp (08a, 08b) | SVC-002, SVC-003; bỏ khỏi P10 (đổi từ P5 ở R1C sang P4.0 theo X23) |
| S3 | Áp (08a) | MON-037 + PHD-013 |
| S4 | Áp (08b) | SET-054a |
| S5 | Áp (08a) | NTF-010 + SVC-014 |
| S6 | Không áp | SPEC-01 5.1 (agent A). SVC-007 nêu 27 chuỗi action làm nguồn |
| S7 | Áp (08a, 08b) | BRW-015, LPRV-014 |
| S8 | Áp (08a) | ZMH-001 (phần SPEC-04 3.4 thuộc agent A) |
| S9 | Áp (08a) | MON-038 `TokenCount`; `ProviderBadge`, `SessionTabs`, `OpenPaneButton` gộp vào MON-025 / MON-026 (chỉ nằm trong stage đã bỏ); LAY-011 `PaneLayoutMore` |
| S10 | Không áp | SPEC-04 (bảng 198 namespace i18n) |
| T1 | Áp (08b, 09) | X24 |
| T4 | Áp (08a, 08b) | SVC-013 + ghi chú SET-056 |
| T5 | Áp (08a) | SVC-019 (toast CI giữ ở webview tới P7) |
| T6 | Áp (08b) | F5 sửa thành 4 chỗ + test migration 4 key |
| T7 | Áp (09) | `v103-polish` sang Monitor, liệt kê đủ 13 script `v101-*` ở dòng Disk |
| T8 | Áp (09, 08b) | số liệu chuẩn (mục 1.1) |

## 5. Cần agent / chủ nhân xử lý tiếp

- **[chờ chủ nhân]** (đã đánh dấu trong spec): ngưỡng A <= 350 MB và cột mac của ngân sách (09 mục 6.1, 6.6, Q1); `CCM_PTY_GRACE` 10 phút (09 Q11); lúc nào chạy `--os-input` (09 Q10); C3 23 hay 22 theme.
- SPEC-05 mục 7, SPEC-06 8.1 / 06.16: khớp quyết định `e2e-host` + `E2EBridge` (R1A-10); SPEC-01: WP vault, dòng `workspace_routing_matrix`; SPEC-07: bảng dialog / pane theo X18 và `embed=view&view=workspace&chrome=none`.
- Cột đích Swift trong WP của 08a, 08b (`apps/mac/Orrery/...`) vẫn là đường dẫn cũ (R1A-36).
- Đã kiểm file:line mới ghi: `App.vue:70-82,93-99,110-115,132`; `useWorkspaceView.ts:48-49`; `useMcpCalls.ts:100-114`; `useTermQueue.ts:22,29`; `remote/phone_ws.rs:160-164`; `remote/workspace.rs:14-16,50,56`; `agent_status/watch.rs:9`; `flutter_preview/ipc.rs:14`; `preload.ts:554,565`; `guest_ipc.rs:85`; `vault.rs:28,176`. Các dòng `:100-123`, `:192-227`, `:16-25` (workspace.rs, push_extra.rs, pane_link.rs) lấy từ R1A-03, chỉ kiểm file tồn tại.
