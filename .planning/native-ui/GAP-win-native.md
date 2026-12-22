# GAP: bản Windows native (`apps/win`) còn thiếu gì để bỏ bản Tauri

Soát 18/12/2026, CHỈ ĐỌC code (không build, không test). Master + working tree lúc soát. Nguồn đối chiếu: `apps/web/src/features/*`, `apps/shell/src`, `apps/core/crates/ui-api/src/channels.tsv` (452 kênh). Mức: ĐỦ / MỘT PHẦN / CHƯA CÓ / BỎ (chủ nhân đã bỏ) / KHÔNG RÕ. Cột Thử: T = đã bấm thật trong `wp/WIN-TRY13-report.md` (debug, cách ly), U = chỉ unit / test GPUI, - = chưa ai chạy. "Có code" không có nghĩa đã chạy thử.

Cách đo: kênh `ccm:*` mà `apps/win/src` nhắc tới = 137 / 452 (bản win có thể gọi typed facade không qua chuỗi `ccm:`, nên con số chỉ là gợi ý; mọi dòng dưới đã đọc code xác nhận).

## 1. Nhóm A: chặn việc thay hẳn

| # | Việc | Bằng chứng | Hệ quả |
|---|---|---|---|
| A1 | Bản release dùng thư mục dữ liệu, cổng, keyring của DEV: `ccm-native-win-dev` (Roaming `%APPDATA%`), cổng 4437, keyring `Orrery Win Dev`, từ chối 4317 | `vm/core_env.rs:3-5,13-26` (không có `cfg(debug_assertions)`), `vm/core_source.rs:107-109`, `boot/single.rs:37-41`, `vm/git_process.rs:41` | Hook / statusline của Claude Code đi qua `orrery-bridge` đọc `%LOCALAPPDATA%\ccm` (`core-bridge/src/lib.rs:30-37`): native không nhận event. Mất lịch sử, vault, token Telegram, ghép điện thoại của bản cũ. Prefs UI nằm riêng ở `%APPDATA%\orrery-win\prefs-v1.json` (`vm/prefs.rs:233-237`) |
| A2 | Cài đè lên bản Tauri chưa rõ | `nsis/hooks.nsh:1-2,29-52` chỉ gỡ bản Electron; Tauri cùng `dev.ccm.monitor` + `Orrery.exe` (`apps/shell/tauri.release.json`) | KHÔNG RÕ khoá uninstall / thư mục cài có trùng không. Kiểm: cài thử trên máy sạch + máy đang có Tauri, đọc `HKCU\...\Uninstall\*` và thư mục `%LOCALAPPDATA%\Orrery` trước / sau |
| A3 | Chưa từng dựng, ký, đăng bản native stable | `git tag` mới nhất `v4.1.1`; `scripts/dist-native.mjs` có, cần `ORRERY_UPDATER_PUBKEY_STABLE` + `feed.yml`; TRY13 chỉ chạy debug | Chưa chứng minh `cargo build --release`, NSIS, `latest.json`, auto-update chạy. Phải có 1 bản stable để update từ chính nó |
| A4 | Chưa kiểm thật sau cài | TRY13 mục "CHƯA KIỂM": TSF Telex thật, Quit từ tray, toast OS + trả lời từ toast (`os/reply.rs`, NTF11 chưa test), Open at login, `orrery://` + `agent-monitor://`, hook nhận event thật | Chủ nhân gõ tiếng Việt hằng ngày; thiếu 1 trong các mục này là phải quay lại Tauri |

Quyết định của chủ nhân đã khoá, không cần hỏi lại: không build Tauri nữa, xoá `apps/shell` + `apps/web` vẫn hỏi trước (`DECISIONS.md` mục 2026-12-18).

## 2. Bảng tính năng (đối chiếu bản Tauri)

### 2.1 Monitor, rail, workspace, terminal

