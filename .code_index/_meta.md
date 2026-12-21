# _meta: thay đổi gần đây



- 2026-12-21 MAC-B12C: a11y đợt 10-11 (refs tree, filter bar, History, Usage, Inbox); nhãn thuần `*A11y.swift` + test, 13 raw-style về token; QA tay `qa/a11y.md` 50-63; mac-a11y-b12c.md
- 2026-12-21 MAC-B12A: cmdhist xoá mục, Shift+Enter chạy (chỉ shell), chip Hay dùng, tombstone ghi; mac-cmdhist.md
- 2026-12-21 MAC-B12B: dialog thiết bị: quay màn hình, cây UI + lớp a11y, chèn đường dẫn ảnh vào pane agent (không Enter), sửa prefs / xem + query db / xoá dữ liệu app (confirm), pull / push / kéo thả file, density / locale; mac-devices-tools.md
- 2026-12-21 MAC-B13A: xuất / nhập dữ liệu app Android: core `ccm:appdata-export|import` (tar + manifest, run-as, max 512 MiB, confirm ghi đè), mac nút Xuất / Nhập + confirm + thử lại; mac-devices-tools.md, core-desk-devices.md
- 2026-12-21 MAC-B13B: neo gutter mark / bookmark theo hash hàng: term-core `anchor.rs` (`row_hash`, `relocate_row` ±5), `Bookmark.hash` + `FinishedCommand.hash`, FFI `term_row_hash` / `term_relocate_row`, mac `TermAnchor` (lệch = vẽ mờ, nhảy bỏ qua); term-core-marks.md, mac-core.md
- 2026-12-21 FIX-PC-CORE: thẻ các bước: list rỗng ẩn thẻ cũ, advance không quay vòng, start giữ 1 active, reset subagent theo session / compact, tách mod.rs thành item_json / text / plan_builder, gate_chat; chat-plan-card.md
- 2026-12-21 FIX-PC-MAC: nối thẻ các bước mac: `PlanLog` parse `ccm:chat` plan / files / me, `PlanFeed` (poll / page, debounce, không polling), `chatItems` dựng turns, neo thẻ theo prompt kế, Inbox chip từ JSON thật, chữ "Đang làm"; mac-plan-card.md
- 2026-12-21 B13C: type hoá 101 kênh host-core (files/preview/chat/remote/disk), legacy 148 -> 47; ui-api-host.md
- 2026-12-21 INTEG-UIAPI: bỏ 7 kênh không handler (capture-guest, capture-rect, prefs-apply, prefs-import, window, window-bg, zoom), registry 447 / legacy 40, contract_devices 67 row, ts-gen xanh; mac-core.md rút gọn
- 2026-12-21 FIX12A: guard chạy / chèn lệnh lịch sử (CommandGate, ShellPromptScan, toast i18n mới); mac-cmdhist.md
- 2026-12-21 MAC-B14B: soát P10.5/P10.13, dialog overlay chính + Tips + density/clearTerm đã nối từ MAC-WIRE / P10.5b, chỉ đóng status; mac-app-wire.md, mac-settings-theme.md
- 2026-12-21 MAC-B14A: Usage bảng project phân trang 15 dòng (`UsagePager`), snapshot scene usage-project-table / picker, a11y row + sort; mac-usage-history.md
- 2026-12-21 MAC-B14D: LCH-010 chọn account ở sheet New Session (pick trước khi mở, lỗi giữ sheet); head_actions / RestorePicker / TAB-011,012 xác nhận đã có; mac-launch-tabs.md
- 2026-12-21 MAC-B14C: footer chip điện thoại (RAIL-026) + CLI cũ (FTR-004, Update / Doctor chỉ gõ) + CPU bấm mở popover + chi phí hôm nay trong popover quota; kéo hàng session vào canvas (RAIL-021) và thả lên hàng cùng project = gộp tab (RAIL-020); mac-rail-shell.md
- 2026-12-21 MAC-B15C: ccm:dev-hold nối listen / unlisten Devices; xác nhận DEV-015 / 029 / alias / tool / confirm; menu giả lập chờ Browser pane; mac-devices.md
- 2026-12-21 MAC-B15B: badge dock 1 nguồn (hook core, bỏ dock.update từ tray); terminal 10M-b + Inbox P4.14 xác nhận đủ, còn chip title bar + NTF-003 chờ chủ nhân; mac-app-wire.md
- 2026-12-21 MAC-B15D: scene snapshot thêm usage, history, terminal, files, changes, workspace-canvas, shell-empty (+ width 375 / 2560 dark), `UsageModel.clock`; 26 baseline mới 4,2 MB chờ duyệt; mac-scene-snapshots.md
- 2026-12-21 MAC-B16E: Git Log watch (FSEvents tick -> refreshIfMoved) + refs / J K / F7 xác nhận có test; launcher ghim Recent (`ccm.mac.launch.pinned.v1`), Dev URL / Trình duyệt mở bằng NSWorkspace chỉ http / https (`LaunchWebURL`); starsPanels mặc định tắt đã đúng; mac-b16e.md
- 2026-12-21 MAC-B16B: xoá data / ghi prefs / import / xoá file chỉ 1 NSAlert core (ghi tên thiết bị + serial + pkg, `Text::who`), bỏ ConfirmCard; menu giả lập gắn Devices, URL mở bằng NSWorkspace chỉ http / https (`BrowserLink`); mac-devices-tools.md
- 2026-12-21 MAC-B16A: NTF-003 pref `ccm.notify.group` (mặc định bật) + RAIL-018 mức thông báo project (all / waiting / off) trong menu rail, ffi `notify_level_*`, `MenuEntry.checked`; mac-notify-level.md
- 2026-12-21 WP-02.21 B16D: core-vm editor::{encoding, session, minimap}, json_tree::parse_tree (YAML), golden phần 2; core-vm-files.md
- 2026-12-21 WP-09.7 B17A: mac scene shell-monitor (3 baseline) + test shell-workspace / shell-files (CardFrame không clip, terminal trống nếu clip); chờ build sạch để ghi baseline; mac-scene-snapshots.md
- 2026-12-21 MC-C1: android Home phase offline (NoticeCard + Thử lại, section theo trạng thái), app lock mặc định theo isDeviceSecure (key `applock.default.v`=2), `navBarContentPadding` cho list route đứng riêng; android.md
- 2026-12-21 W3 G1/G4: soát G1 (core_env đã đủ), G4 sửa test firstrun19 đỏ trên mac (first_run::LEGACY_PLATFORM = Windows, legacy_webview_dir), thêm test giữ giá trị native; win.md, win-host.md
- 2026-12-21 W1: win test trên mac xanh (kill cả process group hook commit, phím theo nền tảng, ignore test chỉ Windows, slide settings chờ giờ thật); win-e2e.md
- 2026-12-21 W4 G13: share mode (`vm/share.rs`, chip statusbar, banner, `Command::ShareMode`), Review with Codex ở header pane (`WorkspaceEvent::Review`), nút Tạo checkpoint `cp-take` trong turn review; win-agent.md
- 2026-12-21 W2: G5 cuộn tới hàng ghi phím, keys_g5 theo nền tảng; Log Incoming / Outgoing chọn được, Discard all Staged; win-git-range.md
- 2026-12-21 W7 G12: devices cài APK (`InstallFlow`, 1 xác nhận tên + serial + package), File trên máy, App data; disk Organize, Agent data, Sunburst (`vm/sunburst.rs`, `kit/sunburst.rs`); usage chọn project + bảng; history Recap (`core_vm` `build_recap`) + tìm session; `devfs-progress` vào `FORWARDED`; catalog `i18n/w7`; win-tools.md
- 2026-12-21 W6 G8: backup restore (1 dialog có tên file), onboarding tour + checklist, What's new, bug report che secret, Extensions + hooks (trang Tích hợp), theme tuỳ chỉnh qua `ThemeInputs`; catalog `i18n/w6`; win-settings.md
- 2026-12-21 W5 G10: Files sửa / lưu (dirty, Ctrl/Cmd+S, mtime guard, conflict, chặn non-UTF-8), tạo / đổi tên / xoá vào thùng rác (1 confirm), outline, minimap trong editor, HTTP panel; catalog `i18n/w5`; win-files.md
- 2026-12-21 W5 fix review b7798ec3: Gone retry 300 ms + "Lưu lại", confirm cho conflict reload / keep, minimap debounce nền, chặn xoá file dirty; edit_guard.rs, files_w5_guard.rs
- 2026-12-21 W11 G11: Run sheet config edit + env (mask) + .env check + i18n scan + release (preflight xanh mới build), `features/preview/` Layout / Drawable / Flutter; catalog `i18n/w11`; win-run-preview.md
- 2026-12-21 W9 G6: Settings accounts (thêm / đăng nhập lại / xoá / chọn), Telegram wizard (token keychain, ghép đôi, bật, gửi thử), GitHub accounts, DeepSeek; `TextInput::secret()`; `accounts-login` / `-changed` vào `FORWARDED`; catalog `i18n/w9`; win-settings.md
- 2026-12-21 W10 G7: Settings Remote: role (nâng 1 confirm), thu hồi, access log, relay, push, share link, APK; i18n/w10; win-remote.md
- 2026-12-21 W8 G9: PR panel + chip CI + Issue (`features/gitremote/`), worktree menu / merge / xoá / sweep (`features/worktree/`), gắn vào header ChangesView; confirm do core (ghMerge, wtsweep); CI refresh max 1 lần / 60 s; catalog `i18n/w8`; win-gitremote.md
