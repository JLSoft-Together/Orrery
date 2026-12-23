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

## Lưu trữ
| File | Nội dung |
|---|---|
| `progress/PROGRESS-2026-12-15-native.md` | Nhật ký v110..v120 + phiên 15/12 và sáng 16/12 (tới handoff 0700) |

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
- [x] 16:34 2026-12-16 Ảnh KitTable chủ nhân ok. Handoff mới: .planning/HANDOFF-2026-12-16-1634.md (handoff cũ sang archive/, PROGRESS cũ sang progress/PROGRESS-2026-12-15-native.md).
- [~] 2026-12-16 Phiên sau handoff 1634. WP-06.12 đổi done + ghi ngưỡng 2000 và số đo vào SPEC-06 mục 6.2 (chưa commit). Chế độ manager 3 gói sonnet: MAC-IDS-EVENTTAP (kitID 8 loại + tap ccm:run-event/disk), WP-09.14 (check-no-bridge + layer-rules e2e), WIN-P10.3 (khung Settings nửa win). Report .planning/native-ui/wp/{MAC-IDS-EVENTTAP,WP-09.14,WIN-P10.3}-report.md
- [~] 2026-12-16 Xong + main soát (chưa commit): WP-09.14 (check-no-bridge 6/6, layer-rules e2e; thiếu guard compile_error ở apps/win + ffi-swift), WIN-P10.3 (cargo test apps/win xanh, clippy sạch; NATIVE_ROUTES tạm, chưa scenario settings-*), MAC-IDS-EVENTTAP (parity 16/51 lên 30/51, warning 106 xuống 78; tap thêm ccm:run-event, ccm:diskmap-progress/done; swift test 0 fail). Đang chạy: E2E-GUARD (build.rs guard 2 crate, bỏ GUARD_PENDING).
- [x] 2026-12-16 Commit 197f87a7 (đóng 06.12 + SPEC-06 6.2), 42b72e31 WIN-P10.3, 3ae4c290 MAC kitID + tap run/disk, 27c60848 WP-09.14 + guard compile_error apps/win + ffi-swift. Đợt mới 3 gói sonnet: MAC-P10.3 (apps/mac, sửa alias github về integrations), WIN-P8.4 Palette (apps/win), WP-09.18 (checklist feedback + lint vào qa-fast).
- [~] 2026-12-16 Xong + main soát, chưa commit (classifier chặn, chờ chủ nhân cho phép): WP-09.18 (lint-feedback 11/11, checklist 22 dòng), MAC-P10.3 (swift test 0 fail, alias github về integrations), WIN-P8.4 Palette (cargo test 859 pass, clippy sạch). wp-status đã ghi. Không còn agent chạy.
- [~] 2026-12-16 Commit d5f5c6ed WP-09.18, 5c93edce MAC-P10.3, cf7d050b WIN-P8.4. Đợt mới 3 gói sonnet: MAC-P8.4 Palette (apps/mac, FeaturePalette mới), WIN-P10.4 pages general/workspace/notify/reminders/about (apps/win), WP-09.11 bảng chuyển E2E + smoke + scenario settings/palette (scripts, e2e-native).
- [~] 2026-12-16 Commit 93b6112c WP-09.11 phần 1, 1d2434b4 MAC-P8.4 Palette, d8eb346e WIN-P10.4. Đang chạy: WP-09.11 phần 2 (mcp matrix, fixture phone/telegram, qa-remote selftest), MAC-PALETTE-FFI (ffi-swift export search core-vm), WIN-GAPS-1216 (list_row test id, search 190 mục core-vm, palette bucket + 52 px + nút xoá). Chờ chủ nhân: tên kind test id segment vs segmented.
- [~] 2026-12-16 Commit 7f2126e0 WP-09.11 phần 2, 0c0ffafa WIN-GAPS-1216 (kit.segmented theo chủ nhân), 1938b2bd E2E-OPS (+ SPEC-09 4.2), 8ba83fcf MAC-PALETTE-FFI. Đợt mới 3 gói sonnet: WIN-E2E-OPS (apps/win + hook host-core e2e cho seed telegram/phone), MAC-E2E-OPS (ffi-swift + apps/mac, không seed telegram/phone), WP-02.21 Model P6 Files (core-vm).
- [x] 2026-12-16 17:48 Commit c8c8befb WP-02.21 phần 1, 99db94a8 WP-06.13 mac, a938e880 MAC-E2E-OPS, 63101141 WIN-E2E-OPS. Không còn agent. Handoff mới: .planning/HANDOFF-2026-12-16-1748.md