| Tính năng | Mức | Bằng chứng | Thử |
|---|---|---|---|
| Rail cây máy > project > worktree > session, menu hàng (ghim, snooze, đổi tên, ghi chú, đóng) | ĐỦ | `features/rail/menu.rs:18-44` | T 1.2 (mở, hiện); menu U |
| Monitor / Quỹ đạo: board, lọc, thẻ, done, compact window | ĐỦ | `features/orbit/*`, `window/compact.rs` | T 1.3 |
| Inbox "Cần bạn", trả lời menu Claude / Codex | ĐỦ | `features/inbox/menu_board.rs`, `menu_ui.rs` | U |
| Workspace: tab, split, kéo, layout lưu, mở lại pane đóng | ĐỦ | `features/workspace/{layout,regroup,pane}.rs`, `features/rail/dnd.rs` | T 6.2 (split, resize, đóng) |
| Terminal: vẽ, chọn / copy, find, marks, link, dán file | ĐỦ | `term/*`, `app/root_drop.rs` | T 6.1 (Unicode SendInput); TSF thật - |
| Launch: template, MRU, account, worktree mới / có sẵn, resume | ĐỦ | `features/launch/model.rs:22-35`, `resume.rs`, `quick.rs` | U |
| Khôi phục layout khi mở lại | ĐỦ | `app/root_restore.rs` | - |
| Chat view cùng session | MỘT PHẦN | `features/workspace/chat.rs:123`; không thấy export / dialog transcript | U |
| Palette Ctrl+K / Ctrl+J, tiền tố `> @ : ;` | ĐỦ | `features/palette/scope.rs`; `#` tìm file "chưa có" (win-tools.md) | T 2.1 |
| Phím tắt: 14 lệnh đã đăng ký nhưng KHÔNG làm gì | MỘT PHẦN | **X4 22/12: còn NO_OP 4 phím `wsSplitDown`, `wsBookmark`, `wsAccountNext`, `wsDropTerm`; các phím khác đã nối.** `app/keymap_cmd.rs:19-34` NO_OP: wsSplitDown, wsShareMode, wsRecent, wsOutline, wsUsages, wsBookmark, wsNavBack, wsNavForward, wsJumpSource, wsShowDiff, wsNotes, wsGroupAdd, wsAccountNext, wsDropTerm | U |
| Đổi phím tắt (rebind) | CHƯA CÓ | `ui/kit/keycapture.rs` không ai dùng; trang Shortcuts chỉ liệt kê (`settings/pages.rs:145`) | - |
| Queue, ghi chú, picker prompt, plan board, ctx meter, perm advisor, handoff, compact, clash | ĐỦ | `features/agent/{queue,notes,picker,plan,context,prefill}.rs`, `vm/clash.rs`, `vm/ctx_meter.rs` | U |
| Limit resume chip, attachments panel, handoff-move dialog, overlap chip, session tools sheet | ĐỦ (W4 soát 21/12: đã có từ Round 10) | `features/agent/{prefill,session}.rs`, `vm/resume.rs`, chip LIM ở `workspace/agent_bar.rs`; mac không có dialog handoff-move riêng | - |
| Turn review + commit footer; checkpoints (take / revert / hunk) | MỘT PHẦN (W4: thêm nút Tạo checkpoint `cp-take`) | **R2 / X5 22/12: `cp-set`, `cp-revert-hunk` đã có; còn checkpoint so với cây làm việc (core chưa hỗ trợ).** `features/agent/turn.rs` gọi `cp-state` / `cp-diff` / `cp-restore` / `cp-take`; còn thiếu `cp-set`, `cp-file-diff`, `cp-revert-hunk` (cần hunk UI trong Changes, gói W2) | U |
| Secret guard (commit, push, diff) | ĐỦ | `features/changes/secret.rs`, `vm/secret_guard.rs` | T 2.5, 4.1 |
| DeepSeek | BỎ | gỡ hẳn theo chủ nhân 22/12 (`.planning/PLAN-remove-deepseek.md`) | - |
| Heavy chip / Interrupted banner / Sleep card / Console + Job popover / hover file | MỘT PHẦN (W4 21/12) | Heavy = chính sách flush của core (`core-vm::client::flush`, hidden 1000 ms / heavy 300 ms), bản mac cũng không có chip; Sleep = `ccm:awake-*` đã ở Settings General; Interrupted = status span `interrupted` đã ở Quỹ đạo. Job nền: popover W3. Chưa làm: Console, nhãn job, hover file (mac không có) | - |
| Share mode (ẩn nội dung khi chia sẻ màn hình) | MỘT PHẦN (W4 21/12) | `vm/share.rs` (`ShareBackend`, `CoreShare` -> host-core `services().set_share`, global `ShareLink`), chip statusbar, `share_banner`, lệnh palette `Command::ShareMode`, mask tiêu đề cửa sổ; toast / thông báo core mask sẵn. S1: tên session ở rail / menu / header pane / chat / clash đã che, khoá đổi tên khi share. Phím `wsShareMode` đã chạy `Command::ShareMode` | - |
| Office 3D, Agent Map / Quỹ đạo kiểu cũ, Browser pane | BỎ | `DECISIONS.md` C1; 2026-12-15 "Hoàn tất bỏ webview" | - |

### 2.2 Git, Files

