# PROGRESS: đổi engine UI sang native (GPUI Windows, SwiftUI macOS)

Nhật ký chạy dần, mới nhất ở cuối. Trạng thái từng WP: `wp-status.json`. Lịch sử: tra bằng rg trong `progress/`, không đọc cả file.

## Tóm tắt hiện tại

- Handoff: `.planning/HANDOFF-2026-12-18-2330-win.md`. Nhánh `feat/push-phone-fixes`, origin/master `c689e8c1`, 10 commit chưa push.
- Mục tiêu: UI native giống hệt Orca (`SPEC-12`). OP1..OP11, FIX10A/B, FIX11A/B/C, FIX12A..D đã commit + push.
- Kế: lượt toàn bộ trên a2d1d030, lệch còn lại (numstat Changes, palette Jump, toast ghost), OP3 nợ, gói G.

## Lưu trữ

| File | Nội dung |
|---|---|
| `progress/PROGRESS-2026-12-09_16.md` | 09/12 tới trước phiên chiều 17/12: spec, G0, P0, P1, spike, WP-01, WP-02, WP-06.0 |
| `progress/PROGRESS-2026-12-17_18.md` | 17/12 chiều tới 18/12 08:00: WIN-*, OP1..OP11, REOPEN18, DATA17, FIRSTRUN19, lượt 16..21, push 07:01 |

## Phiên 2026-12-18 08:15 (sau HANDOFF-0815)

- [x] 08:15 Handoff mới: `.planning/HANDOFF-2026-12-18-0815-win.md`.

## Phiên 2026-12-18 chiều (tiếp HANDOFF-0815)

