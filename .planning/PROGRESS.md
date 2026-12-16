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

- Lưu trữ: `progress/PROGRESS-2026-12-14-v120.md` (v120 đề xuất 14-15/12, merge new_engine_ui, đêm 15/12).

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
- [x] Commit + push c7a414f1 (fix MCP), 0423e0f1 (native WP-01.2/01.3), 76b73429 (Compose P-0), 732ddd40 (planning). Chủ nhân chốt 4 câu Compose. [~] Agent opus native P1 tiếp WP-01.4+.
- [x] 11:08 Handoff mới: .planning/HANDOFF-2026-12-15-1108.md (2 agent đang chạy: native P1 WP-01.4+, Compose P-A).
- [x] 11:09 Đóng pipeline v120-de-xuat (mọi pha xong, đã commit 15aa5dad).
- [x] 11:10 SPEC-08a P5.5a: PHD-013/014 nhãn thiếu MCP + nút Nạp lại MCP (mặc định đã giữ).
- [~] 11:12 Giao agent opus: khung app mac SwiftUI theo wireframe Orca (apps/mac).
- [~] 11:14 Giao agent opus: khung app Windows GPUI (apps/win) theo wireframe Orca.
- [x] 11:38 Khung app mac nghiệm thu: 36 test xanh, arch-check 0; commit f3958508 (không push). Ảnh QA gửi Telegram. [~] Giao lượt 2 mac: lấp khoảng trống wireframe.
- [x] 11:47 Compose P-A commit b12b33e6; khung Windows commit 4adc2dab (49 test). Không push. [~] Giao: Compose merge A7 + P-B; Win lượt 2; mac lượt 2; native P1 WP-01.6.
- [x] 11:59 Mac lượt 2 commit e93574bf (63 test). [~] Giao mac lượt 3 (model picker, diff/review, worktree git, thông báo gom, Files, Settings, snapshot test).
- [~] 14:01 Hết quota 5h lúc ~13h làm 5 agent dừng; đã resume: WP-01.10, mac lượt 3, win lượt 2, Compose A7+P-B. WP-01.6/03.2 done, 03.8 review (cargo fmt đổi 24 file term-core, giữ format như lần dart format). Chờ 01.10 xong mới commit P1 (file đan nhau).
- [x] 14:03 P1 lượt 3 commit f8f3d503 (WP-01.6, 01.10, 03.2, 03.8; core 378/0 các crate chạm, shell 664/0). Win lượt 2 commit dc6736f3 (82 test). Không push.
- [x] 14:16 Mac lượt 3 commit c48c5836 (94 test). Lỡ gộp rename staged của agent P1 vào commit, đã reset --soft và commit lại chỉ file mac (rename P1 vẫn staged). [~] Giao mac lượt 4 (git ghi, comment diff, highlight, tạo worktree, settings).
- [x] 14:27 Win lượt 3 commit 28b392b0 (111 test). [~] Giao win lượt 4 (git ghi, comment diff, highlight, watcher, tích hợp Windows cfg).
- [x] 14:41 Mac lượt 4 commit bb1af925 (124 test). Hook open-diff tắt, jin-workflow 92f19c8. [~] Giao mac lượt 5 (Quỹ đạo, Usage, chi tiết session, rail parity).
- [x] 14:52 Win lượt 4 commit 68190373 (183 test, clippy target windows sạch). [~] Giao win lượt 5 (đuổi kịp mac r4 + Quỹ đạo/Usage/chi tiết/rail).
- [x] 15:05 P1 lượt 4 commit 3a4f22a5 (WP-01.7/01.8/01.9). Handoff mới: .planning/HANDOFF-2026-12-15-1505.md
- [x] 15:13 Compose commit c0316a60 (A7 + B2..B9 + C1 + E2, unit test xanh). Tạm dừng Compose theo chủ nhân; 3 WP dở ở worktree mc-b8/mc-c2/mc-f1, đã ghi vào handoff mục 3b.
- [x] 15:14 Mac lượt 5 commit 9a54310a (158 test; sửa dòng diff full width + nút 1 shape). Compose agent về: 1093 test xanh, B8/F1/C2 dở ở worktree (handoff 3b).
- [~] 15:14 Giao P1 lượt 5: WP-01.11, 01.13, 01.14a rồi 02.0f ffi-swift (mở khoá lõi thật cho mac). Win lượt 5 đang chạy.
- [x] 15:19 Win lượt 5 commit e00b939a (216 test). [~] Giao mac lượt 6 + win lượt 6 (board, banner, snooze, rail peek/multi, layouts, overview). P1 lượt 5 đang chạy.
- [x] 19:06 P1 lượt 5 commit 3f3e524d (WP-01.11/01.13/01.14a done, 02.0f review; core 3243/0, shell 52/0). Tiếp: WP-06.0 OrreryFFI vào apps/mac sau khi mac lượt 6 xong.
- [x] 19:10 Mac lượt 6 commit 3a4da298 (203 test), Win lượt 6 commit c9c7322d (234 test). [~] Giao WP-06.0: app mac chạy lõi thật qua FFI (bundle debug .dev, data dir riêng). Đang chạy: native P2, G8 QA.
- [x] 19:17 Handoff mới: .planning/HANDOFF-2026-12-15-1917.md (đang chạy: WP-06.0, native P2, G8 QA).
- [x] 19:19 WP-03.4 commit (term-core menu, golden 23 fixture khớp TS, term-core 91/0). WP-02.6 core-vm xong, commit chung khi WP-02.7 + 02.13 về (cùng crate). Đang chạy: WP-06.0, WP-02.7, WP-02.13, G8 QA.
- [~] 19:20 Giao Windows lượt 7: app win chạy lõi thật in-process (host-core facade, HostUi GPUI, CoreSource) + lấp gap lượt 6. Không sửa host-core (WP-06.0 đang sửa).
- [x] 19:25 G8 QA xong, commit cedaca8a (fix top bar landscape; report .planning/mobile-compose/G8-QA-report.md). Mở: IME đôi khi không bật, offline 76s khi socket treo. Commit 60eb5675 sửa golden usage. Compose vẫn tạm dừng.
- [x] 19:40 Commit e174896a core-vm (WP-02.6/02.7/02.13) + host-core Pump + core-http typed tap. wp-status đã ghi 4 WP. [~] index core-vm (haiku). Chờ: apps/shell + apps/win Cargo.lock cần cập nhật (host-core thêm core-vm/term-core) — làm sau khi WP-06.0 + win lượt 7 về.
- [x] 19:46 Win lượt 7 commit badcce28 (core thật in-process, 251 test, AUMID debug .dev). Phụ thuộc host-core term_hub/facade còn chưa commit (WP-06.0 đang sửa). Đề nghị API host-core: config_from, paneId trong TerminalSession, Ready cols/rows, cờ tắt MCP headless, tách TLS.
- [x] 19:47 G8 lượt 2 commit 89ba7d1a (offline 76s -> 9-16s; IME gia cố, không tái hiện; bỏ blank đầu). Còn: gateway patch nên đưa vào apps/mobile/rust/tests/common; relay keepalive chưa thử thật.
- [~] 20:12 Giao 3 lượt: core-vm WP-02.8 + 02.10; term-core WP-03.x kế tiếp; Win lượt 8 (PaneInput hub, agent qua hub, HostUi badge/tray..., SPEC-08b P8+). Đang chạy thêm WP-06.0.
- [x] 20:25 WP-03.5 commit 98fde8fd (term-core marks/bookmarks/history, 127 test). Chờ nối TermHub. [~] Giao sửa term-proto OSC 633 khớp TS (4 chỗ).
- [x] 20:29 term-proto OSC parse khớp TS, commit 519b1812.
- [x] 20:29 WP-02.8 (partial) + 02.10 commit d6d26ce9 (collate ICU, groups/header/attention, usage/pricing/recap/timeline; golden 64 case 0 skip). [~] Giao phần còn lại 02.8 (inbox, inbox_answer, status). Việc host-core chờ WP-06.0: Pump gọi HeaderSlice::derive, usage vào MonitorState, nối TermHub marks (WP-03.5), API win (config_from, paneId...), Cargo.lock apps/shell.
- [x] 20:35 Win lượt 8 commit e7f9e6ab (271 test; PaneInput + agent qua hub, HostUi badge/tray/flash, P8 clash). Yêu cầu host-core thêm: pid->terminal.id, send_keys qua façade, click-menu qua façade, pick_core_bin mới nhất.
- [x] 20:44 WP-02.8 xong commit c897eddd (inbox/inbox_answer/status, core-vm 80 test, golden 159+26).
- [x] 21:13 Commit b150209c core-vm WP-02.15 + 02.9 + 02.11 part 1 (golden 480+26). Quyết định: core-vm::text giữ tạm, dời ui-base sau.
- [x] 21:15 Win lượt 9 commit 434ded2d (383 test; SPEC-08b P8 phần lớn, P9-P11 gần đủ). Thiếu P8 AGT/OVL/LIM..., APK G14/G16, disk dọn dẹp.
- [x] 21:30 WP-06.0 commit ecfcbba6 (mac chạy lõi thật qua FFI, 216 test xcode, host-core 929, ffi-swift 5). Shell Cargo.lock cập nhật, shell 52/0.
- [~] 21:31 Giao: host-core nối VM (header/usage/rail/inbox/marks + API win + FFI DTO) và Mac lượt 7 (gap lượt 6, MacUi thông báo/tray/badge, SPEC-08b P8-P11). Đang chạy thêm: Win lượt 10, WP-02.11 phần còn lại.
- [x] 21:45 WP-02.11 xong commit 10e61d0c (golden 267). _meta.md dòng mới để commit sau (đang có agent khác sửa).
- [x] 21:51 Handoff mới: .planning/HANDOFF-2026-12-15-2151.md (4 agent đang chạy: nối lõi, mac lượt 7, win lượt 10, core-vm git).
- [x] 21:57 Win lượt 10 commit 25f13c0a (430 test). Lưu ý: win build cần host-core TermEvent::Resized/Marks chưa commit (agent nối lõi).
- [x] 21:57 Mac lượt 7 commit 185c7f0d (346 test xcode, build với ORRERY_CORE_PREBUILT=1 vì host-core đang sửa dở). Kênh ở app thật còn tắt tới khi FFI có ipc_dispatch.
- [x] 22:00 PUSH theo lệnh chủ nhân: dfccfc6e..185c7f0d (42 commit). Còn chạy, chưa commit: agent nối lõi (host-core/ffi-swift, mac+win đã commit phụ thuộc phần này) + agent core-vm Git. Xem HANDOFF-2026-12-15-2151 mục 1/3.
- [x] 22:06 WP-HC-WIRE commit 9b6f5f1f (1203 test, shell 52). VIỆC ĐẦU PHIÊN SAU: mac + win đổi theo API mới (VmFrame/FrameSink, VmHandle::new(TermBoard), TermEvent Ready cols/rows, Resized, Marks; mac chạy lại scripts/mac-core.mjs) theo WP-HC-WIRE-report.md mục API; win: cargo update -p ureq --precise 3.5.1. Agent core-vm Git đã được bảo dừng: file dở ở core-vm + apps/web/src/golden (git*.ts typecheck đỏ, js_re.rs 2 clippy).
- [ ] 22:06 core-vm Git (WP-08.P7.1 + P7.2) DỪNG theo chủ nhân, CHƯA commit: file ở core-vm/src/{js_re.rs,git_view/,git_refs/,merge.rs,pr.rs,diff/text_diff.rs}, tests/golden_fns/{git_view,git_refs,git_more}.rs, apps/web/src/golden/{targets,git,gitLog,gitLogServer}*.ts. Chưa chạy full test/clippy/golden --check/vue-tsc (typecheck đỏ ở git*.ts, js_re.rs 2 clippy). Report WP-08.P7.1/P7.2-report.md. P7.3 + 02.22 chưa làm. Thiếu .code_index/core-vm-git.md.
- [x] 22:30 Handoff mới: .planning/HANDOFF-2026-12-15-2230.md. Push theo lệnh chủ nhân. Còn dở chưa commit: core-vm Git (WP-08.P7.1/P7.2).
- [x] 00:25 2026-12-16 core-vm Git WP-08.P7.1/P7.2 sửa xong (typecheck, clippy js_re, golden 731+40 ok, core-vm+layer-rules 117/0), commit + push theo lệnh chủ nhân. Còn: P7.3, WP-02.22; mac + win sửa theo API WP-HC-WIRE (handoff 2230 mục 3).
- [~] 00:46 2026-12-16 Giao 2 agent (sonnet): win + mac sửa theo API WP-HC-WIRE (handoff 2230 mục 3.1). Report sẽ ở .planning/native-ui/wp/{WIN,MAC}-HC-WIRE-report.md.
- [x] 01:02 2026-12-16 MAC-HC-WIRE + WIN-HC-WIRE xong 2 lượt: mac 3b35520d, 5a10ffff (build+test xanh); win fead39b5 + commit lượt 2 (447 test, clippy sạch). Còn: view rail/inbox/usage 2 app chưa đọc dữ liệu host; core thiếu DTO agents/activity/limits/spans (mac vẫn monitorAttach); host-core chưa nhận lookup HOME/CLAUDE_CONFIG_DIR/CCM_CODEX; chưa chạy app debug với core thật. Push theo lệnh chủ nhân.
- [~] 02:07 2026-12-16 Đợt A xong (71d2904c, 28c6c06c, 82c77755). Đợt B chạy: MAC-VIEWS, CORE-LOOKUP (+win snapshot), WP-08.P10.1. B2: WP-10.1 mac. Plan .planning/PLAN-native-continue-1216.md
- [x] 02:26 2026-12-16 Đợt B: CORE-LOOKUP 100d21a5, MAC-VIEWS 40904940, WIN-LINT 4ddbfa25, WP-10.1 mac Rust 937c588a. Đang chạy: WP-08.P10.1, WP-10.1 mac Swift, WP-10.1 win bước 2. Handoff .planning/HANDOFF-2026-12-16-0330.md
- [x] 02:32 2026-12-16 Đợt B xong: + b93069df WP-08.P10.1, 0bb0a07e WP-10.1 mac Swift, win bước 2. Push theo lệnh chủ nhân. Treo: host-core is_link chỉ nhận agent-monitor:// (orrery:// từ bản 2 bị lọc), publish cần HostCore (Fixture/DevCore win NotResponding), tray Quit win chưa qua confirm_quit. Đợt C đang chạy: WP-08.P8.1 + P4.16.
- [x] 07:00 2026-12-16 Đợt C: commit 01.14, 01.15a, 02.18, 02.19, P8.1, P9.1, 04.11 + win, Compose B8..G1 (1516 test). Handoff .planning/HANDOFF-2026-12-16-0700.md
- [x] 2026-12-16 chiều: commit 01.15b, 01.19, TOAST-WIRE, 01.16, 01.18, HC-GAPS 1-2, 02.3, P8.2, 02.20, P4.17, P4.20, P7.17, 02.22 (đã có), P11.1, 02.12, P7.3; Compose C3..G5, F2, D1-D4, E3, F3, F4, H3 (1707 test). Đang chạy: core-vm P5.4 -> 02.20 treo -> 09.2. Treo: compact (ngoại lệ 1, cần port useCompact vào core-vm), ffi FrameDto tree/status_bar, mac chờ chủ nhân chốt tên command.