| Tính năng | Mức | Bằng chứng | Thử |
|---|---|---|---|
| Changes: stage / hunk, commit, amend, stash, conflict, tự tải lại | ĐỦ | `features/changes/*`, `vm/git_write.rs` | T 4.1, 4.3; 4.2 lỗi (FIX16 đã sửa, chưa nhìn); discard / amend / F7 - |
| Git Log: refs, fetch, push xem trước + chặn secret, branch, stash | ĐỦ | `features/gitlog/{refs,push,branch,stash}.rs` | T 2.1-2.9; FF / tag / compare - |
| Review with Codex | ĐỦ (S2 22/12) | Card Inbox, pill + mục menu ở header pane, nút icon ở header ChangesPane (`features/changes/review.rs`, cwd = repo đang xem; chỉ tắt khi không có thay đổi, thiếu `codex` thì tooltip cảnh báo). Diff 2 cột: thêm wrap (hàng ghép) và ghi chú theo dòng; chọn chữ + copy theo cột đã có từ WIN-SPLITSEL | - |
| PR panel, tạo / merge PR, CI chip, toast CI, mở issue | CHƯA CÓ | rg `gh-pr|gh-ci` = 0; chỉ `gh-accounts` ở `vm/git_remote.rs:14-16` | - |
| Quản lý worktree (menu, merge, cleanup, compare, sweep, checklist) | CHƯA CÓ | 10 kênh `wt-*` không dùng; chỉ tạo lúc launch | - |
| Local history, so text, so 2 agent / keep, blame, image compare | MỘT PHẦN (S3 22/12) | **X5 22/12: so text tự do và so hai worktree / lấy file đã có (`features/compare/`).** Có: local history (xem, so 2 bản, khôi phục 1 confirm), blame, so ảnh HEAD với file đang có (`features/files/filehist/`, `features/changes/pics/`, `win-files.md`). Core không trả nguồn của bản lưu; SVG giữ diff chữ. Chưa làm: so text tự do, so 2 agent / keep | - |
| Files: viewer md / json / yaml / ảnh / svg / quyền thư mục | ĐỦ | `features/files/*`, `settings/access.rs` | T 3.1-3.6 |
| Files: explorer, quick open, tìm chữ, TODO | ĐỦ | `features/files/explore.rs`, `features/quickopen/*` | U |
| Files: sửa / lưu, tạo / đổi tên / xoá file, minimap, HTTP panel, outline | ĐỦ PHẦN LỚN (W5 21/12) | `features/files/{edit,entry,outline,http}*.rs`, `tests/files_w5*.rs`; R2 22/12 đã thêm F12 / Shift+F12, split markdown, nhớ env HTTP, request ở dòng con trỏ, problem bar (thiếu nguồn dữ liệu); còn thiếu: JSON tree cho body, menu chuột phải ở vùng trống cây | - |

### 2.3 Công cụ (Run, Devices, Disk, Usage, History)

| Tính năng | Mức | Bằng chứng | Thử |
|---|---|---|---|
| Run: detect, chọn config / device, start / stop / reload, log, crash, release build + send + board | MỘT PHẦN | **X6 22/12: thêm nhập config, kiểm bản build + lịch sử, so hai APK (`win-run-build.md`).** `features/run/view.rs:97-195`, `release.rs:107-340` | U |
| Run: XONG PHẦN LỚN (W11 21/12): sửa config + env (mask), dialog .env check, i18n scan, release (preflight xanh + confirm mới build). R3 (22/12): history ghim / xoá (1 confirm), toolchain + SDK dự án (confirm), scripts (dán, không Enter), libs (đọc file, tra phiên bản + lỗ hổng, nhờ agent nâng cấp), APK offer (chỉ khi bấm). S5 (22/12): release-check chỉ đọc + shots max 3 thiết bị (biến thể qua `dev-variant`). Còn: `release-mark` / `-verify` / `-remember`, shots kèm build + cài, dialog strings riêng (phần dịch nằm ở i18n scan) | 20 kênh `run-*` + `release-*` + `build-*` + `env-check` không dùng | - |
| Preview Layout / Drawable / Flutter: XONG PHẦN LỚN (W11 21/12): sheet Layout + Drawable (`layout-render` / `drawable-render`, tải kit có confirm), sheet Flutter (`fwp-*`). R3 (22/12): PNG vẽ ngay trong sheet (tải 127.0.0.1 + giải mã ngoài UI thread, `Step::Fetch`), chọn device / sáng-tối / locale; `layouts-*` là workspace layouts, đã có ở `features/launch/layouts_view.rs`. Còn: chọn style theme (`@style/...`), tự mở từ Files | 9 kênh `layout-*` + `drawable-render` không dùng | - |
| Devices: danh sách, AVD, connect / pair, QR, perf, chụp / ghi / uidump, UI set | MỘT PHẦN | **X1 22/12: thêm alias, tìm và nối Wi-Fi.** `features/devices/{view,qr,perf,tools}.rs` | U |
| Devices: cài APK, files, app data, kích thước APK, mở app, gỡ, reverse | MỘT PHẦN | **X1 22/12: thêm DB / prefs của app, xoá dữ liệu app.** W7 21/12: nút Cài APK mỗi máy + "Cài APK vào máy đã chọn" (`apk-pick` -> `apk-analyze` lấy package / version / size -> 1 thẻ xác nhận có tên + serial + package -> `dev-install` tuần tự, lỗi map `unauthorized/signature/storage/abi/downgrade...`); sheet File trên máy (`devfs-list/mkdir/delete/pull/push/cancel`, tiến độ `devfs-progress`, xoá / ghi đè do core hỏi 1 lần); sheet App data (`appdata-list/export/import`, core hỏi 1 lần). Còn: mở app (`dev-launch`), gỡ, reverse, `dev-pkg-version`, xem DB / prefs (`appdata-db-*`, `appdata-prefs-*`), card `apk-analyze` / `apk-compare` riêng, alias, `dev-variant`, logcat | T |
| Disk: quét, bản đồ, tìm, xoá, clean, dupes, apps + leftovers, move, snapshot, lịch | ĐỦ | `features/disk/{view,clean,more,snap}.rs` | U |
| Disk: organize, sunburst, dọn agent data, badge | MỘT PHẦN | **X3 22/12: thêm nguồn, rules, rác; Agent data strip / move / undo / xoá bản gốc.** W7 21/12: Organize (`organize-state/settings/plan/run/undo`: nguồn, kế hoạch loại trừ từng file, chạy có confirm, lịch sử + hoàn tác, đổi mode, bật auto có confirm), Agent data (`agentdata-scan/clean`, core hỏi xác nhận, chọn nhóm cleanable + tuổi 0/7/30/90), Sunburst 2 vòng (`vm/sunburst.rs`, `kit/sunburst.rs`, mode thứ 3 ở Disk). Còn: sửa rules / kinds, thêm / bỏ nguồn, `organize-junk`, `agentdata-strip/move/undo/delete-original/discard`, badge | T |
| Usage: tổng, ngày, model, project, limit | MỘT PHẦN | W7 21/12: chọn project (chip, lọc tổng / ngày / model; limit vẫn cả tài khoản), bảng project sắp xếp được (token, message, ngày hoạt động, lần cuối). Còn: rhythm (core chưa có dữ liệu theo giờ, không ước tính), dialog giới hạn gói | T |
| History: heatmap, thống kê tool, gần đây | MỘT PHẦN | **X2 22/12: thêm tìm prompt, timeline, tool chưa dùng, session đã kết thúc, CSV.** W7 21/12: Recap ngày / tuần dùng `core_vm::derive::recap::build_recap` (token, so kỳ trước, ngày, model, project; không hiện chi phí), ô tìm session trong 60 gần nhất. Còn: tìm prompt toàn lịch sử, timeline, tool chưa dùng (`unused_items` cần inventory từ G8), xuất CSV recap, feed session đã kết thúc | T |
| Resources, DevTools, cảnh báo cổng trùng, quota ETA | ĐỦ | `features/resources`, `features/devtools`, `vm/quota.rs`, `features/statusbar/view.rs:50` | U |
| Diagnostics dialog, Activity dialog, footer sys chip, CLI version chip | KHÔNG RÕ | rg 0; kiểm: mở bản Tauri xem còn dùng không | - |
| QA Lab (crash watch, QA case, scenario), Pipeline board | KHÔNG RÕ | không có trong SPEC native (`SPEC-0*` chỉ nhắc 1 lần); `qa-*` 20 kênh không dùng | - |