- [x] Việc lẻ: bỏ `RailEvent::Open{Inbox,Orbit,Settings}` (không nơi nào emit), nút quay lại Cài đặt dùng `Icon::ArrowLeft` (asset mới `arrow-left.svg`), `Size::SETTINGS_NAV` 200 -> 256 (Orca `w-64`).
- [x] `.code_index`: cập nhật theo report OP3, OP5..OP9, OP11A/B, DATA17, FIRSTRUN19 (mới `win-shell.md`, `win-workspace.md`, `lookup-native-win.md`); index-check 0 lỗi.
- [ ] OP10 (opus) đang chạy: brief `wp/ORCA-OP10.md`, ảnh ra `.jin/shots-op10/`.
- [x] OP10 xong: `tests/orca_parity{,_parts}.rs` 10 test, 110 ảnh neutral ở `.jin/shots-op10/`, 14 lệch trong `wp/ORCA-OP10-report.md`.
- [x] Sửa lệch nhỏ OP10: #1 ô chat hiện khoá thô (`chat.rs`), #2 palette kéo tới đáy (`root_view.rs` `items_start`) + chân palette 36 (`FOOT_LINE`), #7 chân dialog nút dồn phải (`kit/dialog.rs`), #10 chip "@ @ file", #12 nhóm Cài đặt viết hoa; test mới `tests/i18n_keys.rs` (khoá viết cứng phải có trong catalog). 22 bộ 1257 xanh + parity xanh, clippy sạch.
- [ ] ORCA-FIX10A (opus: header hẹp #3, dải tab lên titlebar #6) và ORCA-FIX10B (sonnet: #5 #8 #9 #11 #13 #14) đang chạy.
- Còn: #4 sidebar phải (gói riêng), lệch cũ OP5..OP11B liệt kê cuối report OP10.
- [x] FIX10A + FIX10B xong (report trong `wp/`). Sửa thêm: pill trạng thái header luôn icon + chữ, nằm ở nhóm không co (`head.rs`). Cả bộ apps/win 111 bộ 1804 đạt, 1 đỏ `perf_orbit` (máy bận: đo xen kẽ gốc 75.6 / 67.8 ms, mới 69.1 / 64.4 ms, không hồi quy, giữ ngưỡng 60). Clippy sạch.
- [x] Commit `fd6f934b` (code) + `366858d9` (docs). Chưa push.
- [ ] Đang chạy: FIX11A (opus, sidebar phải), FIX11B (sonnet, hàng Changes + cung graph), FIX11C (sonnet, Files: git status, icon, markdown, editor 14/19).
- 18/12 chiều: FIX11A (sidebar phải, phím Ctrl+Alt+B / Cmd+L, mặc định đóng), FIX11B (hàng Changes, cung graph, hàng file commit, thẻ ghi chú 420), FIX11C (Files chữ trạng thái git, icon loại file, tìm 28/20, markdown bảng / code / quote, editor 14/19) xong. Sửa thêm: `arch` (px trong `files/explore.rs`, `workspace/side_view.rs`; tách `tokens/parts_doc.rs` cho parts.rs dưới 400 dòng). Cả bộ apps/win 114 suite 1833 pass; fail chỉ do máy tải (perf_orbit, changes_git8_flow / secret chạy riêng xanh). Clippy sạch. Index cập nhật, index-check 0 lỗi.

## Phiên 2026-12-18 tối (tiếp, sau commit a517d8b4)

- [ ] Đang chạy: ORCA-FIX12A (opus: sidebar phải chế độ gọn, want_push, hàng file Changes icon / +a -r / nút stage khi rê), FIX12B (sonnet: lệch OP5 header phủ, vạch tab, trễ 200ms đường chia, lề chat 16, Board 1280), FIX12C (sonnet: toast gập, Esc phím tắt, vị trí dialog, header bảng markdown, thanh cuộn editor, màu M light, git status không chồng). Brief `wp/ORCA-FIX12{A,B,C}.md`.
- [x] FIX12A/B/C xong. Main sửa thêm: selector `changes-compact` / `gitlog-compact` (arch tưởng khoá i18n), `files/kind.rs::file_icon` gọi `Icon::for_file`. Cả bộ apps/win 117 suite 1866 pass, 1 đỏ `perf_orbit` (máy tải; chạy riêng 3/3 xanh). Clippy sạch. Commit `26f5b7e1` (A), `98f526b2` (B + C). Chưa push.
- Chủ nhân 18/12: Esc ở trang Phím tắt giữ 1 lần (ok); đầu sidebar ngang titlebar "làm luôn đi".
- [ ] FIX12D (opus) đang chạy: brief `wp/ORCA-FIX12D.md`.
- [x] FIX12D xong: sidebar phải cao hết cửa sổ theo Orca bản Windows (hàng đầu 36 kéo được + nút ẩn, dải tab 40 trong thẻ; titlebar / dải tab workspace dừng ở mép sidebar). 16 bộ 78 đạt, clippy sạch, ảnh đã xem. Commit `bf38f214`. Chủ nhân cần thử tay: kéo / double-click / snap / DPI (report mục "Chủ nhân cần thử tay").
- [x] `.code_index` cập nhật FIX12A..D, index-check 0 lỗi.
- [x] Chủ nhân 18/12 "Push đi": merge `--no-ff` nhánh vào `master` (worktree `_full17`) thành `a2d1d030`, push `2060ef86..a2d1d030` (19 commit, fast-forward, 0 trailer). Lần push sau hỏi lại.
- [x] 16:55 Handoff mới: `.planning/HANDOFF-2026-12-18-1655-win.md` (cũ sang archive/).

## Phiên 2026-12-18 17:xx (xoá Tauri + web, rồi chạy liên tục)

- [x] Gỡ Orrery 3.4.0 (Program Files, Electron): trình gỡ `/allusers /S` exit 0; 4.1.0 + `%LOCALAPPDATA%\ccm` còn nguyên; backup Roaming `Agent Monitor`, `Claude Code Monitor` ở `D:\work\_backup\orrery-3.4.0-uninstall-20261218`. Còn: `agent-monitor://` HKCU trỏ exe đã xoá (đưa lệnh cho chủ nhân).
- Chủ nhân: xoá `apps/shell` + `apps/web`, push khi xong; sau đó "làm liên tục" (đợt lệch Orca nhỏ + lượt toàn bộ, rồi G2...).
- [~] Dò phụ thuộc apps/shell, apps/web (agent sonnet Explore).
- [x] DROP-TAURI-WEB (opus): git rm apps/shell (248) + apps/web (4694); version nguồn `apps/core/version.json` "source"; APK `scripts/phone-apk.mjs`, stage `resources/apk/`; `scripts/golden-check.mjs`; core bỏ mặc định web dist. core 4308/0, win 1871/0, clippy sạch cả 2, typecheck 0; đỏ có sẵn ở HEAD: e2e-native 3 (Node 24 truyền thư mục), 9 test script (path `\`, OrreryFFI). Commit `195751df` + docs `10b43880`; merge master `c689e8c1`, push `a2d1d030..c689e8c1` (chủ nhân duyệt).
- Còn: kênh `tauri` trong `scripts/version.mjs` + `release.yml` (dọn gói sau); mac ký ad-hoc, cert tự ký chưa nối dist-native.
- [~] FIX13A (sonnet: numstat Changes, khu Staged, node Outgoing) + FIX13B (sonnet: palette Jump, toast ghost hover, cuộn ngang editor + thumb viewer) đang chạy.
- [x] FIX13A `67b232f7` (numstat mọi hàng, nhóm Changes / Staged, Outgoing đánh dấu từng commit), FIX13B `54ae99c8` (palette Jump 900 / top 64, toast ghost hover, cuộn ngang editor + thumb viewer). Main sửa `palette/layout.rs` test bỏ `px(` (arch). win 120 bộ 1897/0, core-vm 466/0, clippy sạch cả 2. Chưa push.
- [~] FIX13C (sonnet: hàng Outgoing Changes như Orca, tiêu đề nhóm, Conflicts, Discard all) + G2-INSTALLER (opus: cài đè Tauri, dựng stable, bỏ kênh tauri, checklist G3) đang chạy. Brief `wp/ORCA-FIX13C.md`, `wp/G2-INSTALLER.md`.
- [x] FIX13C `792f4649` (hàng Outgoing Changes, nhóm Conflicts, tiêu đề 40, Discard all, F7 theo nhóm). G2 `2bd6014e` (NSIS template riêng + hooks cài đè Tauri 4.x `/S /UPDATE` deadline 60s, Packager.toml sửa khoá sai, bỏ kênh tauri, harness makensis 40/40; dựng thử `apps/win/release/Orrery_Setup_5.0.0.exe` 35,7 MB chưa ký updater). master local `6b461740` (chưa push).
- [~] Lượt toàn bộ 22 trên `_full17` (master local). [~] G5-KEYS (sonnet) + CLEAN-TAURI-REST (sonnet).
- [x] Lượt 22 (master local `6b461740`): win 1917 / 1 đỏ `perf_orbit` (máy tải, 2 agent build), core 4313/0, clippy sạch.
- [x] CLEAN-TAURI-REST `d8390acb` (bỏ cầu 4.2.N, `Channel::Tauri`; host-core 1281/0). G5-KEYS (7/14 id làm thật, 7 NO_OP có lý do + tag "Chưa có", trang Phím tắt ghi / trùng / reset, prefs `ccm.shortcuts`; keys_g5 11). Còn: `scripts/instance-matrix.mjs` liệt kê 4.2.N; hàng ngoài màn chưa scroll-to-row khi ghi phím.
- [~] Lượt 23 (win cả bộ + host-core/ui-api/ffi-swift) trên master local sau merge G5.
- [x] Lượt 23 (master local `39c21661`): win 1933 / 2 đỏ: `arch` thiếu thư mục `g5/` trong danh sách catalog (sửa `7318956b`), `perf_orbit` board 68.8 / 71.1 / 73.3 ms chạy riêng lúc máy rảnh (ngưỡng 60; sáng 98f526b2 xanh). host-core/ui-api/ffi-swift 2022/0, clippy sạch, index 0 lỗi.
- [~] PERF-ORBIT-1218 (sonnet): bisect `98f526b2..7318956b`, đo xen kẽ, sửa không nới ngưỡng. Chưa push gì sau `c689e8c1`.
- [x] PERF-ORBIT-1218: không hồi quy. A/B xen kẽ `98f526b2` 65.9/67.5/70.0 ms, HEAD 64.0/62.7/65.1 ms; cùng commit sáng xanh nay đỏ do máy tải nền ~40% (Discord, chrome, remoting). Board debug ~64ms sát ngưỡng 60. Đề xuất gói tối ưu board 30x6 riêng (đo A/B).
- [x] 23:30 Handoff mới: `.planning/HANDOFF-2026-12-18-2330-win.md`.

## Phiên 2026-12-20 mac (sau HANDOFF-2026-12-18-2330-win + HANDOFF-2026-12-17-0210-mac)

- Chủ nhân: làm liên tục cả mac, chia subagent đúng model, commit + push từng đợt, review rồi test.
- master = origin/master `6ebad3e8` (nhánh feat/push-phone-fixes đã merge + push). Disk mac 49 GB trống (95%): `apps/core/target/debug/incremental` 156 GB, `apps/shell/target` 59 GB (Tauri đã xoá) chờ chủ nhân cho xoá.
- [~] MAC-BASE-1220 (sonnet): build + test mac sau đổi core từ 17/12, neutral mặc định, font Geist, preview ipc, watcher. [~] MAC-ORCA-GAP (haiku): đối chiếu 30 mục SPEC-12 trên mac.
- [x] MAC-BASE-1220 commit `679dd0fd` (preview ipc install khi attach, neutral + Geist mặc định, baseline neutral / Geist chờ duyệt; swift test serial xanh, `--parallel` có 4 test chập chờn có sẵn) + docs `81bcd387`; `.gitignore` thêm `apps/shell/` (qa crash maxBuffer). Push `6ebad3e8..81bcd387`.
- [~] MAC-ORCA-A (opus: token Orca đủ cho B/C/D, titlebar 36, khung thẻ bo 8 đệm 6, status bar 24) + MAC-P7.19 (sonnet: ghi chú gutter DiffView, Gửi cho agent) đang chạy. Sau A: B (kit) rồi C (workspace) / D (settings, git, files, palette).
- [x] MAC-ORCA-A commit `d199bf29` (Dim token Orca, titlebar 36 bỏ NSToolbar, shellCard, status bar 24). MAC-P7.19 commit `2c084695` (ffi git_diff_notes, nút + gutter, danh sách ghi chú). MAC-ORCA-B commit kit Orca (nút 4 cỡ, switch, field viền, dialog 4 cỡ, toast 416, tooltip ink 600 ms, palette 660; 49 baseline chờ duyệt). Chưa push.
- [~] Review đợt 2 (sonnet, chỉ đọc) + lượt test toàn bộ mac (sonnet, sửa GitLogSnapshotTests đỏ) đang chạy.
- [x] Gate 2 mac: 1121 test / 0 fail serial; 65 baseline ghi lại (titlebar 36, status bar 24, kit mới), commit `559fbd47`. Review đợt 2: 0 HIGH, 2 MED, 7 LOW (`wp/MAC-1220-batch2-review.md`). Push `81bcd387..559fbd47`.
- [x] Chủ nhân cho xoá cache build: xoá `apps/shell/target` (59 GB) + `apps/core/target/debug/incremental` (156 GB), disk trống 223 GB.
- [~] Đợt 3: MAC-FIX-B2 (sonnet, mục review) + MAC-ORCA-D1 (sonnet, hàng Changes / tree, diff 3 mức, làn git log, chip palette). Sau đó: C1 (opus, app rail 40 + sidebar phải 350 + header pane 24), C2 (sonnet, rail / tab / chat / composer / đường chia), D2 (opus, Settings thành trang, commit tách riêng vì trái C5 chưa chủ nhân xác nhận).
- [x] Đợt 3 commit: `26e42780` FIX-B2, `0136b644` D1 (hàng Changes h24 + numstat, diff 3 mức, codeRow 19, Files h26, làn git log), `7f09525e` C1 + D2 (app rail 40, sidebar phải 350 Cmd+L, header pane 24, Settings thành trang + 8 nhóm, Nâng cao gập, tìm en/vi). Chưa push.
- [~] Review đợt 3 (sonnet) + gate 3 (sonnet: test toàn bộ, 2 snapshot D1 đỏ). Sau đó: C2 (rail hàng 28/24, tab 26, chat 736, composer bo 14, đường chia 200 ms, pane mờ 0.9, chip composer).
- [x] Gate 3: mọi target xanh serial sau ghi 4 baseline (codeRow 19, diff tint); review 0 HIGH / 5 MED / 10 LOW; mac-arch-check 28 -> 41 (raw `.font(` / `RGBA(` ở file mới). Push `559fbd47..7b599088`.
- [~] Đợt 4: MAC-FIX-B3 (sonnet: 5 MED + LOW + arch về 28) và MAC-ORCA-C2 (sonnet: tab 26, terminal 14 mặc định, rail 280, icon trạng thái, chat 736, composer, đường chia, pane mờ 0.9, chip composer).
- [x] Đợt 4 commit `98b27478` (FIX-B3 + C2 gộp vì chung PaneHead / RightSidePanel / xcstrings; main sửa `SettingsModel.defaultFontSize` = `Prefs.terminalFontSizeDefault` 14). arch 41 -> 25. 15 baseline chờ duyệt. Chưa push.
- [~] Gate 4 (full suite trên cây gộp) + review đợt 4 (sonnet).
- [x] Gate 4 xanh: 1276 test / 0 fail serial, arch 25, index 0 lỗi. Review đợt 4: 0 HIGH / 3 MED / 8 LOW. Push `7b599088..4726e0b7`. wp-status: WP-08.P7.19 done.
- [~] Đợt 5: MAC-FIX-B4 (sonnet, mục review đợt 4) + WP-08.P5.13 (sonnet, phần còn thiếu: menu, launch, project switcher, dialogs).
- [x] Đợt 5 xong code: FIX-B4 1312 test / 0 fail, P5.13 partial (menu tab, đổi tên, launch template/Recent/limit, CloseFlow, AgentChoice). AppModel 300 dòng, arch 25.
- [x] Gate 5 xanh: 1312 test / 0 fail serial, arch 25, index 0 lỗi. Review đợt 5: 0 HIGH / 7 MED / 10 LOW.
- [x] Đợt 6 code: MAC-FIX-B5 (7 MED review đợt 5: permission template, model sheet, bỏ prompt template, renamed trong SavedLayout, xoá AgentChoice chết, presentConfirm, bỏ side effect body) + MAC-B6 (watcher FSEvents Changes / Git Log, xoá 19 hằng Size, KitMenu sang popover, KitSwitch, ccm:locale). arch 25, AppModel 290.
- [x] Gate 6 xanh: 1338 test / 0 fail serial, arch 25. Review đợt 6: 0 HIGH / 7 MED (watcher root, worktree, release Box, skipDirs, repo không git, locale) / 15 LOW. Giao MAC-FIX-B6 (opus).
- [x] MAC-FIX-B6 (opus): RepoLocation (toplevel / git-dir / common-dir, bỏ / và $HOME), RepoWatchHub 1 stream mỗi repo, stop trên queue callback, WatchRoot, LocaleSync (không gửi trùng, đúng thứ tự, nghe locale hệ thống), popover phím mũi tên. 1358 test / 0 fail.
- [x] MAC-FIX-B6b: hub tự attach lại sau RootChanged, poke sau attach, handle isActive, RepoStream deinit, LocaleSync reset retry + generation + timeout 5s, gitKeep merge/rebase. Lint: 11 own-timer allow có lý do, ui-strings allow 4 key, native-arch-check bỏ file sinh.
- [x] Gate 7 xanh: 1369 test / 0 fail serial, lint 3 sạch. Push.
- [x] Đợt 7 code: P4.14b (Inbox section, chip popover, Hoàn tác), P10.5b (density / clearTerm / starsPanels, theme-grid), P5.13b (+N, F2, defaults theo project, resume, mở nhanh).
- [x] Gate 8: 1382 pass / 14 fail (13 galaxy do starsPanels mặc định bật, inbox ghi baseline). FIX-B7 (sonnet): resume suy provider từ model, starsPanels mặc định tắt, tab strip đo width + clip, F2 nhường terminal, cache resume + timeout 5s, chip +N icon + a11y, toast Undo gộp.
- [x] Gate 9 xanh: 1416 test / 0 fail serial, arch 25. Push.
- [x] MAC-FFI-8 (opus): notify gom 8s qua ffi notify_group_join, head_actions_plan (pane hẹp ẩn chip, menu Thao tác khác), SessionRecord.provider (record cũ None); RestorePicker treo (mac dùng SavedLayout riêng). 1421 test / 0 fail.
- [x] Đợt 8: MAC-FFI-8 + fix layer-rules A13 (install_preview_ipc qua facade). Gate 10: 1420 pass / 0 fail. HANDOFF-2026-12-21-mac-batches.md.
- [x] Đợt 9 code: review đợt 8 (0 HIGH / 4 MED), MAC-FIX-B8 (policy trước gom, giữ reply waiting, post tuần tự, main_provider), MAC-RESTORE, MAC-MCP-HEAD. Kill 4 vòng chờ pgrep mồ côi treo 3 giờ.
- [x] MAC-FIX-B9: Nạp lại MCP chỉ khi idle + confirm, chỉ pane hub spawn; bỏ timer 5s (sự kiện + grace 31s), epoch refresh, codex resume bóc tiền tố codex:, RestoreStore debounce + xoá khi đóng hết, mode off không chặn startLayout, BoundedPost 5s, main_provider so epoch.
- [x] Review lại FIX-B9: 15/16 đạt, 0 HIGH, 1 MED (epoch bỏ probe không chạy lại) + LOW 3 / 6 main sửa (`commit` trả Bool + requestMcpRefresh, toast attached đúng, tính lại reopen sau confirm). Gate 12: 1457 pass + 1 test kỳ vọng cũ đã sửa (AppShellTests 208 / 0). 3 test host-core (find forced_c_locale, pty branch follows_checkout, remote viewer watch_events) fail cả ở 5ce8c50b~1: có từ trước, chưa sửa. Push.
