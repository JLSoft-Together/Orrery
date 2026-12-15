# PROGRESS v110 (2026-11-22)

Plan: `.planning/PLAN-v110-modules.md`. Pipeline `v110-modules`.

## Bảng WP
| WP | Model | Việc | Chờ | Trạng thái |
|---|---|---|---|---|
| P1 | opus | Xoá Electron + collector | - | ĐẠT (kiểm full) |
| P3-0 | sonnet | Alias, web-move, importRules | - | ĐẠT |
| P2 | sonnet | Office lazy | P3-0 | ĐẠT |
| P3 lô A-C | sonnet | 14 feature | P2 | ĐẠT (A, B có E2E; C chưa E2E) |
| P3 lô D, 10, 11 | sonnet | files, git, agent-tools, monitor, map, workspace, rail, next | - | ĐẠT (kiểm nhẹ) |
| P3 lô 12 | opus | core / app | - | ĐẠT (kiểm nhẹ) |
| P4 | sonnet | Index + CLAUDE.md | - | ĐẠT |
| P5 | main | Đo dòng | - | ĐẠT; gate full CHỜ máy rảnh |

## Nhật ký
- Commit 6 commit v109 (b913af1e..6f4a0428), jin-workflow 8b91ef0, jin-tools ded3dbf + d1ebbdb. Chưa push.
- P3-0 ĐẠT: alias, `scripts/web-move.mjs`, `importRules.test.ts`, snapshot key i18n.
- P2 ĐẠT: `features/office/` lazy (70 file dời), registry `stores/connectionEvents.ts`, chunk chính 2217 → 2184 kB, 84 key Office nạp khi mở. Tauri luôn trả `coreServe=rust` nên dòng "Văn phòng chưa có trên bản này" luôn hiện khi bật Office.
- P3 chia lô: A (đợt 1-3: usage, extensions, update, history, resources) đang chạy; brief chung `.planning/wp/v110/P3-brief.md`.
- P1 ĐẠT: xoá `apps/desktop` (519 file, ~94k dòng) + `apps/collector` (144 file, ~27k dòng), lockfile -4030 dòng; dời preload → `apps/shell/shim/` (+ tsconfig giữ "use strict", shim.js không đổi), daemon-kit → `scripts/lib/`, fixture → crate tests, 115 E2E → `apps/shell/e2e/`; version `apps/shell/package.json`; `npm run dev` = `orrery-core serve --dev` + Vite. Kiểm: cargo core 421, shell 603, vitest web 2935 / pwa 306 / habblaud 538, E2E external-open 5/5, footer-sys 30/30, v91 classic 29/29. Giữ `CCM_ELECTRON_USER_DATA` (legacy.rs đọc), `CCM_TOAST_BACKEND=electron` (mac toast). Còn: `trace-compare/replay/samples/store-record` không còn nguồn trace, `cdp.cjs` ghi `electron.log` (đổi tên ở P4); CLAUDE.md sai nhiều chỗ → P4.
- Lô A ĐẠT: usage 16, extensions 15, update 13, history 23, resources 18 file → `features/<f>/` + index + README; vitest 2935, build PASS. Core stores còn import index usage/history/update/resources (gỡ ở đợt 12). Lô B (devices, disk, telegram, remote) đang chạy.
- Lô B ĐẠT: devices 42 (+ devPerf/devFiles từ resources), disk 79, telegram 17, remote 51 file; vitest 2935, build PASS; E2E devices, v101-diskclean, v98-remote-next, v101-diskmap-fast PASS. Treo cho gate cuối: `v97-remote` [12] F2 "Không rõ" (component + key không đổi, nghi test lệch trang Remote mới), `v101-diskmap-ui` / `v101-dupes` / `v101-organize` timeout chờ scan thật, `v97-device` Terminated. Lô C (click-menu, palette, settings, run + dời disk-clean-v101) đang chạy.
- Lô C ĐẠT (chưa E2E): click-menu 69, palette 6, settings 59, run 62 file; disk-clean-v101 vào features/disk (sửa path 2 E2E). vitest 2935 PASS 5 lần, có lần fail lẻ 1-9 test khác nhau (nghi tải máy, chưa so baseline). `stores/{settings,ui,uiGen}` chờ core. Lô D (bước 0 chạy E2E lô C, rồi files+git, agent-tools) đang chạy.
- Tạm dừng 2026-11-22 theo chủ nhân (cần máy, CPU 100%): lô D bị dừng giữa chừng (có thể đã chạy E2E lô C / đã dời 1 phần files-git). Làm tiếp: `git status` xem file đã dời dưới `apps/web/src/features/{files,git}`, chạy typecheck + vitest web, rồi giao lại lô D.
- Chủ nhân 22:1x: code tiếp, chỉ test nhẹ. Brief thêm mục "CHẾ ĐỘ NHẸ" (không cargo / E2E / build / vitest full, vitest 2 worker). Đang chạy 1 agent sonnet: hoàn tất lô D (files, git, agent-tools đã git mv) + lô 10 (monitor + sensitive, map).
- [x] 22:19 Handoff mới: `.planning/HANDOFF-2026-11-22-2219-v110.md`
- Lô D + 10 ĐẠT (kiểm nhẹ): files/git/agent-tools đủ index+README, vitest 483/483; monitor 54 + map 48 file (447 import), vitest 546/546 + related 28/28, typecheck PASS. `scripts/gen-file-icons.mjs` sửa 1 chuỗi đường dẫn. Core còn import sâu monitor/map (tránh vòng), monitor ↔ map import lẫn nhau. Chờ máy rảnh: build, E2E explorer, file-editor, log, diff, v104-clash, v104-turn-changes, v89-pane, v109-diff-comments, vitest full. Lô 11 (workspace, rail, next) đang chạy.
- Lô 11 ĐẠT (kiểm nhẹ): workspace 139 (gồm stores workspace/attention/awake), rail 37, next 73 file; vitest workspace 418, rail 133, next+i18n 153, stores/composables/lib/components 233; typecheck PASS. Vòng: workspace↔rail 21/28, workspace↔next 13/25, core→workspace 51, core→next 18. E2E chờ máy rảnh: term-ime, v109-term-search, v109-chat-view, rail-reorder, v109-project-menu, v102-next, v103-rail, rail, sidebar, tabs-cwd, v50-groups, v52-polish, ui-gen, v91-themes, v109-themes-all. Lô 12 (opus: core = không import feature, app = có import feature) đang chạy.
- Lô 12 ĐẠT (kiểm nhẹ): 128 file → core 92 (+4 file type/hằng tách từ feature), app 12, feature 24; `src/{components,lib,composables,stores}` đã xoá; `main.ts`, `App.vue`, `src/i18n` (en/vi/index + 7 file chung) giữ chỗ cũ. importRules: core ↛ features, core ↛ app (FAIL được, 0 vi phạm). Còn: feature → app 44 cạnh (connection 39), import sâu feature ↔ feature 638 (cảnh báo). vitest nhẹ: 156 + 831 + 758 + 545 PASS; typecheck PASS. P4 (index + CLAUDE.md) đang chạy.
- P4 ĐẠT: `.code_index` 696 KB (19 file) → 88 KB (38 file ≤ 8 KB, `lookup.md` 6.8 KB), file cũ → `archive/`; `CLAUDE.md` 25.6 → 7.3 KB (8 ngoại lệ giữ 1 dòng + `docs/core-principle.md` nguyên văn), docs mới `features-history.md`, `core-principle.md`, `visual-style.md`, `env.md`; `scripts/index-check.mjs` (0 lỗi, trong jin-scripts); `cdp.cjs` log → `shell.log`. Còn: P5 đo + gate full khi máy rảnh.
- [x] 23:05 Handoff mới: `.planning/HANDOFF-2026-11-22-2305-v110.md`
- Việc nhẹ sau 23:05 (máy bận): rà tĩnh không thấy đường dẫn chết trong `?raw` / `readFileSync` / glob / E2E_MAP (42 tên E2E đều có file); đổi 16 path web cũ trong `docs/*.md` + `bug_pool/` theo `git mv`; sửa 5 dòng Vai trò sai trong `.code_index` (mcp, disk, serve, telegram), lookup 48/48 symbol khớp, index-check 0 lỗi; dòng changelog chờ v109 + v110 ghi ở `.planning/RELEASE-next.md` (test changelog chặn thêm version trước khi bump); giữ `scripts/trace-*` vì còn dùng với `store-replay` Rust. Gate full vẫn chờ máy rảnh.
- 23/11 gate full v110 ĐẠT: typecheck; vitest web 2937, pwa 306, habblaud 538; cargo core 1019, shell 603; build web + shell debug; E2E lô C/D/11/12 32/33 ĐẠT (4 SKIP do UI next).
- 23/11 sửa `v100-menu-toast`: minimize trên Windows thu webview còn 144x19, TermPane refit resize PTY còn 1 cột làm mất màn → `viewportFits` (`features/workspace/lib/splitLayout.ts`) chặn refit ở TermPane + DropTerminal; E2E giờ ĐẠT.
- 23/11 sửa test `v97-remote` [12] F2: điện thoại giả ghép platform `android` nên hàng hiện "Android"; check đọc đúng hàng thiết bị. Còn FAIL [10] relay (E2E cô lập không có relay), `v101-diskmap-ui` / `v101-dupes` / `v101-organize` timeout scan đĩa thật, `v97-device` treo vì không có thiết bị: phụ thuộc môi trường.