### 2.4 Settings và tích hợp

| Tính năng | Mức | Bằng chứng | Thử |
|---|---|---|---|
| General, Workspace, Notify, About, Data (xuất backup), Access, Prompts | ĐỦ | `settings/page_general.rs`, `page_workspace.rs`, `page_notify.rs`, `pages/about.rs`, `page_more.rs:148-177` | T 5.1-5.3 |
| Appearance: 30 theme, font terminal, mật độ rail | MỘT PHẦN | W6 21/12: thêm nhóm Theme tuỳ chỉnh (`settings/custom_theme.rs`, `vm/custom_theme.rs`, qua token `ui-base` `ThemeInputs`); còn palette ngẫu nhiên | - |
| Telegram: bật / tắt, gửi thử | MỘT PHẦN | `page_notify.rs:47-51`; thiếu token, ghép, nhóm, topic, route, template, nhận lệnh | - |
| Remote điện thoại: bật, QR ghép, danh sách, thu hồi | MỘT PHẦN | `page_remote.rs:61-126`, `pair_qr.rs`; thiếu relay, push, guard, access log, role, share link, APK | - |
| Accounts: chọn account Claude / Codex | MỘT PHẦN | `page_more.rs:73-85` (chữ "set.accounts.addLater"); thiếu thêm, đăng nhập lại, xoá | U |
| GitHub accounts, capture dir | MỘT PHẦN | `page_more.rs:84-142` (github_card 84, capture_card 129) chỉ đọc; thiếu thêm / mặc định / xoá, đổi thư mục | - |
| Extensions + Hooks (cài, MCP, đăng nhập, hooks bật / tắt / thử) | MỘT PHẦN | W6 21/12: `features/extensions/` (hooks list + bật / tắt + thử có che secret, trạng thái CLI + plugin + MCP, chỉ đọc) nằm ở trang Tích hợp; còn cài / gỡ plugin, đăng nhập MCP, `ext-source` | - |
| Onboarding tour, setup checklist | XONG BẢN ĐẦU | W6: `features/onboarding/` (tour 3 bước + checklist notify / toast / statusLine / hooks), tự mở lần đầu qua `Root::offer_intro`; còn chip "Setup: n left" ở statusbar | - |
| Update: kiểm, tải, cài, bỏ qua, tự động | ĐỦ | `settings/update_view.rs:12-195`, `host-core/src/update.rs` | - |
| What's new, Tips | MỘT PHẦN | W6: What's new (`features/onboarding/whats_new.rs`, 3 bản mới nhất, mở khi nâng bản, nút ở trang Giới thiệu); S5: Tips (`app/tips.rs`; chưa có tip tab / focus) | - |
| Backup khôi phục, bug report, capture shot, statusline bật / tắt | MỘT PHẦN | W6: backup restore (chọn file, chọn mục, 1 hộp xác nhận có tên file), bug report (che secret trước khi lưu zip), statusline + hooks bật trong checklist; còn capture shot | - |
| Nhập prefs UI từ bản Tauri (theme, ghim, layout, queue) | ĐỦ code | `boot/first_run.rs::import_prefs` (lần mở release đầu, sau `facade::prepare`) -> `host_core::prefs_boot::import_into`, đọc `webstorage-export.json` rồi LevelDB WebView2 `ccm\shell-webview\EBWebView\Default\Local Storage\leveldb`; dấu `imported` trong `prefs.json`; key native đã đổi giữ nguyên; chưa kiểm LevelDB thật | - |
| Ghép desktop - desktop (SPEC-11) | CHƯA CÓ | WP-11.* '-'; KHÔNG có ở bản cũ, không chặn việc thay | - |