## Phiên 2026-12-16 (sau HANDOFF-1748), chủ nhân chốt: làm mac trước, win + compose android để sau làm trên máy Windows
- [~] Giao 2 gói sonnet: MAC-P10.4 (Settings pages nửa mac, apps/mac + ffi-swift), WP-02.21 phần 2 (core-vm Files). Report .planning/native-ui/wp/{MAC-P10.4,WP-02.21}-report.md
- [x] Main sửa spec: PHD-013 trùng (SPEC-08a dòng 948, nhãn "thiếu MCP") đổi thành PHD-015, cập nhật DECISIONS, WP-08.P5.6-report, .code_index/core-vm-workspace-p56.md, bỏ dup-id khỏi scripts/parity-ids-check.allow; parity-ids-check 0 lỗi. Chưa commit.
- [x] wp-next thêm `--no-lag`; wp-status đánh skip 12 WP webview (07.2-07.10, 07.12, 07.13, 06.14); DECISIONS ghi "mac trước, max 6 agent".
- [~] Chế độ manager 6 gói (sonnet): MAC-P10.4, WP-02.21 p2 (core-vm), MAC-P4.10-11 board, MAC-P4.12-13 rail + chrome, MAC-P4.14 Inbox/toast, MAC-P7.5 DiffView (+P7.7 nếu kịp). Report .planning/native-ui/wp/<tên>-report.md. Hàng đợi sau: P5.12 canvas, 03.10M-a SwiftTerm, P10.5, P10.13, P11.8, P11.9, P9.8, P8.15, 04.12, 09.7@mac, 10.11@mac.
- [x] MAC-P10.4 về: swift test 0 fail, 13 test pref; không comment; wp-status mac done. Nợ win: shellDoneSeconds dùng seconds_label (ms) hiện "0.0 s".
- [ ] MAC-P10.5-13 (Appearance + Update/Tips/Shortcuts/menu bar) chưa giao: hook resource-guard chặn (CPU 95%), giao khi 1 agent khác về.
- [x] MAC-P4.10-11 về: partial (còn MON-005/006/016/021/024/026/027), swift test 0 fail, BoardCardInfoTests 10. Gói nợ sau: MAC-P4.10-11b.
- [x] WP-02.21 p2 về: partial, cargo test core-vm 43 binary ok, clippy sạch. Treo: minimap/session/find cần tách từ .vue, YAML cần crate (hỏi chủ nhân).
- [~] Giao MAC-P10.5-13 (Appearance + Update/Tips/Shortcuts/menu bar), MAC-P5.12 canvas, MAC-03.10M-a SwiftTerm. Đang chạy 6: rail P4.12-13, Inbox P4.14, DiffView P7.5, P10.5-13, P5.12, 03.10M-a.
- [x] Chủ nhân chốt: không thêm crate YAML cho parse_json_tree (DECISIONS).
- [x] Commit 490d3408 WP-02.21 p2, ccaab9a0 MAC-P10.4, 65158a21 MAC-P4.10-11 (RootView chỉ stage hunk stale), commit planning (wp-next --no-lag, skip webview, PHD-015).
- [~] MAC-P4.14 về (Inbox J/K/Enter/E/S, Esc đóng toast, snooze card): InboxSelectionTests chưa xác nhận xanh, build chung đang vỡ ở FeatureTerminalTests/PaneFeedTests.swift:182 (agent SwiftTerm). Giữ chưa commit tới khi swift test --filter FeatureInboxTests xanh. Nhiều agent cùng apps/mac làm build vỡ chéo + CodeSign tranh chấp: không giao thêm gói mac tới khi số gói mac đang chạy ≤ 3.
- [~] MAC-P7.5+P7.7 về (DiffView inline, SplitDiff, HunkPopup, ChangeRuler; ffi git_diff/git_diff_split). Main soát snapshot dark: hàng đổi cao gấp đôi, số dòng lệch, mark word-diff lấn gutter, ";" mark sai; trả lại agent sửa. Chưa commit.
- [x] Commit 38945f5f MAC-P4.12-13 rail + chrome (partial; lib.rs + RootView chỉ stage phần rail). Đang chạy: P10.5-13, P5.12, 03.10M-a, sửa diff. Inbox chờ build xanh.
- [x] Commit c9b91db0 03.10M-a SwiftTerm (done), ba5b6e6c P4.14 Inbox (partial, test 5+2 xanh; KeyMonitor + RootView chỉ stage phần inbox). Full swift test lần agent terminal chạy: 118 test, 3 fail ở FocusA11yTests.testWrapIndexMatchesCoreRules + MenuShortcutsTests.testRebind (vùng agent P10.13 đang sửa).
- [x] Commit 316ab4eb MAC-P5.12 canvas (partial). Đang chạy: P10.5-13, sửa diff.
- [~] Giao MAC-03.10M-b (terminal input + overlay). Đang chạy 3: P10.5-13, sửa diff, 03.10M-b.
- [x] Commit b872766d MAC-P10.5-13 (partial; lib.rs chỉ stage appearance/shortcuts/update). Đang chạy: sửa diff, 03.10M-b.
- [~] Giao MAC-P11.8-9 (Usage + History/Recap). Đang chạy 3: sửa diff, 03.10M-b, P11.8-9. ZzDbgTests.swift trong OrreryBridgeTests là file debug của agent khác, không commit.
- [x] Commit 4615fe18 MAC-03.10M-b terminal input (partial). Đang chạy: sửa diff, P11.8-9.
- [~] Giao MAC-WIRE (nối terminal callbacks + KeyMonitor Cmd+F/Up/Down + HotBytes.shutdown, Tips toast, dialog overlay, INB-010). Đang chạy 3: sửa diff, P11.8-9, MAC-WIRE.
- [x] Commit 733c8a12 MAC-P7.5 (done) + P7.7 (partial) sau khi agent sửa 3 lỗi snapshot; main soát ảnh dark ok, cargo git_diff 5 xanh. Chưa push. Đang chạy: P11.8-9, MAC-WIRE.
- [~] Giao MAC-P7.12 Log. Đang chạy 3: P11.8-9, MAC-WIRE, P7.12.
- [x] Commit 7b9928c3 P11.8-9 usage/history (partial), d9758e7c MAC-WIRE, 1d6e5243 fix ThemeStore random launch. Chưa push (4 commit). Đang chạy: P7.12 Log. Nợ: host-core/tap cho history (heatmap/timeline/toolstats), ffi ws_wake.
- [~] Giao HOST-HISTORY-WAKE (tap heatmap/timeline/toolstats + EntityParts history, ffi ws_wake) + MAC-P9.8 Devices. Đang chạy 3: P7.12, HOST-HISTORY-WAKE, P9.8.
- [~] MAC-P9.8 Devices về nhưng Swift chưa compile lần nào (build vỡ ở GitLogCore.swift:60 của agent Log); cargo devices_ffi 2 xanh. Chưa commit, chờ build xanh rồi chạy FeatureRunTests.
- [x] Commit 2d724623 MAC-P7.12 Log (partial, chưa gắn Router). Devices trả lại agent sửa DevicesConnect.swift:57.
- [x] Commit de65e5a6 HOST-HISTORY-WAKE (history in-process qua EntityParts, ws_wake; mac chưa ghi ccm.workspace.panes nên wake trả []; AppModel.swift 301 dòng), 09bf9755 MAC-P9.8 Devices (FeatureRunTests 63 xanh). Chưa push.
- [~] Giao 3 gói: MAC-WIRE-LOG (Log vào Router + ghi ccm.workspace.panes cho ws_wake), MAC-P8.15 Jump palette, MAC-P4.10-11b board nốt MON-*.
- [x] Commit e4814ce9 MAC-P8.15 Jump (done). Localizable.xcstrings bị format lại nhiều dòng (+1358/-230), nội dung chỉ +4 key. Đang chạy: WIRE-LOG, P4.10-11b.
- [~] Giao MAC-09.7 snapshot scenes mac. Đang chạy 3: WIRE-LOG, P4.10-11b, 09.7.
- [x] Commit 86e1cb6d MAC-09.7 scene snapshots (partial, 66 baseline chờ duyệt).
- [x] Handoff mới: .planning/HANDOFF-2026-12-17-mac.md (cũ sang archive/).
- [x] Chủ nhân duyệt 66 baseline scene mac + git.diff.inline + git.log.
- [x] Commit 6c318967 MAC-P4.10-11b (P4.10/11 done), b907ce49 MAC-WIRE-LOG (Log trong app, mac ghi ccm.workspace.panes; wake vẫn [] vì mac chưa có pane parked thật). Không còn agent chạy.

