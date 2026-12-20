# _meta: thay đổi gần đây



- 2026-12-17 WIN-LOG11, WIN-SPLIT6, WIN-GIT8, WIN-FIND6: Git Log, diff 2 cột, luồng commit / stash / conflict (`win-git.md`), mở nhanh + tìm + TODO (`win-find.md`), `term::LocalPty` cho test
- 2026-12-17 Ô gõ toast cho agent rảnh (`host-core-answer.md`), trang Thông báo Windows nối core (`win-settings.md`), conflict web: `mergeConflicts.ts::hasMarkers`
- 2026-12-18 Xem file (`win-files.md`), refs / push / branch / stash, chọn chữ 2 cột (`win-git.md`), push chốt 1 hash + quét bị cắt thì chặn (`core-desk-preview.md`)
- 2026-12-18 Push / commit từ điện thoại quét secret ở host: `remote/secret_gate.rs`, docs `remote-integration.md` 4.6.1
- 2026-12-18 Rail theo Orca (`win-rail.md`), mở lại cửa sổ từ tray / lần hai (`win-window.md`, `core-instance-turnover.md`)
- 2026-12-18 Orca OP3-OP11 + WIN-DATA17 / FIRSTRUN19: khung win (`win-shell.md`), workspace (`win-workspace.md`), diff / files / find / settings / kit tokens, dữ liệu release vs debug + backup lần mở đầu (`win.md`, `host-core-identity.md`), bảng `lookup-native-win.md`
- 2026-12-18 ORCA-OP10: parity test `orca_parity*.rs` + `DEVIATIONS`, cảnh ảnh Orca (`win-e2e-orca.md`), 110 ảnh neutral ở `.jin/shots-op10`, 6 lệch đo được + 8 lệch nhìn thấy trong `ORCA-OP10-report.md`
- 2026-12-18 ORCA-FIX10A: header pane gập theo bề rộng đo thật + dải tab lên titlebar khi 1 nhóm (`win-workspace.md`, `win-shell.md`); pill trạng thái luôn icon + chữ, không có bậc icon-only; bỏ lệch `ws.strip.in-titlebar`
- 2026-12-18 ORCA-FIX10B: ô stash framed, chip palette, diff 19, Files empty ring, chip TODO 1 hàng (`win-files.md`, `win-kit.md`), toolbar Quỹ đạo Board 3 hàng; test `fix10b_forms`
- 2026-12-18 G2-INSTALLER: bộ cài native nhận + gỡ Tauri 4.x (`/S /UPDATE`, max 60s), template NSIS riêng (cargo-packager 0.11.8 ghim), Packager.toml bỏ khoá lạ, bỏ kênh tauri; test `dist-native-nsis.test.mjs`
- 2026-12-20 MAC-BASE-1220: dựng lại core mac, neutral + Geist mặc định, attach cài preview::ipc, snapshot ghim font system; chi tiết mac-appearance.md
- MAC-P7.19: ghi chú diff dùng core notes_prompt qua ffi git_diff_notes, nút + gutter, danh sách đầu diff (mac-git-diff.md)
- 2026-12-20 MAC-ORCA-A: namespace `Dim` (số đo Orca, `Theme/Dim+*.swift`), titlebar 36 bỏ NSToolbar + `WindowDragArea`, khung thẻ bo 8 đệm 6 (`shellCard`), status bar 24; chi tiết mac-dim.md, mac-windows.md
- 2026-12-20 MAC-ORCA-B: kit theo số đo Orca (nút 4 cỡ, KitSwitch, ô nhập viền, dialog 4 cỡ, toast 416, tooltip ink + mũi tên trễ 600, palette 660, keycap 20, vòng 48 màn trống, KitMenuCard); chi tiết mac-kit-orca.md
- 2026-12-20 MAC-FIX-B2: note diff thiếu startLine dùng dòng 1, bỏ note text rỗng, send báo `comments.empty` khi prompt rỗng; KitTextField `.bare` ở PaneOverview / find bar / rename inline; title bar HStack (title nhường 2 hint, header gộp VoiceOver); double-click fallback `AppleMiniaturizeOnDoubleClick`
- 2026-12-20 MAC-ORCA-D1: Changes h24 + `+a -r` (numstat), diff 3 mức màu + codeRow 19, Files h26, git log làn 11 / 5 màu / node HEAD + merge, chip phạm vi palette; chi tiết mac-git-orca.md
- 2026-12-20 MAC-ORCA-D2: Settings mac thành trang `AppPage.settings` trong cửa sổ chính (bỏ `SettingsWindow`), 8 nhóm (Chung, Giao diện, Terminal và editor, Agent và session, Thông báo, Kết nối, Phím tắt, Giới thiệu và dữ liệu), mục hiếm gập Nâng cao, tìm en + vi theo nhãn + mô tả, Esc / Quay lại; xem mac-settings-page.md
- 2026-12-20 MAC-ORCA-C1: app rail 40 (8 trang + Settings / Help), sidebar phải 350 Changes / Files / Git log (mặc định đóng, Cmd+L, pref `ccm.workspace.rightSide.*`), header pane 24 gộp (pill + nút hover); chi tiết mac-orca-shell.md
- 2026-12-20 MAC-FIX-B3: sửa review batch 3 (openSettings thoát compact, badge staged, search cache + memo, Esc ô nhập, note mức file, numstat song song, a11y header, ScopeChip, 13 vi phạm raw-style); chi tiết mac-settings-page.md / mac-git-orca.md / mac-orca-shell.md
- 2026-12-20 MAC-ORCA-C2: tab h26 + vạch ngăn, rail 280 + hàng 28 / 24 + thẻ worktree 2 dòng + tint rail, mark trạng thái (vòng cung / bong bóng / tick), chat 736 + composer icon gửi, divider trễ 200 ms, terminal 14 mặc định (register) + line fit dấu Việt, pane terminal không focus 0.9; chi tiết mac-orca-workspace.md
- 2026-12-20 MAC-FIX-B4: sửa review batch 4 (Esc ô tìm Settings, ChangesModel numstat + generation guard, side tab keep trước khi tạo model, DelayedHover / PaneFocusDim veil / TermFit cache / hint phím / worktree meta / DiffNotes hunk / toast sideRight); chi tiết mac-settings-page.md, mac-git-orca.md, mac-orca-shell.md, mac-orca-workspace.md
- 2026-12-20 MAC-P5.13 + FIX-B5: menu / đổi tên tab, đóng pane bận, launch template + Recent + limit; mac-launch-tabs.md
- 2026-12-20 MAC-P5.13b: tab "+N", F2 đổi tên, launch mặc định theo project, resume list, mở nhanh, "Dùng gần nhất"; mac-launch-tabs.md
- 2026-12-20 MAC-B6: watcher git cho Changes + Git Log (FSEvents, `RepoWatcher.swift`), dọn `Size` cũ, `kitMenuPopover` thay `KitMenu.pop`, ShortcutsDialog dùng `KitSwitch`, `ccm:locale` từ mac (`AppModel+Locale`); mac-git-log.md / mac-kit-orca.md / mac-app-wire.md
- 2026-12-20 MAC-FIX-B6: sửa review batch 6 (watcher, hub 1 stream mỗi repo, LocaleSync, popover, resetTabName, toast confirm.busy); mac-git-log.md / mac-app-wire.md / mac-kit-orca.md / mac-launch-tabs.md
- 2026-12-20 MAC-FIX-B6b: watcher tự re-attach sau RootChanged + onChange sau attach + handle isActive + deinit RepoStream + gitKeep merge/rebase; LocaleSync reset retries, generation, timeout 5s (raceTimeout); mac-git-log.md
- 2026-12-20 MAC-P10.5b: consumer density / clearTerm / starsPanels qua ThemeStore (Density.swift, ThemeStore+Look.swift), scene settings-theme-grid; mac-settings-theme.md
- 2026-12-20 MAC-FIX-B7: sửa review batch 7; mac-fixb7.md
- 2026-12-20 MAC-FFI-8: ffi `notify_group_join` (gom 8 s ở Notifier mac), `head_actions_plan` (menu Thao tác khác theo bề rộng), `SessionRecord.provider`; xem `mac-mcp-head.md`
- 2026-12-21 MAC-RESTORE: mac khôi phục workspace lần trước (RestoreMode ask / auto / off, RestoreStore last + cờ tắt sạch, RestorePickerDialog); mac-orca-workspace.md
- 2026-12-21 MAC-FIX-B8: sửa review batch 8 (Notifier policy trước nhóm, giữ reply waiting, post tuần tự, expire nhóm; record_of chọn Main ổn định); mac-ffi-gaps.md
- 2026-12-21 MAC-MCP-HEAD: nhãn "thiếu MCP" + "Nạp lại MCP" ở pane head mac (ffi `mcp_pane_missing`, facade `mcp_pane_facts`, `TermOpenDto::AgentResume`, `McpWatch`, `TerminalRegistry.restart`); xem `mac-mcp-head.md`
- 2026-12-21 MAC-FIX-B9: sửa review batch 9 (Nạp lại MCP có gate trạng thái + chủ pane + confirm, MCP watch theo sự kiện bỏ timer 5 s, facade None cho pty lạ, RestoreStore debounce + xoá khi đóng hết, mode off không chặn startLayout, a11y picker, coalesced khi merge, BoundedPost, main_provider so epoch); mac-mcp-head.md