### 2.5 Vỏ hệ điều hành (phần của `apps/shell`)

| Tính năng | Mức | Bằng chứng | Thử |
|---|---|---|---|
| Tray (icon theo trạng thái, hàng chờ, compact, login, log, quit) | ĐỦ code | `os/tray_menu.rs:3-8`, `os/win/tray.rs` | Quit - |
| Toast WinRT + AUMID + badge taskbar + nháy | ĐỦ code | `os/win/toast.rs`, `os/badge.rs`, `os/attention.rs` | - |
| Deep link `orrery://` và `agent-monitor://` | ĐỦ code | `os/deeplink.rs`, `boot/tauri_compat.rs:25-35`; chỉ ghi HKCU ở release | - |
| Autostart + tự sửa khi đổi đường dẫn | ĐỦ code | `os/autostart.rs`, `os/win/autostart.rs` | - |
| Single instance, chặn khi Tauri đang chạy | ĐỦ code | `boot/single.rs:104-105,335`, `boot/tauri_compat.rs:49-50` | - |
| Đóng X = ẩn xuống tray | ĐỦ | `window/close.rs` | T 7.2 |
| MCP `orrery`, bot Telegram, host điện thoại, Disk | ĐỦ ở core | chạy trong process qua `host-core` (`mcp.rs`, `remote/`, `workspace/service/telegram.rs`); win không tự gắn `WorkspaceHost` mà dùng `RoutedWorkspace::for_core` (`core.rs:178`) | - (KHÔNG RÕ chạy được trên win) |
| Chụp màn hình (`capture-*`), chọn thư mục / file kiểu shell | KHÔNG RÕ | dùng `host/bridge.rs` `pick`; kiểm tay | - |

Số liệu tổng: mục 5.

## 3. Cài và dùng như app hằng ngày

| Mục | Mức | Ghi chú |
|---|---|---|
| Bộ cài NSIS | MỘT PHẦN | `Packager.toml` + `scripts/dist-native.mjs` có; đóng gói `Orrery.exe`, `orrery-core.exe`, `orrery-bridge.exe`, APK remote, gradle init. Chưa chạy bản stable (A3), cài đè Tauri chưa rõ (A2) |
| Tự khởi động | ĐỦ code | giữ giá trị `Run\Orrery` cũ qua cài lại (`hooks.nsh` POSTINSTALL). Chưa thử (A4) |
| Icon + tray | ĐỦ code | `apps/win/app.ico`, `assets/tray` 48 PNG. Thử tray - |
| Update | MỘT PHẦN | minisign + sha256 + feed GitHub (`host-core/src/update/*`); cần bản stable đầu tiên + khoá (A3) |
| Đọc cài đặt / dữ liệu bản cũ | ĐỦ code | G1 + G4 xong (WIN-DATA17, WIN-FIRSTRUN19, W3 21/12); cần kiểm trên Windows thật |
| Chạy một bản | ĐỦ code | chặn khi Tauri đang chạy: Tauri phải thoát hẳn trước khi mở native |
| Cổng 4317 / hook Claude Code | ĐỦ code | release: `vm/core_env.rs` `Identity::Real` = `%LOCALAPPDATA%\ccm`, 4317, keyring `Orrery`; dev / test / e2e = `%APPDATA%\ccm-native-win-dev`, 4437, `Orrery Win Dev`; test `core_env/tests.rs`, `tests/data_release.rs` |
| Cờ cách ly dev (`CCM_DATA_DIR`, `ORRERY_WIN_PREFS_DIR`) | ĐỦ | giữ nguyên cho test, chỉ đổi mặc định của release |

## 4. Thứ tự và gói việc (mỗi gói một agent)

Vùng file lấy từ `SPEC-12-orca-parity.md` mục 2 (OP1..OP10). Gói nào chạm vùng OP thì chờ OP đó commit.