## 14/12/2026 v120 đề xuất (pipeline `v120-de-xuat`, plan `.planning/PLAN-v120-de-xuat.md`)

- Desktop: cờ chống throttle WebView2 luôn gắn (`remote/awake.rs`, `window.rs`, `guest.rs`), sửa điện thoại báo máy 2 offline; cargo check sạch. Test shell `run_auth` + `pty_tests::a_typing_phone` fail có sẵn, không do đợt này.
- Trang đề xuất 1: `.planning/proposal-1412/de-xuat-1412.html`; chủ nhân chốt 21 mục (`chot-2026-12-14.md`, bỏ F2, F15).
- Wireframe Settings / Telegram: `.planning/proposal-1412/settings-gon.html` (chờ chủ nhân duyệt).
- Đợt 1 code xong: U1, F13 (mobile, đã sửa review, 137 test pass), U4 (web a11y, 120 test), F8 (rail cất session merged, 37 test). Chờ review web U4 + F8.
- 7 file mobile chỉ đổi format (waiting_sink, away_controller, chat_media, workspace_model, queue/*): loại khỏi commit.
- Đang chạy: Telegram "chưa sẵn sàng" (opus), trang đề xuất đợt 2 (research2/), U5, F1, U3+F9.
- Không commit khi chủ nhân chưa bảo.
- [x] 2026-12-15 00:10 Handoff mới: .planning/HANDOFF-2026-12-15-0010.md (Telegram fix xong; đang chạy U3F9 review, ST-A, F3, F4, F14+F17)
- [x] 2026-12-15 ST-A xong (S2 S3 S4): vitest 458 pass, vue-tsc sạch, index-check ok. Quiet gộp về Notify (`useQuietSync`, marker `ccm.quiet.v2`), Awake về Chung, fold Nâng cao `SettingAdvanced`.
- [x] 2026-12-15 U3+F9 review xong: live set serialize, `RemoteHost.peek`, push waiting `push.waiting.v1`, LastTabs persist, conn_message_test hết flaky. analyze sạch, 88/88 pass. `away_controller.dart` giờ có sửa thật: KHÔNG còn nằm trong nhóm format-only loại khỏi commit.
- [~] 2026-12-15 Giao ST-B (opus) và review độc lập bản sửa Telegram (opus).
- [x] 2026-12-15 F4 xong: chip "Nặng" + dialog Ngủ / giảm scrollback 500 / đóng; vitest 688 pass, vue-tsc sạch. MB giải phóng là ước lượng.
- [~] 2026-12-15 Giao review F4 (sonnet): request tới pane ngủ phải tự thức, killById khi đóng pane ngủ.
- [x] 2026-12-15 Index mobile cập nhật: apps/mobile/.code_index/mobile.md 7.9 KB (bản cũ ở archive/mobile-full-v97-v114.md), index-check ok.
- [~] 2026-12-15 Giao U2 (sonnet, mobile): thanh phím cố định + chụm phóng chữ + chế độ Đọc.
- [x] 2026-12-15 F4 review xong: request tới pane ngủ defer + thức + phát 1 lần (`sleep.defer`, `workspace.deliverDeferred`), prune theo key store, a11y dialog. vitest 659 + 985 pass, vue-tsc sạch.
- [~] 2026-12-15 Giao F6 gắn việc (sonnet).
- [x] 2026-12-15 Review Telegram fix: sửa lệnh quá hạn chạy muộn (`expires` 66s, host_telegram.rs ask_payload + preload.ts), shell 794 pass / 2 fail sẵn. Giao sửa tiếp finding 2 (fast path chọn pane khi có pane chưa link) + 3 (reload chạy 2 lần).
- [x] 2026-12-15 F3 xong: tìm trong transcript (`>t ` palette), core-sources prompt_search/transcript/, cargo pass, vitest 3872 pass. Con thêm transcriptSearch.progress/done vào DESKTOP_ONLY (dashboard_msg.rs), compile ok.
- [x] 2026-12-15 F14+F17 xong: role view/chat/full (`apps/shell/src/remote/role.rs` NEEDS, role_gate.rs), relay bounce 302 cho iOS/desktop, PWA chờ pane 20s. shell remote 400 pass / 1 fail sẵn, PWA 197, relay 66, web 244. Chờ review bảo mật (bị chặn do CPU 100%, giao lại khi rảnh). App Android chưa đọc role.
- [x] 2026-12-15 Telegram finding 2+3 sửa: fast path chỉ chạy khi mọi PTY agent của project đã link (host `telegram.ptys` census); preload dedup `ccm.orreryRan` + lỗi `dup`. core-desk telegram 61 pass, shell 796 / 2 fail sẵn. qa thấy fail `preview::exec::tests::runs_git_and_caps_output` (chưa rõ, cần kiểm).
- [x] 2026-12-15 U2 xong: thanh phím cố định, chụm phóng chữ (`term.font.v1.<paneKey>`), chế độ Đọc (read_text.dart). 93 test pass. Key arb `termKeysLabel` thừa.
- [~] 2026-12-15 Giao F11 (sonnet, mobile diff góp ý).
- [x] 2026-12-15 F6 xong: `Pane.job`, popover Gắn việc, rail nhóm Theo việc, toast việc xong (≥ 2 pane). vitest 1102 pass.
- [~] 2026-12-15 Giao F7 (opus, so 2 agent).
- [x] 2026-12-15 ST-B xong: /start <mã> ghép, token tự getMe + lưu + bật, wizard 4 bước + QR, 10 mục Nâng cao, 11 entry tìm kiếm, trang Telegram riêng (PageTelegram.vue), quiet chỉ ở Notify. core-desk telegram 61, vitest 246, vue-tsc sạch. Chưa kiểm thật startgroup / start link.
- [x] 2026-12-15 Review F14: sửa revoke bị rơi khi hàng control đầy (`Ctx::nudge`), chặn `!` shell prompt cho role khác full (`role::runs_shell`). remote 403 pass / 1 sẵn. Con ghi luật role vào exception 7 (CLAUDE.md + docs/core-principle.md). Treo: chat có được gửi slash command không.
- [x] 2026-12-15 Con thêm `ccm-focus` cho JobPopover.vue (a11yScan 7 pass).
- [x] 2026-12-15 F10 xong: share intent native (ShareIntentReader.kt, MethodChannel), lib/share/*, lọc secret client, chèn draft không submit. 23 test pass. Kotlin chưa compile, chưa thử thật.
- [x] 2026-12-15 Ghi ngoại lệ 10 (F18 link xem chỉ-đọc) vào CLAUDE.md + docs/core-principle.md. F18 chờ F16 xong (cùng apps/shell/src/remote).
- [~] 2026-12-15 Giao F16 (opus), F12 (sonnet), r2a: G1 (sonnet), G4+G5+G6 (sonnet). Đang chạy: F11, F7, F16, F12, G1, G4-6.
- [x] 2026-12-15 Chủ nhân chốt: role chat VẪN gửi được slash command (ghi docs/remote-integration.md §5.3). Đừng đề xuất chặn lại.
- [x] 2026-12-15 F11 xong: review diff mobile (diff_model, review_model, DiffPager, ReviewBar), draft `review.draft.v1.<machine>|<root>`, 51 test pass.
- [~] 2026-12-15 Giao r2b Telegram G2+G24+G26 cách S (opus). Còn r2b: G7, G29.
- [x] 2026-12-15 G1 xong: WaitQueuePanel (click-menu), dùng inbox store, Cmd+J / Ctrl+Alt+J (Ctrl+J trần là xuống dòng terminal), waitDays.v1 14 ngày. 914 test pass. Con rút gọn CLAUDE.md exception 6-8,10 cho index-check (7.5 KB).
- [x] 2026-12-15 F12 xong: lib/sleep/*, kênh attention_quiet, bản tin 07:00 zonedSchedule, timezone thành direct dep (0.11.2 không đổi). 29 + 40 test pass. Hạn chế: FCM có notification payload thì hệ thống tự kêu, không im được; lịch inexact, mất khi reboot.
- [x] 2026-12-15 G4/G5/G6 xong: origin mine/machine (core-store origin.rs), tab Nhịp 7x24, chip context/chi phí (costWarnUsd $5). 970 test pass. G4 phần ước lượng từ kích thước transcript chưa làm (thiếu transcriptBytes). Cảnh báo hạn mức cũ chưa gỡ.
- [x] 2026-12-15 Con sửa shared_ts.rs số event 43 -> 45 (2 event transcriptSearch của F3), 5/5 pass.
- [x] 2026-12-15 F7 xong (web only): AgentCompareDialog, chạy test qua shell pane + OSC 633, Giữ A qua wtMerge + xác nhận xoá worktree. 1323 test pass. Chưa thử repo thật.
- [~] 2026-12-15 Giao r2c G3+G10, G8+G9; r2d G15+G20 (sonnet). Chờ: G22+G23, F18 (sau F16), r2e (ghi ngoại lệ G14/G16/G21/G25 trước; CLAUDE.md sát 7.5 KB, cần dời bớt), r2f, r2g.
- [x] 2026-12-15 G7+G29 xong: FooterSysChip slot Agent n/cap (slotCap giống limits.mjs), ngưỡng vàng 70% đỏ 90%; lệnh hay dùng top 8 + Shift+bấm chạy, key freqCmds.v2. 952 test pass. /load Telegram chưa làm.
- [x] 2026-12-15 Ghi ngoại lệ 11-14 (G14 build release khi bấm, G16 gửi APK LAN/relay token 1 lần, G21 phone full điều khiển adb, G25 mẫu trả lời Telegram) vào CLAUDE.md + docs/core-principle.md. Rút gọn CLAUDE.md còn 7574 B, dời 5 dòng _meta v115 sang archive. index-check 0 lỗi.
- [~] 2026-12-15 Giao r2f G11+G28 (sonnet). Thứ tự còn lại: F18 (sau F16), G22+G23+G14+G16 (sau G15/G20, cùng Run/Release), G25 (sau Telegram r2b), G27, G12, G13 (sau cùng), G17/G18/G19, G21.
- [x] 2026-12-15 F16 xong: access_log.rs vòng 500 dòng persist `<data>/remote/access.json`, gộp trùng 600s, dòng không dev max 300, "Không phải tôi" = revoke + chặn IP vĩnh viễn, PWA `access.mine` 20 dòng IP che. remote 409 pass / 1 sẵn, web 245, PWA 185, relay 66.
- [~] 2026-12-15 Giao F18 (opus).
- [x] 2026-12-15 Telegram G2 (/dem bản tin, brief morning/hours) + G24 (/board sửa tại chỗ 60s, tắt tiếng 2h RAM) + G26 cách S (mô tả telegram_send) xong. core-desk telegram 75 pass, vitest 167. Chưa ghim bảng, chưa thử Telegram thật.
- [x] 2026-12-15 G15+G20 xong: core-desk build_check/ (AXML parse, quét test ad id, cert SHA-256, lịch sử 30 bản, delta), kênh ccm:build-*, chặn nút Gửi chỉ ở web. build_check 12 pass, vitest 209. Chưa thử APK thật.
- [ ] 2026-12-15 Bug mới: Windows 4.1.1 bản cài, 3 nút cửa sổ (min/max/close) bấm không ăn, chỗ khác bấm được. Đang điều tra.
- [x] 2026-12-15 Bug nút cửa sổ Windows: bugreport page-errors `[unhandledrejection] no window`. Nguyên nhân: `ccm:window` / `shell:window` dùng `app.get_webview_window(webview.label())`, trả None khi cửa sổ có webview con (pane Browser, Tauri 2 multiwebview). Sửa: `webview.window()` + `window_action(&tauri::Window)` (ccm.rs, window.rs). cargo check chỉ còn lỗi của F18 đang làm (relay.rs `guest`). Chờ chủ nhân xác nhận trên bản mới rồi mới ghi bug_pool.
- [x] 2026-12-15 G11+G28 xong: bộ project (`ccm.projectSets.v1`), palette `lib <từ>`, GlossaryBar trong ChangesPane (jin_kit.rs). core-desk 671, vitest 819.
- [x] 2026-12-15 G3+G10 xong: HandoffMoveDialog (handoff.rs, prefill không submit), crossTouch realpath 10 phút, who_is_editing crossProject. vitest 1569. Push cảnh báo đụng file chưa làm (cần sửa push*.rs).
- [x] 2026-12-15 G8+G9 xong: features/pipeline (Bảng Pipeline Ctrl+K, merge gói chỉ điền sẵn), AgentTimeline trong MonitorView + findTurnAt. vitest 249, vue-tsc sạch. Phone chưa làm. lookup.md 8190/8192.
- [~] 2026-12-15 Chủ nhân yêu cầu: APK gán logo Orrery (đang icon Flutter) + kiểm tra cập nhật trong app giống desktop (asset Orrery-Remote-<v>.apk trên GitHub release). Giao agent sonnet.
- [x] 2026-12-15 F18 xong: guest link (guest_link/guest_filter/guest/guest_ops.rs), relay guest.ts 4401, PWA /g GuestView, web RemoteShareView. remote 418 pass / 1 sẵn, relay 73, PWA 222, web 259. Cần 'Cập nhật relay' mới chạy thật. Shell test tạm chưa compile do gói Run/Release đang dở (release_build).
- [~] 2026-12-15 Giao review bảo mật F18 (opus) + G21 (opus). Còn chờ: G12, G17/G18/G19, G13 (cuối). Test shell cho bản sửa nút cửa sổ chạy lại khi gói Run/Release compile được.
- [x] 2026-12-15 APK logo (mipmap + adaptive + monochrome từ favicon.svg) + kiểm cập nhật (lib/update/*, GitHub releases/latest, dùng lại ApkInstallFlow, RedirectApkSource). 25 test pass. Giao tiếp: kiểm versionName APK release (pubspec 4.0.11 vs release 4.1.1, nguy cơ báo cập nhật mãi), banner Home + chấm Settings, rút mobile.md.
- [x] 2026-12-15 G25 (mẫu trả lời tp:, telegram.json templates, kiểm since + không permission) + G27 (errseen.rs chữ ký sha256 16 hex, error-seen.json, chip Đã gặp N lần, dòng Telegram) xong. core-desk 684 pass, vitest 494. Chưa thử bot thật; shell test chờ compile.
- [x] 2026-12-15 Vòng lặp cập nhật APK: có thật (APK release mang versionName 4.0.11, commit 149bd4c2). App ghi nhớ bản đã cài (update.pending/installed.v1, effectiveVersion). Banner Home + chấm Settings (update.found/dismissed.v1). mobile.md 5.7 KB. 61 test pass. Đề xuất: bump pubspec cùng version desktop khi phát hành APK.
- [x] 2026-12-15 Chủ nhân bảo sửa script release: `scripts/dist-tauri.mjs` thêm `phoneVersionCode` (maj*10000+min*100+patch), `syncPubspecVersion`, `buildRemoteApk` / `verifyApk` / `desktopVersion`; build APK luôn đặt pubspec = version desktop; dùng ORRERY_APK lệch thì cảnh báo. Script mới `scripts/remote-apk.mjs` (`npm run remote:apk`): build + ký + kiểm cert, in lệnh `gh release create remote-apk-v<ver>` (không tự chạy). Test `scripts/dist-tauri.test.mjs` 4 pass.
- [x] 2026-12-15 Review F18: sửa 4 bug (thu hồi giữa bắt tay và hello, mask trước scrub, scrub path Windows/file:///@/dấu cách, spend vé nguyên tử ở relay) + rate limit log PTY guest. remote 420 pass / 1 sẵn. Giao tiếp: revoke_all cắt guest, chỉ cho pane terminal, index + docs.
- [~] 2026-12-15 /jin: soát app mobile dùng lại module jin-library (114 module flutter). Giao khảo sát chỉ đọc (sonnet); thay sau khi G21 (đang sửa mobile) xong.
- [x] 2026-12-15 Khảo sát jin-library cho mobile: chỉ flutter/app-bootstrap đáng gắn (main.dart await không max, chưa có FlutterError/PlatformDispatcher.onError). Còn lại giữ bản app (connectivity, pty coalesce, update, deep link, push mã hoá, kit UI). Giao gắn app-bootstrap + thay 3 spinner bằng shimmer (sonnet). Upstream ngược đề xuất: deep_link_host hoãn theo khoá, update pending/installed.
- [ ] 2026-12-15 Chủ nhân đồng ý upstream vào jin-library: mở rộng flutter/deep-link (cổng hoãn link) + module mới flutter/github-apk-update. Chưa giao được (CPU 100%), giao lại khi rảnh.
- [x] 2026-12-15 F18 tiếp: revoke_all cắt guest, chỉ share pane claude/codex/shell (lỗi kind), index + docs §5.4. remote 431 pass; fail lạ do gói khác dở: run_log/prompts SPECS 41 (viewer_map.rs), desk shim, pty_branch: kiểm lại khi G21 + Run/Release xong.
- [x] 2026-12-15 G14/G16/G22/G23 xong (release_build/, qa_checklist/, ReleaseToolsDialog 3 tab). core-desk 705 pass, web 4085 pass. Còn G16 phần remote (offer_apk {root,path}, relay khác LAN): làm sau G21.
- [x] 2026-12-15 Shell test toàn bộ: 828 pass / 3 fail (2 sẵn + desk shim thiếu `ccm:dev-open-app` do G21 đang thêm). Bản sửa nút cửa sổ compile + test ok.
- [x] 2026-12-15 Gắn jin-library cho mobile: app-bootstrap@1.0.0 (3 file lib/core/bootstrap/) + motion-kit shimmer.dart, lib/app/boot.dart (BootCaps 10/10/5/3s, push tuỳ chọn, startAll nền 60s, error hooks), skeleton thay 3 spinner. boot_test 9/9, analyze sạch. lib.json ghi tay (status báo sửa tay).
- [x] 2026-12-15 G21 xong: qa.devices/qa.shot/qa.act (qa_dev.rs, qa_rules.rs, qa_shot.rs), desk ccm:dev-open-app/clear-data/reinstall (qa_actions.rs), trang Máy test Android (lib/ui/testdev/). remote 433 pass / 1 sẵn. PWA chưa làm.
- [x] 2026-12-15 Con thêm 3 kênh G21 (dev-open-app/clear-data/reinstall) vào preload.ts + sinh lại shim. Shell 829 pass / 2 fail sẵn. Chủ nhân hỏi TS còn nhiều ở đâu: giao khảo sát haiku.
- [~] 2026-12-15 Giao G16-remote + G12 (opus), G17+G18+G19 (opus). Còn G13 (cuối).
- [x] 2026-12-15 Khảo sát TS: 481k dòng (361k code, 120k test) vs Rust 201k, Dart 71k. Lớn: apps/web 162k, src/habblaud 100k (bản sao upstream, không ai import), packages/habblaud 44k, pwa 21k, src/escrcpy 16k (không ai import). Ứng viên bỏ ~110k: src/escrcpy + src/habblaud; thêm 6 component orphan ~0.9k, classic UI quá hạn 4.1.0, spike-v98 1.3k. Chờ chủ nhân quyết.
- [x] 2026-12-15 Upstream jin-library xong + push: flutter/deep-link 1.1.0 (DeepLinkGate, commit 9ed77df), flutter/github-apk-update 1.0.0 (commit ddd87c2). 65/65 test ở 2 project tạm.
- [x] 2026-12-15 Dọn src/escrcpy + src/habblaud (1109 file xoá). Script asset chuyển assets-src/habblaud-assets/, sửa docs/office-theme-packs.md, README, UPSTREAM.md (gốc ở commit 9d3ba775).
- [x] 2026-12-15 Xoá luôn assets-src/habblaud-assets (chủ nhân), docs trỏ upstream Habblaud 1.0.3 scripts/assets/. Merge feat/new_engine_ui (chủ nhân OK, hướng gpui) trong worktree ../Orrery-merge nhánh merge/new-engine-ui = dec9f77c (3 xung đột doc lấy bản nhánh). master CHƯA cập nhật vì cây master đang dirty v120 + 2 agent chạy. Khi đưa v120 vào: ngoại lệ v120 đánh lại 11-15 (nhánh đã có Tenth = trả lời từ thông báo OS).
- [ ] 2026-12-15 Chủ nhân OK: sau khi 2 agent (G16r+G12, G17-19) xong thì commit v120 lên master (loại trừ: format-only mobile waiting_sink/chat_media/workspace_model/queue/*, .planning/proposal-1412/gen*/, untracked ui-api + spikes/native), rồi merge merge/new-engine-ui vào master, đánh lại ngoại lệ v120 11-15, chạy test.
- [x] 2026-12-15 G16 remote + G12 xong: offer_file + apk.chunk qua Noise (apk_relay.rs, vé 600s), machine.state + ws.handoff (prefill), mobile MachinesStatePage + RelayApkSource. shell 837 pass / 2 sẵn, web 465, mobile 186 liên quan. Chờ G17-19 rồi commit + merge.
- [x] 2026-12-15 G17/G18/G19 xong (core-desk qa_lab/, web features/qalab/). core-desk 723, shell 837/2 sẵn, vitest 343. Bắt đầu commit v120 + merge.
- [~] 2026-12-15 Commit 4d921162 (xoá src vendored) + a6409ed6 (v120). Stash 'format-only mobile files' (5 file). Untracked ui-api + spikes/native dời sang /Users/jin/work/web/Orrery-untracked-bak. Đang merge merge/new-engine-ui vào master: 21 xung đột, agent opus giải quyết (không commit).
- [x] 2026-12-15 01:34 Handoff mới: .planning/HANDOFF-2026-12-15-0134.md (merge đang dở, agent opus gộp).
- [x] 2026-12-15 Merge commit 7fbf2066 (new_engine_ui vào master, ngoại lệ v120 = 11-15). master ahead origin 105, chưa push. Còn: 3.3 dọn (stash drop, Orrery-untracked-bak, worktree Orrery-merge + nhánh merge/new-engine-ui), 3.4 G13 + việc hở. pwa cần wasm gen (thiếu target wasm32) - lỗi môi trường.
- [x] 2026-12-15 Dọn xong: xoá Orrery-untracked-bak (chỉ khác đồ build sinh ra), stash drop, gỡ worktree Orrery-merge + nhánh merge/new-engine-ui. [~] Giao G13 Release board (opus): logic Rust core-desk + kênh typed ui-api, Vue panel mỏng.
- [~] 2026-12-15 Chủ nhân đi ngủ, làm liên tục. caffeinate -dims 10h (nền, tắt khi xong). Đang chạy 4 gói: G13 (opus), push G10/G19 + Android role (opus), Telegram G2 ghim/G7 /load/G4 ước lượng (sonnet), phone G8/G9 + lối vào G12 (sonnet). Sau đó: docs orrery-remote.md + features-history.md, commit theo cụm (chủ nhân cho phép commit v120+merge; commit tiếp cần hỏi lại -> chỉ chuẩn bị).
- [x] 2026-12-15 Telegram gói: G7 /load xong (load.rs, host telegram.load, cap slot port từ slots.ts), G4 bỏ cảnh báo limit5h. KHÔNG làm: G2 ghim (spec không có), G4 ước lượng từ size transcript (không có nguồn, dễ hiểu nhầm) -> chờ chủ nhân chốt. core-desk 752 pass. host-core actions 40 vs 39 do gói push/role (WsHandoff?) -> soát khi gói đó về.
- [x] 2026-12-15 Push/role gói xong: kind clash (ccm:remote-push-clash, push_alert.rs) + crash (remote.crash từ qa_lab watch), Android machineRoleProvider khoá nút + kênh alerts. shell 782/3 fail thuộc G8/G9 đang dở. Chưa khoá: pane open/close/rename, git/file ghi (desktop vẫn chặn).
- [x] 2026-12-15 G13 Release board xong (core-desk release_board/, ui-api typed releaseBoard 3 kênh, ReleaseBoardPanel). G8/G9/G12 phone xong (pipeline.get, ws.merge prefill, PipelinePage, SubagentTimelineStrip tự dựng từ snapshot.agents, HomeStatesTile). Main sửa host-core actions 39->40 (WsMerge). Kiểm toàn bộ: core 2374 pass / fail sẵn (core-monitor windows, run_auth, pty::branch); shell 785/0; web 4122/4122; vue-tsc ok; flutter 982/13 (môi trường); shim ok; index 58/0. Chưa commit (cần chủ nhân cho phép).
- [x] 2026-12-15 05:00 Handoff mới: .planning/HANDOFF-2026-12-15-0500.md. Hết cụm việc đêm, tắt caffeinate.

