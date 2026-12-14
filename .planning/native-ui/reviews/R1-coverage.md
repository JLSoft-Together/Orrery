# R1 Review độ phủ: bộ plan native UI so với code web hiện tại

Bản 1, 09/12/2026. Người review độc lập, góc "không sót tính năng / màn / hành vi / dịch vụ nền". Không sửa spec, không sửa code. Office 3D, Agent Map / Quỹ đạo, classic đã chốt bỏ nên không tính.

Phương pháp: script liệt kê nguồn thật (`.vue`, composable, store, `preload.ts`, `run.cjs`, `defaults.ts`, `tools.json`, `links.rs`, `tray.rs`, keys i18n) rồi dò tên trong `SPEC-00` đến `SPEC-10`. Dò theo tên nên có dương tính giả (tên không xuất hiện nhưng hành vi đã phủ qua component cha) và âm tính giả (tên xuất hiện trong text nhưng không có dòng parity). Mục "SÓT" bên dưới đã đọc tay để xác nhận.

## 1. Số liệu tóm tắt

| Loại | Tổng X | Có tên trong spec | Phủ thật Y | Sót Z |
|---|---|---|---|---|
| Component `.vue` (trừ test, office, map, habblaud) | 395 | 361 (336 có dòng parity) | 392 | 3 (`AgentStatusChip`, `SensitiveSettings`, `ZoomHud`), 5 phủ không tường minh |
| Composable / store có tác dụng nền | 177 | 122 | 175 | 2 nhóm (dịch vụ nền trong page; `useBreakReminder` chỉ có phần settings) |
| Kênh `ccm:*` invoke | 404 (+2 sendSync) | phủ theo domain 404 / 404 (SPEC-02 A2, tổng 404 khớp) | 404 | 0 theo domain; 0 kênh orphan |
| Push event (`subscribe` trong shim) | 35 (giao việc ghi 39, không tìm thấy 4 cái còn lại trong `preload.ts`) | 35 theo domain (`<Domain>Event`); tên literal chỉ 6 | 33 | 2 chưa có chủ rõ: `ccm:forward-key`, `ccm:fwp-state` |
| Namespace i18n gốc | 198 (8 452 key) | 114 | 196 | 2 (`sensitive` phần rule editor; `zoom` HUD) |
| E2E CDP (`apps/shell/e2e/*.cjs`) | 131 file (`run.cjs` liệt kê 58 tên) | 131 trong SPEC-09 mục 4.8 | 131 | 0 (11 file `v101-*` và `v103-polish` chỉ nằm ở dòng gộp, xem mục 4) |
| Phím tắt (`defaults.ts`) | 40 id workspace + 3 global | 37 | 40 | 0 sót, 6 id không nêu tên (`wsSplit`, `wsFind`, `wsGroupFocus`, `wsGroupMove`, `wsShowDiff`, `wsDiffFile`) chỉ phủ qua KEY-004 chung; `paletteTerm` chỉ 1 chỗ nhắc |
| Action `handleOrrery` | 38 | 38 (SPEC-01 5.1) | 38 | 0 |
| MCP tool `orrery` (`tools.json`) | 25 (giao việc ghi 38 = số action `handleOrrery`, không phải tool) | 25 | 25 | 0 |
| Chuỗi action phone / telegram / viewer trong Rust | 56 | 29 | 29 liệt kê + 27 đi thẳng kênh desk | 27 chuỗi chưa nêu trong SPEC-01 5.1 (xem S6) |
| Deep link `agent-monitor://` | 4 path (`open`, `focus`, `snooze`, `menu`) | 4 | 4 | 0 |
| Tray menu | Open, Compact, Login, Logs, Quit + dòng chờ | đủ (SPEC-06 mục tray; SPEC-05 37 chỗ nhắc) | đủ | 0 |
| Notification kind | 9 (`waiting done reminder context stuck job limit loop clash`) | NTF-001 đến NTF-009 | 9 | 0 |

Kết luận chung: độ phủ rất cao. Sót chủ yếu nằm ở 3 chỗ: dịch vụ nền hiện sống trong page (nghiêm trọng nhất), 2 trang con settings / chip nhỏ, và id parity trùng giữa 08a và 08b.

## 2. Mục SÓT