| Gói | Việc | Vùng file | Phụ thuộc | Cỡ | Song song với OP |
|---|---|---|---|---|---|
| G1 DATA-REAL (A1) | XONG (WIN-DATA17 `54cce906`, soát lại W3 21/12): release dùng `%LOCALAPPDATA%\ccm`, cổng mặc định, keyring `Orrery`; dev giữ nguyên; thêm test; kiểm `orrery-bridge` + `instance.json` tìm thấy native | `vm/core_env.rs`, `boot/single.rs`, `vm/git_process.rs`, `tests/core_host.rs` | không | S | Có (ngoài vùng OP) |
| G2 INSTALLER (A2, A3) | **CODE XONG 18/12 (`2bd6014e`), đã build thử `Orrery_Setup_5.0.0.exe`; còn cài đè thật, ký, feed (`HANDOFF-2026-12-22-1605-win.md`).** thử cài đè Tauri trên VM, thêm gỡ / nhận bản Tauri vào `hooks.nsh`, chạy dist-native thử, feed, khoá | `apps/win/nsis/`, `Packager.toml`, `scripts/dist-native*.mjs`, `.github/workflows` | G1 (cùng tên thư mục dữ liệu) | M | Có |
| G3 QA-THẬT (A4) | chủ nhân cài bản stable thử, đi checklist: Telex TSF, tray quit, toast + trả lời, login, deep link, hook thật, mở dữ liệu cũ | `docs/qa/`, kịch bản `apps/e2e-native/scenarios` | G1, G2 | M | Có, nhưng nên sau OP3 để khỏi chụp lại |
| G4 PREFS-IMPORT | XONG (WIN-FIRSTRUN19 `1dd47f5a`; W3 21/12 sửa test đỏ trên mac: nền tảng nguồn cố định `LEGACY_PLATFORM = Windows`): đọc localStorage Tauri (`prefs_boot`) sang `prefs-v1.json`: theme, ghim, layout, queue, phím | file mới `vm/prefs_import.rs`, `boot/`, nối ở `window/main_win.rs` | G1; chờ OP3 (`window/`) và OP5 (`vm/prefs.rs`) | M | Sau OP3, OP5 |
| G5 KEYS | làm 14 phím NO_OP, hộp đổi phím dùng `kit/keycapture.rs` | `app/keymap_cmd.rs`, `app/root_ops.rs`, `features/settings/pages.rs` | OP3, OP8 | M | Sau OP3, OP8 |
| G6 SETUP-A | XONG (W9 21/12): (S1: quiet / tổng kết ngày / brief Telegram xong) accounts thêm / đăng nhập lại / xoá / chọn, Telegram wizard (token keychain, ghép đôi, bật, gửi thử), GitHub accounts (thêm / mặc định / xoá); token qua ô `secret` và core keychain. R4 22/12: Telegram route theo project (chọn thư mục + link topic, bỏ), tạo topic trong nhóm forum (Tìm nhóm), mẫu trả lời (thêm / bỏ, max 8). DeepSeek: chủ nhân bỏ khỏi gói (không forward `ccm:deepseek-event`, không check-update). Còn: Telegram quiet / summary / brief, QA tay trên Windows | `features/settings/` (trang mới), `vm/` mới | OP8 | L | Sau OP8 |
| G7 SETUP-B (W10 21/12: XONG PHẦN LỚN: phone + role (hạ ngay, nâng 1 confirm) + thu hồi / thu hồi tất cả, access log + "Không phải tôi" + bỏ chặn, relay bật (wrangler login hoặc token clipboard, chọn account) / tắt / cập nhật / huỷ, push bật / tắt + thử từng phone, share link (pane + 30 phút đến 24 giờ, URL hiện 1 lần, thu hồi), APK card (chọn / mặc định / link LAN 1 lần + QR); `.code_index/win-remote.md`. R4 22/12 XONG: tin cậy + chặn tay CIDR (validate như core, chặn 1 confirm, TTL), đổi tên phone, Kiểm tra LAN / relay / push, keep awake, cài push (2 file Firebase qua dialog, đọc ngoài UI thread) + gỡ push 1 confirm, Tắt và xoá Worker (confirm native của core). Còn: Include content từ desktop (core chưa có lệnh, `remote-push-device` chỉ nhận `on`), URL tải APK ngoài (`install url`), gửi APK đã build cho phone (`remote.offerFile` chỉ qua MCP), QA tay trên máy thật) | Remote relay / push / guard / access log / role / share link / APK card | `features/settings/remote_*`, `vm/remote_*` mới | OP8 | L | Sau OP8; song song G6 nếu tách file |
| G8 SETUP-C (W6 21/12: XONG PHẦN LỚN; R4 22/12: palette ngẫu nhiên, cài / gỡ plugin catalog + đăng nhập MCP 1 confirm, chip "Setup: n left" (nối ở `app/root_intro.rs`, bấm mở Tour). S5: Tips theo phím tắt ở `app/tips.rs`) | Extensions + hooks, onboarding + checklist, What's new, bug report, backup restore, theme tuỳ chỉnh, palette ngẫu nhiên | `features/{extensions,onboarding}/` mới + settings | OP8 | L | Thư mục mới làm trước được, nối vào Settings sau OP8 |
| G9 GIT-REMOTE (S1: nhận `ccm:gh-event`, chip + panel CI cập nhật ngay; W8 21/12: XONG PHẦN LỚN: PR panel, merge PR, chip CI, Issue list + chi tiết, worktree list + merge ff / squash + xoá + sweep, gắn header ChangesPane; confirm do core 1 lần. R1 22/12 XONG: tạo PR (form title / body / base, nút Tạo là confirm duy nhất), log job CI, watch CI nền khi pending (`gh-ci watch` / `unwatch`), xoá nhánh PR đã đóng (`deleteBranch`), Esc đóng popover, tạo worktree mới, `wt-diff`, UI `wt-config` / `wt-suggest` / `wt-approve`, chip CI ở hàng worktree rail. Sửa review: core confirm `ghCreate`, `deleteBranch` tự kiểm, tìm PR đã đóng, chip rail ở `features/rail/ci_chip.rs`. Còn: board CI chưa cập nhật từ event watch của core (win chưa có `gh-event`; core chỉ phát `ci.done` cho host toast); nhận event `gh-event` / `ci.done` của core (toast do host), mục menu chuột phải rail riêng cho PR / worktree (hiện dùng "Xem thay đổi"), chip CI rail chỉ có cho nhánh đã mở trong Changes, body PR là ô 1 dòng, `wt-cleanup run` chưa gọi) | PR panel, tạo / merge, CI chip, issue; worktree menu + merge + cleanup + sweep | `features/{gitremote,worktree}/` mới; nối rail + changes | OP4, OP6 để nối | L | Thư mục mới song song, nối sau |
| G10 FILES-EDIT | XONG PHẦN LỚN (W5 21/12): nút Sửa / phím E, Ctrl+S (Cmd+S trên mac) ghi qua `ccm:file-write` với `expectedMtime` (core giữ BOM + line ending), dirty + hộp Lưu / Bỏ / Huỷ khi rời file, conflict (Nạp lại / Ghi đè) khi file đổi trên đĩa, chặn file không phải UTF-8 / quá lớn (`edit_block`); tạo / đổi tên / xoá vào thùng rác (1 confirm) qua toolbar, menu chuột phải, `shift-F6`, Delete; outline (`core_vm::editor::outline`), minimap trong editor, HTTP panel (`core_vm::http_file` + `ccm:http-send`). R2 (22/12) thêm: F12 (tìm khai báo = `declaration_query`) / Shift+F12 (usages = tìm nguyên từ) qua Search tab, split markdown (preview sống cạnh editor), nhớ env HTTP theo thư mục (`prefs.ccm`), tô request ở dòng con trỏ, problem bar + F8 / Shift+F8 (banner trong editor, API `set_problem_runs`). S4 (22/12): problem bar có nguồn từ Run (lỗi core parse, run custom quét log), dùng được ở viewer, đánh dấu lỗi ở gutter, F12 / Shift+F12 ở viewer, autosave theo pref (mặc định tắt). Còn: lỗi từ `ccm:check-run` / terminal chưa vào problem bar (win chưa có nút chạy check). Đóng tab / đổi layout / thoát app khi còn chữ chưa lưu thì hỏi hoặc lưu trước. | `features/files/`, `ui/kit/{code_editor,editor_*}.rs` | OP7 | L | Sau OP7 |
| G11 RUN-FULL (W11 21/12 + R3 22/12: XONG PHẦN LỚN: config edit + env mask, `.env` check, i18n scan, release preflight + build, preview Layout / Drawable / Flutter + PNG trong sheet, history, toolchain, scripts, libs, APK offer; S5: release-check + shots (chụp màn đang hiện, chưa build / cài); xem mục 2.3 hàng Run / Preview) | dialog env / i18n / strings / scripts / libs / release, config edit, history, toolchain, preview Layout / Drawable / Flutter, shots, APK offer | `features/run/` + `features/preview/` mới | OP9 | L | Preview mới làm trước; Run sau OP9 |
| G12 DEVICES-DISK-REST | XONG PHẦN LỚN (W7 21/12): devices cài APK + file + app data, disk organize + agent data + sunburst, usage chọn project + bảng, history recap + tìm session. Còn xem mục 2.3 cột "Còn:" | `features/{devices,disk,usage,history}/` | OP9 | L | Sau OP9 |
| G13 AGENT-GAPS | XONG PHẦN LỚN (W4 21/12): limit resume, attachments, session tools đã có từ Round 10; thêm share mode, Review ở header pane, nút Tạo checkpoint. Còn: (S1 22/12: mask tên ở mọi bề mặt xong, S2: nút Review trong ChangesPane xong). R2 (22/12) thêm: `cp-revert-hunk` (sheet Turn review chế độ cặp before / after, nút Hunks, 1 confirm) và `cp-set` (nút Bật / Tắt checkpoint, 1 confirm). Còn: `cp-revert-hunk` cho chế độ "checkpoint mới nhất so với cây làm việc" (core `cp-file-diff` cần 2 id checkpoint), popover job nền Claude đã có (W3); còn Console của Browser pane (không có nguồn) và nhãn job người dùng gõ (`JobPopover.vue` cũ) | `features/{agent,workspace}/` | OP5 | M | Sau OP5 |
| G14 SOAK | RAM, CPU ẩn, 6 pane 1 giờ (chủ nhân hạ từ 8 giờ, 22/12), bench | `apps/e2e-native/perf/` | G1 trở đi | M | Có, ít file |