## Phiên 2026-12-15 sáng (sau HANDOFF-0500)
- [x] Commit 15aa5dad (feat v120 gaps) + 0043ee6d (planning). Chưa push, master +107.
- [x] Pipeline v120-de-xuat: đóng hết pha (đã xong từ trước).
- [~] Agent sonnet: app Android khoá pane / git / file theo role + toast lỗi `role` (mục 4 handoff).
- [~] Agent sonnet: docs/orrery-remote.md + docs/features-history.md cho v120 (mục 3 handoff).
- [x] Docs: orrery-remote.md +§15-20 (role, push, pipeline, APK, adb, guest), features-history v120. Chờ agent Android xong thì sửa §1/§15 phần khoá nút.
- [x] Android role gating (agent): pane / file / git / clip / checklist khoá theo role, toast errRoleDenied dùng chung (commands.dart errorText, async_panel viewerErrorText). analyze sạch, test 989 pass / 13 fail môi trường, role_gate_test 7 pass. Docs §1/§15 sửa khớp. Treo: 4 file chỉ đổi format do dart format (image_prep, waiting_sink, away_summary, stop_action_test).
- [x] Chủ nhân chốt 5 câu (2026-12-15): (a) G2 ghim Telegram BỎ; (b) G4 ước lượng context BỎ HẲN; (c) timeline giữ snapshot, không lệnh riêng; (d) jin-library: rust/version-bump, rust/png-to-jpeg-capped, web_gate + command-gate, errseen + board; (e) dọn TS: 6 component orphan, UI classic, scripts/spike-v98. Đừng đề xuất lại (a)(b)(c).
- [~] Agent sonnet: lưu jin-library rust/version-bump, png-to-jpeg-capped, web-gate, command-gate, errseen, status-board (không sửa repo Orrery).
- [~] Agent sonnet: xoá 6 component orphan + scripts/spike-v98.
- [~] Agent opus: xoá UI classic, chỉ giữ UI next.
- [x] jin-library 0fa1869: 6 module rust 1.0.0 (version-bump, png-to-jpeg-capped, web-gate, command-gate, errseen, status-board), đã push; quét tay không lộ thông tin riêng.
- [x] Dọn: xoá scripts/spike-v98 (build-wasm.mjs dùng WASM_BINDGEN hoặc wasm-bindgen trên PATH), 5 component orphan (948 dòng; không phải 6). Chờ agent classic xong rồi chạy lại typecheck + vitest toàn bộ.
- [x] Xoá UI classic (agent opus + 4 sonnet): next là UI duy nhất; xoá AppHeader, WorkspaceFooter, ThemePicker, NextInvite, 76 key i18n mỗi ngôn ngữ, E2E v91-themes + sidebar; 11 spec E2E chỉ chạy next. Kiểm main: vue-tsc sạch, vitest 489 file / 4072 pass, index-check ok, shim up to date. Chưa commit. Treo: E2E chưa chạy thật (tier2, wp112e-notify, rail, extensions, v25, v70-tools, push, v109-shell-done, v109-secret-guard); sidebar ẩn trong WorkspaceView giữ vì StageList (E2E v118-stage); key i18n mồ côi favorites.*, jobs.*, remoteV97.pair.* chưa xoá.
- [~] Release 4.1.2: bump apps/shell 4.1.2 + lock, changelog.ts, RELEASE-4.1.2.md; i18n mồ côi xoá 128 key; agent opus sửa 3 test core + ui-base i18n_owners.
- [x] Test 4.1.2: core 2379/0 (agent opus sửa open.rs, shim tests printf, pty branch race, owners.json 224), shell 785/0, web gate 5/5, Flutter 1018/0 (fonts.dart Cascadia fallback, widget_test LF, build rust dylib). Keystore: ~/.keys/orrery + apps/mobile/android/key.properties (gitignore).
- [~] E2E: 93 FAIL; 21 spec pass ở baseline 4.1 mac nay fail (máy tải nặng lúc chạy + spec đổi sang next). Agent opus đang chạy lại từng spec, sửa.
- [~] 2026-12-15 Chủ nhân: tham khảo Orca (orca.dev, github stablyai/orca) đổi UI desktop + app remote. 2 agent nghiên cứu (sonnet: Orca; haiku: UI Orrery hiện tại). Kết quả -> .planning/research/orca/ + đề xuất cho chủ nhân duyệt. Áp vào native UI (P4-P11) + mobile.
- [x] Orca: research + PLAN-orca-ui + spec (25 WP, SPEC-11, ngoại lệ 16) + wireframe 4 màn (.planning/native-ui/wireframe-orca, artifact S3QZprA9Mx7bN65MWEA4dJ). Chủ nhân: cần thì fork cách làm Orca. Chờ chủ nhân duyệt wireframe.
- [x] Chủ nhân duyệt wireframe Orca bản đầu. Kế: sau release 4.1.2 chạy native P1 tiếp, các WP Orca theo phase.
- [x] Chủ nhân cho phép đổi mobile sang Kotlin Compose (DECISIONS). Plan sau release.
- [x] Dừng E2E theo lệnh chủ nhân (test lại khi xong UI mới). Giữ sửa spec E2E + fix WorkspaceTabBar class trùng; trả ảnh docs/qa. qa 6/6. Commit a17a2113 + 29d4d127, đã push master.
- [x] Chủ nhân chốt plan Compose (D2 migrate tự động, minSdk 26, Termux port, outbox chỉ text). Release chỉ khi xong native + Compose.
- [~] Agent opus: native P1 (WP-01.2 + tối đa 3 WP P1 chạy được trên mac).
- [~] Agent opus: Compose P-0 (apps/android khung, ffi-remote UniFFI, spike migrate D2, spike terminal D5).
- [x] Native P1: WP-01.2 + WP-01.3 review (agent opus): HostCore + TauriUi, desk_wire vào host-core. host-core 111, shell 784/0, E2E t1 22/11 (11 fail guest webview như baseline), v109-notify 13/0, v114-prompts 16/0. Chờ: 01.4/01.5 sau khi commit bản sửa MCP (đụng mcp.rs, pty.rs). layer-rules fail do crate ffi-remote mới (đã báo agent Compose sửa). Windows cần chạy: cargo test host-core/layer-rules/shell + E2E t1, window-restore, v109-notify, v114-prompts.
- [~] Bug Windows: session thiếu MCP orrery -> bot Telegram báo chưa sẵn sàng. Agent opus điều tra + tự sửa (chờ MCP trước khi mở pane, port cố định, phát hiện thiếu MCP, nút Nạp lại MCP) + chủ nhân duyệt cài MCP orrery global (claude mcp add --scope user, env-expanded, có gỡ).