| # | Mục sót | Bằng chứng | Mức | Phase đề xuất | Spec thêm vào |
|---|---|---|---|---|---|
| S1 | **Dịch vụ nền hiện sống trong `App.vue` không có chủ giữa G3 và phase port**: `installTelegramInbound` (ngoại lệ #3, #4), `useRemoteStore` + `useRemoteSummary` + `useRemotePush` + `useRemoteRelay` + `useRemoteGuard` (phone, push), `useBreakReminder`, `useBugReportPrompts`, `useAwayStore`, `useUpdateStore` (check update), `useResourcesStore`, `useMcpCalls` (toast MCP), `useDiskCleanStore.openFor`, `useTurnReviewHostStore` | `App.vue:9-82`; SPEC-07 dòng 287 viết composable toàn cục "chỉ chạy ở `embed=app`... native đã làm hoặc chưa cần". SPEC-08a mục 0.1 #1 chỉ nêu 6 composable (notification, badge, tray waiting, toasts, inbox, share mode). Telegram nhận lệnh, phone summary / push, nhắc nghỉ, nhắc báo lỗi, check update là dịch vụ always-on, không phải "chưa cần" | **Cao** (chủ nhân dùng Telegram + phone hằng ngày; nếu `embed=app` ngừng mount ở phase nào đó thì mất im lặng) | P3 (quyết định), P4 đến P10 (port từng cái) | SPEC-07 thêm mục "Dịch vụ nền theo phase": bảng composable, owner phase, cờ tắt trong webview khi bản native đã chạy; SPEC-01 thêm hạng mục chuyển các dịch vụ không cần DOM sang `host-core` sớm (Telegram inbound, remote summary builder); hoặc quyết định giữ 1 webview ẩn `embed=services` tới P10 |
| S2 | **Nguồn dữ liệu `ws.snapshot` / `ws.patch` / `ws.get` cho phone**: Board phone (`remote/workspace.rs`) nhận bảng tóm tắt do page dựng (`buildSummary`, `summaryHash`, `handleOrrery('remote.summary.get')`). Khi workspace native (G5), core-vm phải dựng thay page. SPEC-01 5.1 có `remote.summary.get` nhưng không nêu `ws.get`, `ws.snapshot`, `ws.patch`, `rev` / `base` | `remote/workspace.rs:44-56`, `phone_ws.rs:160-164`; `useRemoteSummary.ts:54-90`; SPEC-08b chỉ có `remote::summary` ở P10 (REM-023 chip) | **Cao** (phone xem workspace hỏng từ G5 đến G10) | P5 (không phải P10) | SPEC-02 B1 thêm `derive::remote_summary` (hash, rev, ops) kèm golden từ `remoteSummary.test.ts`; SPEC-08a P5 thêm dòng `PHN-*`; SPEC-01 mục 5.1 thêm 3 chuỗi action |
| S3 | **Pane header: chip workflow status** (`AgentStatusChip`, `.orrery/status.json`, store `agentStatus`, event `ccm:agent-status`, kênh `agent-status-watch`, docs §11ap). `derive::status` ở SPEC-02 chỉ nêu file `agentStatus.ts` ở mục B1, không có dòng parity | `workspace/components/AgentStatusChip.vue`; `monitor/stores/agentStatus.ts:51`; keys `agentStatus.*` (4) | TB (người dùng agent có ghi status.json mới thấy) | P5 (pane header), logic P4 | SPEC-08a P5 thêm 1 đến 2 dòng (`HDR-*` hoặc `PNK-*`): chip phase + progress %, trạng thái stale (ink ladder, không dùng opacity) |
| S4 | **Settings > Access: Sensitive watch rule editor** (nhóm rule `SENSITIVE_GROUPS`, glob riêng tối đa `MAX_SENSITIVE_GLOBS`, danh sách ignore theo project). SET-054 chỉ ghi "sensitive, fullAccess, forgetGrants" | `monitor/components/SensitiveSettings.vue`, `SettingsAccess.vue:47`; namespace `sensitive.*` 55 key | TB (bảo mật, chỉnh ít khi) | P10 | SPEC-08b mục Settings thêm `SET-054a`: group toggle, thêm / xoá glob, ignore list, giới hạn glob |
| S5 | **Nhắc nghỉ 45 phút (`useBreakReminder`)**: chỉ có SET-046 (cấu hình) và TST-003 (toast), không có dòng nói service tính "mỗi 45 phút từ lần collector start đầu trong ngày" | `core/composables/useBreakReminder.ts:1`; `App.vue` | Thấp | P4 (toast) + P10 (cấu hình) | SPEC-08a P4.3 thêm 1 dòng `NTF-010`, `core-vm::notify::break_reminder` có golden đồng hồ |
| S6 | **27 chuỗi action Rust chưa liệt kê trong SPEC-01 5.1**: `checklist.get`, `checklist.toggle`, `remote.off`, `device.revoked`, `run.configs / devices / event / reinstall / reload / sessions / start / stop / unwatch / watch`, `telegram.ask / bigUpload / confirmCommand / focus / locale / runConfigs / runLog / runStart / screenshot / user`, `ws.get / patch / snapshot` | `apps/shell/src/remote/viewer_map.rs`, `dashboard.rs:171`, `host_telegram.rs` | TB (phần lớn đi thẳng kênh desk, nhưng bảng "action thật" đang tuyên bố đủ) | P1 (SPEC-01) | SPEC-01 mục 5.1 bổ sung bảng "Viewer map" + "Telegram run / screenshot"; test inventory đối chiếu `viewer_map.rs` |
| S7 | **`ccm:forward-key`** (phím chuyển từ guest browser về app) khai báo ở `desktop.ts:217` và `guest_ipc.rs`, không dòng parity nào nêu; **`ccm:fwp-state`** (Flutter preview) chỉ nhắc ở domain | `preload.ts` subscribe; `rg ForwardedKey` chỉ ra `guest_ipc.rs`, `shim.js`, `desktop.ts` | TB (phím tắt khi focus trong Browser pane: Ctrl+K, Ctrl+Tab...) | P5 (BRW) và P9 (FPN) | SPEC-08a P5 thêm `BRW-015` (guest chuyển phím lên chrome native); SPEC-07 mục guest ghi cơ chế thay `onForwardKey` |
| S8 | **ZoomHud** (chip "Zoom N%" hiện 1,2 s khi Ctrl+wheel / Ctrl+Plus) | `app/components/ZoomHud.vue`; SPEC-04 3.4 chỉ có hệ số zoom, không có HUD | Thấp | P3 | SPEC-04 mục 3.4 thêm 1 dòng HUD (hoặc ghi rõ "bỏ") |
| S9 | **Chi tiết nhỏ chưa có dòng**: `TokenCount` (badge cộng dồn trong cửa sổ 1,5 s, ngưỡng 50 000), `ProviderBadge`, `SessionTabs`, `OpenPaneButton`, `PaneLayoutMore` (mục layout trong menu "..." của pane viewer) | `monitor/components/TokenCount.vue:5-9`; `next/components/ui/PaneLayoutMore.vue` | Thấp | P4, P5 | SPEC-08a: gộp vào MON-025 và LAY-006 ghi rõ tên component, hoặc ghi "bỏ" |
| S10 | Namespace i18n chỉ phủ gián tiếp, cần chủ rõ khi sinh JSON locale: `hooksMgr` (Extensions, EXT-008b?), `memDoctor`, `libVulns`, `libUpdates`, `stringsTable`, `deviceRec`, `peer*` | dò `keys.en.txt` | Thấp | P9, P10 | Ghi ánh xạ namespace sang WP trong SPEC-04 mục i18n (bảng 198 namespace sang SPEC-08a / 08b) để test "mọi key có owner" |

## 3. Mục trùng / xếp sai phase

| # | Vấn đề | Chi tiết | Đề xuất |
|---|---|---|---|
| T1 | **ID parity trùng giữa SPEC-08a và SPEC-08b**: 45 id cùng khoá ở 7 prefix `ACC` (001-003), `ATT` (001-005), `CLS` (001-005), `EXT` (001-008), `KEY` (001-007), `LAY` (001-010), `STS` (001-003) | `EXT` ở 08a là Explorer Tree, ở 08b là Extensions; `LAY` ở 08a là layout workspace, ở 08b là Layout preview XML. Cổng G dùng id làm dòng nghiệm thu và `e2e-coverage.mjs` dùng id làm khoá, sẽ nhầm | Đổi prefix 08b (`EXN`, `LPV`, `ACN`, `ATN`, `CLN`, `KYS`, `STN`) hoặc thêm hậu tố phase (`LAY5-001`, `LAY9-001`); sửa trước khi viết `e2e-coverage.mjs` (WP-09.11) |
| T2 | `remote::summary` xếp P10 nhưng phone đọc workspace từ G5 | Xem S2 | Tách `derive::remote_summary` sang P5 |
| T3 | `useTelegramInbound` (ngoại lệ #3, #4) xếp P10 nhưng native main window có từ P3 | Xem S1 | Quyết định chủ dịch vụ nền ở P3 |
| T4 | `useBugReportPrompts` (nhắc báo lỗi, SET-056 ở P10) cần chạy từ khi native có crash handler (P3) | `useBugReportPrompts.ts:1-12` | Handler crash ở host-core P3; UI nhắc P10 |
| T5 | `MonitorView` toast CI (CIC-002) ở P7 nhưng `useCiEvents` được mount ở `App.vue` từ P4 | SPEC-08a mục 0.1 #1 | Ghi chú P4.3: giữ ở webview tới P7, cờ tắt khi P7 xong |
| T6 | `agent-tools` còn 4 chỗ `localStorage` trực tiếp (F5 SPEC-08b) nhưng prefs migration nằm P1 | `SPEC-08b` F5 | Đã được ghi, kiểm test migration có phủ 4 key này (`ccm.promptQueue.`, `ccm.resumeSchedule`, `ccm.contextWarned`, clash ignored) |
| T7 | SPEC-09 bảng 4.8 gộp 11 file `v101-*` và `v103-polish` vào dòng "Disk 13 script"; `v103-polish` không thuộc Disk | `SPEC-09:71, :368` | Tách `v103-polish` sang nhóm Monitor (G4), liệt kê 12 file riêng |
| T8 | Giao việc ghi 41 E2E, 39 push event, 38 MCP action: số thật là 131 file (58 chạy trong `run.cjs`), 35 subscribe, 25 tool (38 action `handleOrrery`) | đã dò | Chuẩn hoá số liệu trong PLAN / SPEC-09 để tránh review sau lệch số |

## 4. Chi tiết các kiểm tra

1. **Component**: 395 `.vue`. 59 không có tên trong dòng parity: 16 là kit dùng chung (SPEC-04: `ToggleSwitch`, `SegmentedControl`, `AppSelect`, `GlassMenu`, `GlassTooltip`, `InfoHint`, `PanelHeader`, `StatusBadge`, `Pager`, `PanelSplitter`, `ThemePicker`, `FlipChar`, `CountNum`, 3 `illustrations/*`), 28 là wrapper / hàng con (`Setting*`, `Page*`, `Rail*`, `WorkspaceSidebar`, `SideResizer`, `PaneIcon`, `FileTypeIcon`, `PresetIcon`, `LaunchNameField`, `ShortcutTip`, `QuotaEtaLines`, `SettingsDeviceRow`...) phủ qua dòng cha (RAIL, HDR, QTA, SET, DEV), còn lại là mục S3, S4, S8, S9. `LottieArt` bỏ đúng theo C4.
2. **Composable / store**: 177 file, 55 không tên. Phần lớn là helper (`useBump`, `useDismiss`, `usePageActive`, `useInlineEdit`, `useCountUp`, `headVm`...). Đã đọc tay 20 file nghi vấn: `usePanePhone` (REM-023), `useWindowCopy` (virtual view copy, ghi ở BRW / DIF), `useProjectMru` (phủ), `useRunMarks` (EXT-011), `useStartLayouts` (LAY-007), `useDeviceHandoff` / `useShotsHandoff` (prefill, phủ trong DEV / RUN). Sót thật: S1, S5.
3. **Kênh**: A2 cộng đúng 404. Theo thư mục handler thật (`core-desk/src/*`, `shell/src/*`), mọi kênh thuộc 1 dòng domain; không có module nào ngoài bảng. Event dùng tên literal ít (6 / 35) vì SPEC-02 gom theo `<Domain>Event`; nên ghi bảng 35 event sang enum (S7 là 2 event chưa rõ chủ). Kênh `sendSync`: `ccm:core-serve`, `ccm:deepseek-enabled` đã nêu ở SPEC-02 A1.
4. **E2E**: đủ 131 / 131 tên trong SPEC-09; bảng 4.8 liệt kê 120, 11 file còn lại nằm ở dòng gộp (T7).
5. **Phím tắt**: 40 / 40 có (6 id chỉ phủ qua KEY-004 chung, nên thêm test "mọi id trong `defaults.ts` có trong menu mac và command palette"). Các tổ hợp bỏ (Alt+1 / Alt+2 tab Board / Office) đã ghi MON-007.
6. **Dịch vụ không UI**: MCP 25 / 25, `handleOrrery` 38 / 38 (SPEC-01 5.1), deep link 4 / 4 (SPEC-01, SPEC-10), tray (SPEC-05, SPEC-06), notification 9 / 9 (NTF), Telegram bot skill `bot-tele-receive`, `bot-tele-send-notify` (TEL-013). Điểm yếu là S1, S2, S6.

## 5. Thứ tự xử lý đề xuất

1. S1 + T3: chủ nhân chốt cách giữ dịch vụ nền (webview ẩn `embed=services` hay chuyển sớm sang Rust). Việc quyết định chặn G3.
2. T1: đổi prefix id trước khi viết script kiểm đủ dòng.
3. S2 + T2: thêm `derive::remote_summary` vào P5 (SPEC-02 B1, SPEC-08a P5).
4. S6, S7: bổ sung SPEC-01 5.1 và SPEC-08a BRW.
5. S3, S4, S5, S8, S9, S10: thêm dòng parity nhỏ, không đổi kiến trúc.