## Phiên 2026-12-17 (sau HANDOFF-2026-12-17-mac)
- [x] AppModel.swift đã 300 dòng (ToolModelCache), bỏ việc 3 handoff.
- [~] Chế độ manager 3 gói sonnet: MAC-P5.12b (canvas nốt CAN-008/009/010, DRP-010/011, LAY-006, Alt+mũi tên), MAC-P7.7b-P7.9 (F7, comment Split, toggle options, ChangesPane), MAC-WIRE-2 (onWake/setParked/onOpenFile/onHistory, pane parked thật cho ws_wake, Resume History). Report .planning/native-ui/wp/<tên>-report.md.
- [x] Commit ab380a89 MAC-P7.7b-P7.9 (P7.7 + P7.9 done code, còn QA tay / snapshot). xcstrings commit cả file nên có sẵn key ws.* / cmd.* của gói canvas đang chạy.
- [~] MAC-WIRE-2 về: pane deferred báo parked thật (ws_wake có key), Resume History, cursor tay link, Cmd+V ảnh; onHistory chờ P5.14. Đã stage, commit chờ chủ nhân cho phép. Giao thêm MAC-04.12 a11y Kit. Đang chạy: P5.12b canvas (1 test SplitHintTests fail), 04.12.
- [~] MAC-P5.12b về (P5.12 done: fold, zoom, dim, drop ngoài, SplitHint, LAY-006, Cmd+Opt+mũi tên; FeatureWorkspaceTests 78, ffi 95). Chưa stage, chờ commit WIRE-2 trước (commit bị chặn, chờ chủ nhân cho phép).
- [~] MAC-04.12 về: nhãn VoiceOver 17 file Kit + A11y.swift, fix StatusIcon mất nhãn, checklist qa/a11y.md, E2E a11y-keyboard-only (chưa chạy app thật), A11yKitTests 17 xanh. Đủ bộ có 1 fail PaneCommandsTests:65 (gói canvas), trả agent canvas kiểm. Chờ chủ nhân: VoiceOver tay + ký G3 C11.
- [x] Commit 4c80cb81 MAC-WIRE-2, f4a222af MAC-P5.12b canvas (PaneCommandsTests sửa lỗi UserDefaults chập chờn), commit MAC-04.12 a11y + SPEC-09 thêm E:a11y-keyboard-only (e2e-coverage 0 lỗi). Không còn agent chạy.
- [x] 2026-12-17 02:10 Push 20 commit (4615fe18..1b8c7f7e). Handoff mới: .planning/HANDOFF-2026-12-17-0210-mac.md (cũ sang archive/).
- [x] 2026-12-17 02:14 Chủ nhân chuyển sang máy Windows (win GPUI + Compose). Handoff win: .planning/HANDOFF-2026-12-17-0214-win-compose.md (handoff mac giữ nguyên cho lần quay lại mac).