## 2026-12-16 (phiên sau handoff 0700)
- Chủ nhân chọn (b): WP-06.S7, 03.S3 (win+mac), 05.1, 09.8a đổi done phần agent; QA tay theo dõi `docs/qa/native/gates/G0-manual-pending.md`.
- `scripts/wp-next.mjs`: `skip` tính là đóng (`isClosed`), +1 test (13/13). Phase mở: mac P2, win P3.
- Giao: WP-04.7 (sonnet, ui-base/host-core/ffi-swift/apps/mac), WP-05.3 (sonnet, apps/win). Commit bị chặn trong phiên: chờ chủ nhân cho phép.
- Commit: c70c42d0 (đóng 4 WP P0, wp-next skip), f3d7cb3b WP-05.3 (done, chủ nhân ok), ac288dfb WP-04.7 (review, chờ G3 tray/menu 2 locale).
- Đang chạy: WP-05.5 (apps/win), WP-06.1 (apps/mac), WP-02.16 (core-vm + ffi-swift). Chờ: 05.4, 05.10 (sau 05.5); 06.2, 03.9 (sau 06.1 + 02.16); 04.3, 04.4, 10.4 chạm cả 2 app.
- Chiều 16/12: chủ nhân giao main tự nghiệm thu. Done + commit: 05.4, 10.4 (chung + mac), 03.9 (Rust), FFI-SHELL, 06.2, 05.6. Cổng tay: `docs/qa/native/gates/G3-manual-pending.md`. Đang chạy 06.7, 10.4 win. Handoff `HANDOFF-2026-12-16-1800.md`.
- Tối 16/12: done + commit 06.7, 10.4 win, 06.3, 06.5, 05.8, 06.8 + R1A-32 mac, FFI-TRAY, 05.7 + R1A-32 win, 06.9, 05.10, 04.3, 04.4. Không còn agent chạy.
- [~] 10:14 2026-12-16 Đợt mới (4 agent sonnet): 06.4+06.10 (apps/mac), 04.8 (apps/win), 10.9 phần Rust host-core, 04.5 phần chung core-vm::motion. Report ở .planning/native-ui/wp/{WP-06.4-06.10,WP-04.8,WP-10.9,WP-04.5}-report.md.
- [~] 10:25 2026-12-16 Commit 12864d99 WP-10.9 Rust, c897f7f8 WP-04.5 phần chung (vẫn doing), f458929a WP-06.4+06.10. 5 snapshot mac lệch do font 04.4 (G3). Đang chạy: 04.8 win, 04.10 mac.
- [~] 10:26 2026-12-16 Chủ nhân: chạy tiếp liên tục. Giao FFI-GAPS (ffi-swift + host-core: OrreryError::Api, set_look_bounds, CancelToken, export motion/sky). Đang chạy: 04.8 win, 04.10 mac, FFI-GAPS.
- [~] 10:30 2026-12-16 Commit 34795946 WP-04.8 (13/15 widget). Giao WP-04.9 (gồm TabStrip + Command). Đang chạy: 04.9 win, 04.10 mac, FFI-GAPS.
- [x] 10:33 2026-12-16 FFI-GAPS xong (OrreryError::Api, set_look_bounds, ipc_dispatch_cancel, export motion/sky). Swift chưa nối, binding chưa sinh lại: chờ 04.10 xong rồi mac-core.mjs + gói MAC-FFI-WIRE.
- [~] 10:34 2026-12-16 Commit 4798e794 FFI-GAPS. Giao WP-10.5 + 10.7 (1 agent, dist-native.mjs). Đang chạy: 04.9 win, 04.10 mac, packaging.
- [~] 10:37 2026-12-16 Commit ef35a1e9 WP-04.10 (9 snapshot mới chờ duyệt). Giao MAC-FFI-WIRE + 04.5 mac. Đang chạy: 04.9 win, packaging 10.5+10.7, MAC-FFI-WIRE.
- [~] 10:41 2026-12-16 Commit 15a0f6cb re-record 5 snapshot (chủ nhân duyệt), efeb9497 WP-10.5+10.7. Đang chạy: 04.9 win, MAC-FFI-WIRE+04.5 mac, 10.10 CI, 10.6+10.8 Rust.
- [~] 10:46 2026-12-16 Commit f5f5c80c WP-10.10 (main sửa minOs win 10.0.17763). Giao WP-04.14 phần chung. Đang chạy: 04.9 win, MAC-FFI-WIRE+04.5 mac, 10.6+10.8 Rust, 04.14 chung.
- [~] 10:51 2026-12-16 Commit 442a57fc MAC-FFI-WIRE + 04.5 mac. Giao WP-06.11. Đang chạy: 04.9 win, 10.6+10.8 Rust, 04.14 chung, 06.11 mac.
- [~] 11:01 2026-12-16 Commit fc3ae5bb 04.14 chung, ab6c6042 tách motion tests + tooltip lint. 04.9 xong chờ commit cùng lock (blake2 của updater). Review opus updater: 3 mục trung bình (replay bản cũ do chữ ký không gắn tên file, URL tải quá rộng, rollback) + 7 thấp, đã giao lại agent updater sửa. Giao WIN-04.5-04.14 (apps/win). Đang chạy: updater sửa review, 06.11 mac, win motion+shape.
- [x] 11:13 2026-12-16 Commit 646107a5 WP-06.11, 910d3c49 WP-04.9 + win 04.5/04.14 (04.5 done, 04.14 chờ nửa mac). Đang chạy: updater sửa review, MAC-SHAPE-KITGEOM, WP-09.4 win.
- [~] 11:16 2026-12-16 Commit 0a0b1cde updater Rust 10.6+10.8 (sau review opus, main thêm updaterKeyEnv trong dist-native). Giao 04.13 core-syntax + 04.16 chung. Đang chạy: MAC-SHAPE-KITGEOM, 09.4 win, 04.13+04.16 chung.
- [~] 11:18 2026-12-16 Commit dab7d04c mac shape + zoom chung + QR/MD/Chart (04.14 done; lệch bo góc theme next win 18/12 vs mac 12/8 chờ chủ nhân). Giao 10.8 UI mac. Đang chạy: 09.4 win, 04.13+04.16 chung, 10.8 UI mac.
- [~] 11:28 2026-12-16 Commit cdd84485 bo góc theme next giữ 12/8 (chủ nhân chọn #2), 90069de2 WP-10.8 UI mac (10.8 done). Giao 09.5. Đang chạy: 09.4 win, 04.13+04.16 chung, 09.5 mac.
- [~] 11:32 2026-12-16 Commit 10e50a4b 04.13+04.16 chung, a1c6c688 09.4. Đang chạy: 09.5 mac, 04.15 chung, win 10.6 UI + 04.16 win. Handoff .planning/HANDOFF-2026-12-16-1132.md
- [x] 11:37 2026-12-16 Commit ad51cd22 04.15 chung. Còn chạy: 09.5 mac, win 10.6 UI + 04.16.
- [x] 11:43 2026-12-16 Commit 59dd7daf 10.6 UI win (done) + 04.16 win. Còn chạy: 09.5 mac.
- [x] 12:22 2026-12-16 Commit f113330f WP-09.5, 01f4fa72 sửa layer-rules (11/11). QA --no-e2e: 4/6; native-arch-check 39 vi phạm cũ (trước 42, không thêm mới), swift test chạy lại trực tiếp xanh 0 failure. Không còn agent chạy.
- [~] 12:24 2026-12-16 Phiên mới sau handoff 1132. Chế độ manager 3 gói (sonnet): MAC 04.16+04.15 (ffi-swift+apps/mac), WIN 04.15+04.13 (apps/win), core-syntax thêm ngôn ngữ + golden shiki. Report .planning/native-ui/wp/{MAC-04.15-04.16,WIN-04.15-04.13,WP-04.13-syntax-more}-report.md
- [~] 14:10 2026-12-16 WIN 04.15 (done nửa win) + 04.13 win (code view + minimap; editor chưa) xong, test + clippy xanh; commit bị chặn, chờ chủ nhân cho phép. Lưu ý: apps/win/Cargo.lock cần cập nhật lại sau khi gói core-syntax thêm grammar.
- [~] 14:14 2026-12-16 core-syntax +15 ngôn ngữ (tổng 32), golden shiki 32 fixture; khớp strict 0.165-0.848, không ngôn ngữ nào đạt 85% do chính sách map (Type/Punct/json key), sàn hồi quy FLOORS; chờ chủ nhân chọn bám shiki hay giữ map. Bỏ dockerfile/groovy/vue/astro/svelte. apps/win/Cargo.lock cập nhật theo grammar mới. Chưa commit (chờ cho phép).
- [~] 14:19 2026-12-16 MAC 04.16 (Feedback.swift, KitTimer, lint 0) + 04.15 mac (ffi theme_chrome/theme_pane, Elevation/PaneChrome/PaneKit) xong, swift test 0 failure; 6 snapshot PaneChrome chờ duyệt; Panel chưa đổi sang chrome (lệch snapshot cũ, chờ chủ nhân). Chưa commit (chờ cho phép).
- [~] 14:49 2026-12-16 Commit aeefc459 core-syntax (giữ map cũ, DECISIONS), 08d80e72 win 04.15+04.13, bc1ebb15 mac 04.16+04.15. Giao 2 gói sonnet: MAC-04.13 (ffi syntax_spans + SyntaxHighlighter + code view/minimap/editor mac), WIN-04.13 editor (code_editor.rs + minimap vào Files). Report MAC-04.13-report.md, WIN-04.13-editor-report.md.
- [~] 15:01 2026-12-16 WIN-04.13 editor xong (CodeEditor, undo gom nhóm, IME, minimap vào Files; S7 debug: mở 20k dòng 23 ms, gõ worst 5 ms), test + clippy xanh; commit chờ chủ nhân cho phép. MAC-04.13 đang chạy.
- [x] 15:09 2026-12-16 Commit bed66f43 WIN-04.13 editor. MAC-04.13 xong (ffi syntax_spans + SyntaxHighlighter UTF-16, CodeSyntax, CodeView, Minimap, Files viewer mac; editor NSTextView chưa làm, S7 mac chưa đo), 4 snapshot CodeView chờ duyệt.
- [x] 15:58 2026-12-16 Commit 1761d475 fix pill Capsule (chủ nhân ok, bug_pool 3dece3f1). MAC-04.13 editor (TextKit 1 theo chủ nhân, undo gom nhóm, highlight tăng dần, minimap ẩn khi ngắn); S7 debug: mở 121 ms, gõ ~39 ms (FFI debug ~32 ms), chưa đo release; 4 snapshot editor chờ duyệt. QA --no-e2e 3/4 (arch 39 cũ).
- [~] 16:18 2026-12-16 E2E-IDS (lint-test-ids, 0 lỗi / 103 cảnh báo, parity 31%) + WIN-09.7 hạ tầng snapshot L4 (scenes.json chung, shots.mjs list/record/check, cổng pixel 0.3% + ui-compare 97; chưa baseline, chờ build QA win) xong; commit chờ cho phép. MAC 06.12 + update push đang chạy.
- [x] 16:32 2026-12-16 Commit 75bfde82 E2E-IDS + đóng 04.13/04.15/04.16; WIN-09.7 hạ tầng snapshot (chờ build QA win để record); MAC-06.12 KitTable/KitOutline/KitBigList (ngưỡng 2000, 12 snapshot chờ duyệt) + ffi đẩy ccm:update-event (UpdateModel bỏ poll).
