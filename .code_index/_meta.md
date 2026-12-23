# _meta: thay đổi gần đây



- 2026-12-21 W4 G13: share mode (`vm/share.rs`, chip statusbar, banner, `Command::ShareMode`), Review with Codex ở header pane (`WorkspaceEvent::Review`), nút Tạo checkpoint `cp-take` trong turn review; win-agent.md
- 2026-12-21 W2: G5 cuộn tới hàng ghi phím, keys_g5 theo nền tảng; Log Incoming / Outgoing chọn được, Discard all Staged; win-git-range.md
- 2026-12-21 W7 G12: devices cài APK (`InstallFlow`, 1 xác nhận tên + serial + package), File trên máy, App data; disk Organize, Agent data, Sunburst (`vm/sunburst.rs`, `kit/sunburst.rs`); usage chọn project + bảng; history Recap (`core_vm` `build_recap`) + tìm session; `devfs-progress` vào `FORWARDED`; catalog `i18n/w7`; win-tools.md
- 2026-12-21 W6 G8: backup restore (1 dialog có tên file), onboarding tour + checklist, What's new, bug report che secret, Extensions + hooks (trang Tích hợp), theme tuỳ chỉnh qua `ThemeInputs`; catalog `i18n/w6`; win-settings.md
- 2026-12-21 W5 G10: Files sửa / lưu (dirty, Ctrl/Cmd+S, mtime guard, conflict, chặn non-UTF-8), tạo / đổi tên / xoá vào thùng rác (1 confirm), outline, minimap trong editor, HTTP panel; catalog `i18n/w5`; win-files.md
- 2026-12-21 W5 fix review b7798ec3: Gone retry 300 ms + "Lưu lại", confirm cho conflict reload / keep, minimap debounce nền, chặn xoá file dirty; edit_guard.rs, files_w5_guard.rs
- 2026-12-21 W11 G11: Run sheet config edit + env (mask) + .env check + i18n scan + release (preflight xanh mới build), `features/preview/` Layout / Drawable / Flutter; catalog `i18n/w11`; win-run-preview.md
- 2026-12-21 W9 G6: Settings accounts (thêm / đăng nhập lại / xoá / chọn), Telegram wizard (token keychain, ghép đôi, bật, gửi thử), GitHub accounts, DeepSeek; `TextInput::secret()`; `accounts-login` / `-changed` vào `FORWARDED`; catalog `i18n/w9`; win-settings.md
- 2026-12-21 W10 G7: Settings Remote: role (nâng 1 confirm), thu hồi, access log, relay, push, share link, APK; i18n/w10; win-remote.md
- 2026-12-21 W8 G9: PR panel + chip CI + Issue, worktree merge / xoá / sweep, gắn header ChangesView; confirm do core; win-gitremote.md
- 2026-12-22 W11 R3 G11: Run history (ghim / xoá 1 confirm), toolchain + SDK dự án, scripts, libs (core_vm lib_versions), APK offer chỉ khi bấm; Preview vẽ PNG trong sheet (`Step::Fetch` + `ui/kit/sheet_fetch.rs`, giải mã ngoài UI thread), chọn device / sáng-tối / locale; win-run-preview.md
- 2026-12-22 W8 R1 G9: tạo PR, log job + watch CI, xoá nhánh PR, Esc, tạo worktree, wt-diff / config / suggest, chip CI rail (`gitremote/board.rs`); win-gitremote.md
- 2026-12-22 R2 G10/G13: F12, split md, env HTTP theo thư mục, problem bar (thiếu nguồn), cp-revert-hunk + cp-set; win-files.md, win-agent.md
- 2026-12-22 R4 G7/G6/G8: Remote tin cậy + chặn tay CIDR, đổi tên phone, remote-check, keep awake, cài / gỡ push, xoá Worker; Telegram route / topic / mẫu trả lời; plugin catalog cài / gỡ, MCP login, palette ngẫu nhiên, chip Setup (chờ nối app); DeepSeek bỏ theo chủ nhân; win-remote.md, win-settings.md
- 2026-12-22 Gỡ hẳn DeepSeek: phone, scripts, docs, code index (tài liệu tích hợp đã xoá; ngoại lệ 2 rút lại).
- 2026-12-22 S1 đến S5 win: CI nghe `ccm:gh-event`, Telegram giờ yên lặng / tổng kết, share mode che mọi bề mặt; diff 2 cột wrap + Review with Codex; lịch sử file, blame, so ảnh; problem bar có nguồn, autosave, chặn đóng / thoát khi chưa lưu; release-check, Shots, Tips; core khoá `dev-variant` theo serial; win-files-edit.md, win-diff.md
- 2026-12-22 Agent Android `core-adb` + 6 channel + 6 tool MCP, cài XAPK / APKS / APKM + OBB; win: problem bar check + terminal, bản nháp khôi phục, Include content desktop, Job popover, Shots build + cài; core-adb.md, core-desk-device-agent.md, win-files-drafts.md
- 2026-12-22 8 công tắc Settings (thông báo, nhắc nghỉ, click menu, chống lộ secret...) nối tới prefs của core; host-core-services.md, win-settings.md, mac-settings-prefs.md
- 2026-12-22 test win gộp vào `apps/win/tests/suite/main.rs` (file mới phải khai báo, `arch.rs` kiểm; test bật core thật phải để binary riêng, chung tiến trình là chập chờn), core debug chỉ giữ số dòng; giảm cache build
- 2026-12-22 win Devices: xem DB / prefs của app, alias, tìm và nối máy, xoá dữ liệu app; win-tools.md
- 2026-12-22 win History: tìm prompt, timeline, chưa dùng, session đã kết thúc, CSV recap; win-history.md
- 2026-12-22 win Disk: Organize (nguồn, rules, tự động, hoàn tác, rác) và Agent data (strip, move, undo, xoá bản gốc, bỏ, huỷ) thành view riêng `vm/disk_organize.rs`, `vm/disk_agent.rs`; win-tools.md
- 2026-12-22 win: lịch sử lệnh terminal Ctrl+Shift+H (`features/cmdhist`, guard `term/cmd_gate.rs`), chip CLI cũ (`statusbar/cli.rs`), phím outline / usages; win-host-term.md
- 2026-12-22 win: so hai đoạn chữ, so hai worktree / lấy file từ nhánh kia (`features/compare`); core `take_file` từ chối file bị ignore và file đổi khi hộp hỏi đang mở (`stale`); win-compare.md
- 2026-12-22 win Run: nhập config có xem trước (`ccm:run-config-import` thêm tham số `"scan"` / mảng id), kiểm bản build + lịch sử + so hai bản, so hai APK; win-run-build.md
- 2026-12-22 win W4c: tạo worktree tính từ checkout chính, xoá chạy wt-cleanup trước, live_activity bỏ terminal đã kết thúc, ext-install đọc `code`, hook gọi kèm `dir` project, notes-write nhận `expectedMtime` (core, add-only, lỗi `conflict`), perm-allow mask diff, mcp_tool_name gộp `_` cho `claude.ai `; win-gitremote.md
- 2026-12-22 win W5: `cp-file-diff` nhận `to: "worktree"` (reply `hash`), `cp-revert-hunk` nhận `expectHash` (lỗi `changed`), list checkpoint thứ tự ổn định cùng giây (core add-only); win Hunks cho chế độ một checkpoint, câu tắt checkpoint nói đúng là xóa; win-compare.md
- 2026-12-22 W5b + W6: `atomic_file.rs`, `checkpoints_revert.rs`, `hunk_apply.rs`; `wt_take*.rs`, kênh `ccm:wt-take-undo`, win nút Hoàn tác; win-compare.md
- 2026-12-22 W6b: sửa review wt-take (path chuẩn, undo retry, token 128 bit, undoDeletes); chi tiết core-desk-preview.md
- 2026-12-23 win: seed locale / theme / tour từ prefs Tauri đã nhập vào `prefs-v1.json` trước khi dựng UI (`vm/legacy_seed.rs`, `prefs_boot::seed_values`); lookup-native-win.md
- 2026-12-23 perf ẩn: `registry_has_new` bỏ pid đã chết, hết prefetch 5 s; core-serve.md
- 2026-12-23 W9: adb CRLF
- 2026-12-23 W10: Agent data cuộn về đầu khi có kết quả (`AgentDataView::show_note`), Devices Online = `Status::Done` (`vm/devices_caption::connection_status`), Ctrl+K giữ cho terminal, Ctrl+Shift+K mở palette trong terminal; bỏ công tắc `ccm.sound` ở win (không có playback); sheet kit hàng `wrap` cao tự co; clippy core-desk sạch; win-tools.md
- 2026-12-23 W11: updater native nhận chỉ sha256 khi kênh không có khoá (có khoá vẫn cần chữ ký + sha), `update.env.signed`, mảnh feed chỉ ghi `signature` khi đã ký, `buildKeyEnv`; host-core-update.md, dist-native.md
- 2026-12-23 G2b: exe release GUI subsystem (`main.rs`), VERSIONINFO theo `core/version.json` (`build_version.rs`), test `console_spawn.rs` chặn spawn thiếu `CREATE_NO_WINDOW`; win-window.md
- 2026-12-23 Open in Orrery (ngoại lệ 18): `host-core/src/adopt` (kênh `ccm:session-adopt`, 451 kênh), `core-procs/src/stop.rs`, Telegram `oa/oy/on`, phone `session.adopt` (chat+), win rail / header / Inbox / toast / banner (`vm/adopt.rs`, `app/root_adopt.rs`); host-core.md, win-rail.md