## Phiên 2026-12-17 win (sau HANDOFF-0214-win)
- Commit: từng gói; chủ nhân cho push lúc 06:30 17/12 (hẹn cron). Build debug / test / E2E được (agentBuild). Máy thật: A33 RFCTB05YJWJ (chủ nhân cho dùng), chỉ app .dev.
- [x] git pull: master = origin/master 0a6ff688. wp-next win: 9 gói sẵn sàng.
- [~] Nền: cargo test apps/win chạy nền.
- [~] MC-H1 giao sonnet (brief .planning/mobile-compose/WP-H1.md): gradle unit + Roborazzi trên Windows, checklist mục 6 trên A33.
- [x] Fix nền: tree-sitter-scss 1.0.0 build.rs truyền `-Wno-unused-parameter` cho cl.exe (D8021) làm vỡ build win + core trên Windows. Vendor `apps/core/vendor/tree-sitter-scss` (flag_if_supported) + `[patch.crates-io]` ở apps/core và apps/win, lock cập nhật. Chưa commit (chờ test xanh).
- [~] WIN-P7.4 DiffView inline + WIN-P4.7 rail giao sonnet (brief .planning/native-ui/wp/WIN-P7.4.md, WIN-P4.7.md).
- 02:30 chủ nhân đi ngủ, cho tự quyết hết; commit từng gói, push 06:30.
- [x] Nền win: 674 pass / 3 fail (test giả định đường dẫn Unix: core_env, git_write, git_process), core: host-core test sai path `crate::shell_init`, ffi-swift frame_stream dùng getrusage. Sửa cả 5, commit 91bf73e4 (cùng vendor scss). Clippy component cài cho 1.100.1. Còn 2 test win đỏ có sẵn: ui_round3 file_link (path `\`), window_frame startup_options (bounds Maximized không phục hồi).
- [x] MC-H1 commit 895fe01d (PARTIAL: 10 ĐẠT, 5 một phần, 20 CHƯA KIỂM vì gateway giả; 1707 test Gradle, golden Roborazzi khớp trên Windows; TerminalThreadPerfTest argfile). App lock mặc định bật khớp Flutter, giữ.
- [~] MC-H2 giao sonnet (brief .planning/mobile-compose/WP-H2.md).
- [x] WP-08.P4.7 rail commit 3bb05671 (PARTIAL, review sonnet 0 HIGH / 5 MED đã sửa vòng 1; chờ P5; CHƯA NHÌN).
- [~] WP-08.P7.4 DiffView: review 1 HIGH (fold gập lại khi reload) + 4 MED, agent đang sửa vòng 1.
- [~] WP-08.P4.9 inbox/toast giao sonnet. i18n win thêm file p4/p5 nạp sẵn (main sửa: ui/i18n.rs).
- [x] WP-08.P7.4 DiffView commit 4a3791eb (PARTIAL, vòng 1 sửa HIGH fold + 4 MED; ffi-swift gọi core-vm inline_model; CHƯA NHÌN).
- [~] WP-08.P4.9 inbox: review 7 MED (ô trả lời không IME, Esc dismiss toast chờ trả lời...), vòng 1 đã sửa, chờ test đủ.
- [~] WP-08.P5.10 launch: PARTIAL (LCH template / recent / account thiếu), review 2 MED, đang sửa vòng 1.
- [~] WIN-tests-1217 (20 test core đỏ trên Windows + 2 win + qa-fast gradlew) giao sonnet.
- [!] 03:20 ổ F hết chỗ (0 byte) làm build lỗi: agent inbox xoá apps/win/target/debug/incremental (15 GB), main xoá apps/shell/target/debug (52 GB cache Tauri shell, tái tạo được). F còn 86.8 GB. apps/core/target/debug 92 GB, dọn sau khi test-fix xong.
- [x] WP-08.P4.9 inbox commit 8c24119b, WP-08.P5.10 launch commit 26232483 (cả 2 PARTIAL, review vòng 1 xong; win full 936 pass / 2 fail có sẵn, clippy sạch). (main sửa: tách hunk root.rs theo gói bằng hash-object.)
- [x] MC-H2 commit 588ef6e9 (PARTIAL: baseline profile 36k dòng, cold start benchmarkRelease p50 615 -> 573 ms, jank < 2.1%, PSS 15 phút phẳng ~109 MB; soak 8 giờ chủ nhân bật).
- [!] SỰ CỐ MC-H2 02:55: agent cài APK `nonMinifiedRelease` (chưa có suffix) đè app thật `dev.ccm.orrery.remote` 4.1.1 trên A33 (cùng chữ ký 538c..., data còn). Đã sửa suffix `.benchmark`. Thử cài lại `apps/mobile/build/.../app-release.apk` (cùng chữ ký) bị từ chối: APK đó versionCode 1 < 40101. Dừng, chờ chủ nhân (cách trả: build Flutter 4.1.1+40101 ký cùng key 538c rồi `adb install -r`, hoặc cài bản 4.1.1 gốc nếu chủ nhân còn file).
- [x] MC-H1b commit e2cb56a5: gateway giả đầy đủ `apps/android/tool/gateway` (13 test), sửa crash mở terminal (regex ICU QuickCmd), ô commit dưới IME, route checklist; QA 8 ĐẠT / 12 CHƯA KIỂM.
- [~] MC-H1c (4 lỗi H1b + QA nốt) giao sonnet.
- [x] WIN-tests-1217 commit 5deb2601: core 4160 pass / 0 fail sau sửa (2 flaky khi chạy song song), win ui_round3 + window_frame xanh (window frame fallback bounds khi thiếu monitor), host-core e2e release guard, layer-rules bảng edge/facade, qa-fast gradlew.bat. Agent xoá apps/core/target/debug/incremental (63 GB) khi F đầy lần 2.
- [~] WP-08.P4.5 board về PARTIAL, review sonnet đang chạy.
- [~] WP-03.10W-a vẽ terminal giao opus.
- [x] WP-08.P4.5 board commit dc61d66d; WP-08.P4.6 compact / command panel / đổi tên + ghi chú / banner + khoá (machine, id) commit 71e7ad20 (review 9 MED sửa); clippy frame.rs commit c4acfeb6.
- [x] WP-03.10W-a vẽ terminal (opus) commit 430f48a7: parity 30 fixture, 60 ảnh chuẩn chờ duyệt; review 4 MED sửa; win 1016 pass, clippy sạch.
- [ ] WP-10.11@win G5 handoff: KHÔNG làm (kênh Preview / khoá ký phát hành, chờ chủ nhân).
- [~] WIN-09.7b snapshot scene win (ảnh cho các gói CHƯA NHÌN) + WIN-CLEAN-1217 (file > 400 dòng, lint-ui-strings, own-timer win) + MC-H1c đang chạy.
- [x] WP-09.7@win đợt 2 harness 24 scene commit b19756c0; 165 ảnh baseline (20 MB) để ngoài git chờ duyệt, sheet `docs/qa/native/win/1217-sheet.png`.
- [x] MC-H1c commit a938ebe6 (review 2 MED sửa: ConfirmHost toast lỗi, khoá machine + cid).
- [x] WIN-CLEAN-1217 commit d3f73718: native-arch 36 -> 2 (ffi-swift vm_dto, ui-base generated ngoài phạm vi), own-timer win 0; lint-ui-strings còn 3 lỗi mac.
- [x] Review cuối đợt (opus) `WIN-1217-final-review.md`: 1 HIGH (4 màn launch P5.10 chưa nối vào app), 6 MED (SessionRef ở inbox / rail pin / open_project / board detail, focus sau close_overlay, toast không timeout).
- [~] WIN-FIX-1217 (sonnet) sửa 12 mục review cuối đợt.

- [x] 2026-12-21 20:30 đợt 12-16 commit 3e6bea94 + c31f7a92 (chưa push); handoff mới: .planning/HANDOFF-2026-12-21-2030-mac.md
- [x] 2026-12-22 09:30 gỡ hẳn DeepSeek, win R1-R4 commit 3a393d64; handoff mới: .planning/HANDOFF-2026-12-22-0930-mac-win.md
- [x] 2026-12-22 18:56 Handoff mac mới: `.planning/HANDOFF-2026-12-22-1856-mac.md`. Dừng theo lệnh chủ nhân, 2 agent M8 + M4b đã tắt, chưa có code dở.
- [x] 2026-12-23 14:00 Handoff mac mới (viết trên máy Windows): `.planning/HANDOFF-2026-12-23-1400-mac.md`.
- [x] 2026-12-23 16:10 Sửa 3 lỗi A33 + `ws.wake` + chữ nút toast nghỉ. Test core, win, Compose xanh (trừ `ffi_swift_uses_only_facade` của mac). Bản 5.0.0 cài trên Windows và A33, đã thử thật. Chưa commit.
- [x] 2026-12-23 18:50 Phần còn thiếu win + điện thoại: tên tab giữ sau khi mở lại, chuyển pane từ điện thoại đổi trên Windows, Extensions / MCP theo project, test ổ đĩa hết flake trên CI mac. Test core + win xanh, cài 5.0.0 lên Windows + A33, đã thử thật. Chưa commit.