Thứ tự đề xuất: G1 -> G2 -> G3 (xong mới bỏ được Tauri nếu chủ nhân chấp nhận thiếu nhóm B, dùng bản cũ cho phần thiếu qua git / editor ngoài) -> G4, G5 -> G6, G7 -> G10, G9 -> G8, G11, G12 -> G13 -> G14.

Nhóm B (cần, dùng tạm được): G4 (nhập prefs, tạo lại tay được), G5, G6, G7 (nếu Telegram / điện thoại đã cấu hình từ bản cũ thì vẫn chạy sau G1), G9 (dùng `git` / `gh` ngoài), G10 (nút "Open in external editor" đã có, TRY13 3.7 chưa kiểm), G11, G12.
Nhóm C (phụ): G8 phần onboarding / What's new / theme tuỳ chỉnh, G13 phần share mode, heavy / sleep, Pipeline board và QA Lab (KHÔNG RÕ), ghép desktop (SPEC-11, không có ở bản cũ).

Nợ có sẵn từ báo cáo trước, cần soát lại sau G3: TRY13 MED-1 (Changes tự tải lại, FIX16 sửa nhưng chưa nhìn), LOW-1 hộp xác nhận native sai ngôn ngữ (`notify.json` mặc định `vi`), LOW-2 tab Staged trống không có thông báo, LOW-3 `cmd.exe` không đổi tên tab; ảnh chưa ai nhìn: `.jin/shots-op1/`, `.jin/shots-fix12/`, `.jin/shots-filesel14/`.

## 5. Con số

Đếm theo dòng bảng mục 2 (mỗi dòng gộp vài tính năng nhỏ): ĐỦ 25 (19 ĐỦ + 5 ĐỦ code + 1 ĐỦ ở core), MỘT PHẦN 13, CHƯA CÓ 18, BỎ 1, KHÔNG RÕ 4. Tổng 61 dòng; 11 dòng có chữ T (đã bấm thật ít nhất một phần).

## 6. `wp-status.json` đã cũ (không sửa file đó)

Code cho thấy đã có, nhưng status còn `-` / `partial` / trống:

| Gói | Status ghi | Thực tế |
|---|---|---|
| WP-05.9, WP-05.11 | `-` | `app/root.rs`, `app/settings_win.rs`, `ui/keymap.rs`, `app/keymap.rs` có |
| WP-08.P4.5/6/7/9 | partial | orbit, compact, rail, inbox có; TRY13 1.2-1.4 |
| WP-08.P4.8, P4.18, P4.21, P4.24 | `-` | `features/rail`, `features/statusbar/view.rs:50`, `features/inbox/view.rs` có |
| WP-08.P5.7, P5.9, P5.11 | `-` | `features/workspace/{layout,pane,view}.rs`, `term/find.rs`, `term/marks_strip.rs` có; P5.10 partial thành đủ phần launch |
| WP-08.P6.6, P6.7, P6.8 | `-` / partial | `features/files/{explore,view}.rs`, `features/quickopen` có. P6.9 (editor) vẫn đúng là chưa làm |
| WP-08.P7.4, 7.6, 7.8, 7.11 | partial | Changes / Git Log chạy thật (TRY13 2.x, 4.x) |
| WP-08.P7.13, P7.18 | `-` | `features/gitlog/{refs,push,branch,stash}.rs`, `vm/comments.rs` có. P7.14, 7.15, 7.16 vẫn đúng là thiếu |
| WP-08.P8.4 đến P8.10, P8.13, P8.14 | `-` | `features/palette`, `features/agent/*`, `workspace/chat.rs` có; P8.11 chỉ secret guard |
| WP-08.P9.3 | `-` | `features/run` có (P9.4 đến P9.7b vẫn thiếu) |
| WP-08.P10.3, P10.4, P10.13 | `-` / partial | `features/settings/*`, `update_view.rs` có; P10.6, 10.8, 10.9 mới một phần |
| WP-08.P11.3 đến P11.6, P11.10, P11.11 | `-` | `features/disk/*`, `resources`, `devtools`, `vm/quota.rs` có; P11.5 thiếu organize, P11.7 thiếu sunburst |
| WP-10.5 (done) | done | thiếu xử lý cài đè Tauri trong `hooks.nsh` (A2) |
| WP-10.9 (done) | done | win không gọi `prefs_boot` (mục 2.4) |
| 7 gói không có trường `s` | trống | gồm WP-03.S3, WP-07.0, WP-09.0, WP-10.4, WP-08.P8.4, WP-08.P10.3, WP-08.P10.4: điền lại |

## 7. Chưa soát

- Chi tiết bên trong từng view đã có (ví dụ Disk 5 màn con, Orbit thẻ, Workspace pane overview): chỉ xác nhận có file và có gọi kênh, chưa đối chiếu từng nút với web.
- Terminal: render, chọn chữ, link OSC 8, bookmark: dựa vào TRY13 + index, chưa đọc `term/`.
- `apps/shell/src` phần `guest.rs` (share link chỉ đọc F18), `capture.rs`, `folder_pick.rs`, `wake.rs`: chỉ ghi KHÔNG RÕ / ĐỦ theo core, chưa đọc từng hàm.
- Android Compose / mac, E2E native, i18n (en + vi đủ chuỗi cho mọi màn mới), a11y (Narrator), đa màn hình / DPI.
- Cách kiểm nhanh các KHÔNG RÕ: `rg -n "<từ khoá>" apps/win/src`; xem lại chức năng ở bản Tauri đang cài trước khi quyết bỏ.
