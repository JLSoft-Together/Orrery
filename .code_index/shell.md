# shell: vỏ Tauri `apps/shell`

Cargo workspace riêng (`apps/shell/Cargo.toml`, target `apps/shell/target`), link `core-serve`, `core-desk` bằng path. Đường vào `apps/shell/src/main.rs`.

## Khởi động

1. `apps/core/crates/host-core/src/config.rs::ShellConfig` (từ WP-01.1 ở `host-core`; vỏ `apps/shell/src/config.rs` chỉ re-export + `APP_VERSION`; app key ngẫu nhiên 32 byte, cổng; bản debug mặc định 4419 + data `%TEMP%/orrery-shell-dev`).
1b. `host_core::HostCore::prepare` (WP-01.2) giữ cấu hình, appearance, ask table, cờ, hook dừng; `apps/shell/src/state.rs::Shell` giữ `core` (không `Deref`); `setup` gọi `attach(TauriUi, ShellKind::Page(PageWorkspace))` (`apps/shell/src/tauri_ui.rs`, `page_workspace.rs`). Chi tiết `host-core.md`.
2. `HostCore::start_serve` (`apps/core/crates/host-core/src/serve.rs::Serve`, WP-01.5) chạy `core_serve::run_embedded` cùng process, picker từ `apps/shell/src/folder_pick.rs` (`/health` đã trả lời thì báo `PortInUse`, không chạm app khác).
3. `apps/shell/src/desk.rs` dựng `Desk::standard`, `HostCore::boot_run` (`host-core/src/lifecycle.rs`), `host_core::episodes::start` (hook vỏ `desk.rs::start_episodes`), `HostCore::start_mcp` (chạy trong `setup` trước `window::create_main`, nên pane không resolve trước MCP). `HostCore::mcp_link` thử start lại nếu lần trước lỗi (`retry_due`, cách nhau 5 s); `host-core` `pty/host.rs::resolve_with` ghi lại `orrery-mcp.json` nếu file bị xoá, gắn shim cho cả pane agent (`shim` từ web = `settings.agentShim`), thêm loopback vào `NO_PROXY`. Port MCP đổi mỗi lần mở app là đúng: core-pty thoát khi stdin EOF (`core-pty/src/server.rs:64`), mọi pane resolve lại với port + token mới.
4. `apps/shell/src/window.rs::create_main` mở `http://127.0.0.1:<port>/?k=<key>` (core-http đổi sang cookie), `init_script` nạp shim + `header.js` + `webview.js`.
5. Close cửa sổ chính = ẩn vào tray (`tray.rs`); thoát thật qua `tray::quit` -> `HostCore::confirm_quit` -> `exit_now` (before_stop: disk stop + `clean_desk`).
6. Tray chờ bạn: web gửi `ccm:tray-waiting` -> `HostCore::tray_waiting.set` (`host-core/src/tray_waiting.rs`) (max 8 dòng, 60 ký tự) -> `tray::refresh` dựng lại menu + tooltip; bấm dòng `wait:<terminal>` -> `host_core::tray_waiting::open` (`WorkspaceHost::focus_terminal`, hụt thì `ccm:select`).
7. Icon tray theo trạng thái (v115 U4): payload thêm `running` + `errors` (`trayWaiting.ts::trayCounts`); `apps/core/crates/host-core/src/tray_state.rs` (resolve Lỗi > Cần bạn > Đang chạy > Rảnh, `Gate` đổi icon tối đa 1 lần/giây, tooltip), `tray_icons.rs` (include_bytes PNG), `apps/core/crates/host-core/src/tray_state/theme.rs` (taskbar sáng/tối từ registry, mac = Mid); asset `apps/shell/icons/tray/`, sinh bằng `scripts/gen-tray-icons.py`.

## File chính

| File | Vai trò |
|---|---|
| `apps/shell/src/ccm.rs::ccm` | command duy nhất cho trang: `ccm(channel, args)`, chỉ webview cùng origin app |
| `apps/shell/shim/preload.ts` | nguồn shim `window.ccmDesktop` (bundle bởi `scripts/gen-desk-shim.mjs` thành `apps/shell/src/shim.js`) |
| `apps/core/crates/host-core/src/agent_env/shim.rs` | nhúng shim vào init script |
| `apps/shell/src/header.js` | nút min / max / close tự vẽ (Windows), vùng kéo |
| `apps/shell/src/guest.rs`, `guest_ipc.rs`, `guest.js`, `webview.js` | child webview cho Browser pane (API kiểu `<webview>`) |
| `apps/core/crates/host-core/src/pty/host.rs`, `agent_env/presets.rs`, `agent_env/shell_init.rs`, `pty/branch.rs` | spawn `orrery-core` pty, preset claude / codex / shell, nhánh git của pane, OSC 633 |
| `apps/core/crates/host-core/src/links.rs::handle` | deep link `agent-monitor://open\|focus\|snooze\|menu` (WP-01.10): xếp hàng khi trang đang nạp hoặc `WorkspaceHost::ready()` false, `page_ready` xả; vỏ giữ single instance (`main.rs::second_instance`), plugin deep link |
| `apps/core/crates/host-core/src/vault.rs` | keychain: master key AES-256-GCM, seal `o1:` |
| `apps/core/crates/host-core/src/secret_store.rs::shared` | 1 item keychain `orrery-secrets` (JSON tên -> giá trị) dùng chung cho `vault::secrets()` và `remote::keys::store()`; đọc OS 1 lần rồi cache RAM. Lý do: app ký ad-hoc, mỗi bản mới mỗi item hỏi mật khẩu 1 lần, gộp lại còn 1 lần. Migration: bundle `NoEntry` thì đọc 8 item cũ (`BUNDLED`), ghi bundle + đọc lại khớp mới xoá item cũ; ghi lỗi thì giữ item cũ tới lần ghi bundle thành công. Bất biến: đọc lỗi (khác `NoEntry`) hoặc bundle hỏng JSON (log 1 lần, chỉ tên item) = `Failed`, không tạo key mới, không ghi, không xoá; trong `RETRY_AFTER` 60s sau lỗi trả `Failed` ngay, không gọi OS (chặn hộp thoại lặp sau Deny). Bundle đủ 8 secret < 2560 byte UTF-16 (test). `orrery-fcm-sa` (SA JSON lớn, vượt max 2560 byte Credential Manager Windows) không gộp, đi thẳng OS. Electron `Orrery Safe Storage`: `Vault::electron` chỉ cache khi đọc được (None thì lần sau thử lại), có `electron-safe-storage-key` trong bundle thì không gọi |
| `apps/core/crates/host-core/src/update.rs` | cập nhật (nsis / mac dmg); `update_name_ok` nhận `Orrery_Setup_<v>.exe` / `Orrery_<v>_<arch>.dmg` (WP-10.3), loại Preview |
| `apps/core/crates/host-core/src/log.rs` | `shell.log` trong data dir (> 2 MB thì xoay) |
| `apps/core/crates/host-core/src/legacy.rs`, `webstorage.rs` (`with_import`, `loaded`); `apps/core/crates/host-core/src/webstorage.rs` (đọc LevelDB) | nhập dữ liệu / localStorage từ bản Electron cũ |
| `apps/core/crates/host-core/src/mac_env.rs`; `apps/shell/src/mac_menu.rs`, `mac_move.rs` | macOS: PATH login shell, menu app, Move to Applications |
| `apps/shell/tauri.conf.json`, `tauri.release.json`, `nsis/hooks.nsh` | cấu hình đóng gói |

Host chi tiết: `shell-hosts.md`; disk: `shell-disk.md`; remote điện thoại: `shell-remote.md`.

## Chạy / test / phát hành

- Dev: `npm run shell:dev` (build web + shim + `cargo run -j 4`); `cargo test -j 4` trong `apps/shell`.
- E2E: `node apps/shell/e2e/run.cjs` hoặc `npm run e2e -w @ccm/shell`; chạy tay một file: `node apps/shell/e2e/<tên>.cjs`. Hạ tầng `apps/shell/e2e/cdp.cjs` (CDP qua WebView2, log `shell.log` / `shell.err` trong `CCM_E2E_OUT`).
- Phát hành: `npm run dist` -> `scripts/dist-tauri.mjs` (NSIS Windows, dmg macOS, chỉ build trên đúng OS); APK phone: `phoneBackend` (`--compose` | `ORRERY_PHONE_BUILD`, mặc định flutter), `buildRemoteApk` / `verifyApk` / `stageApk` theo `phoneLayout(backend)` (Compose: `apps/android` gradlew assembleRelease + `version.properties` + `cert.sha256`); `scripts/remote-apk.mjs --dry`; version ở `apps/shell/package.json` (`build.rs` đưa vào `ORRERY_VERSION`).
- macOS: nhiều đoạn viết nhưng CHƯA compile trên Mac (xem `.planning/PLAN-v110-modules.md` P0.5).

## Bất biến

- Trang app mới có `window.ccmDesktop`; child webview chỉ có command `guest`, không gọi được `ccm`.
- `on_navigation` của child chỉ http(s) và không phải origin app; app tự không cho mở `file:`.
- Devtools chỉ khi bản debug hoặc `CCM_E2E_DEVTOOLS=1`.
- Windows: `window.rs::keep_size_when_minimized` giữ webview chính size thường lúc minimize (`Fit::Keep`, `set_size` làm lệch tỉ lệ autoresize của tauri-runtime-wry), nên `Resized` đầu tiên sau restore phải `set_bounds` lại đúng client (`Fit::Fill`); thiếu bước này webview phình ~9x / 45x, UI bị che, không click được. E2E `window-restore`.
- Dev không bao giờ đụng cổng 4317 / `%LOCALAPPDATA%\ccm` của bản cài.

## Liên kết

- Plan: `.planning/PLAN-v87-step6-*.md`, `PLAN-v110-modules.md`. Env: `docs/env.md`.
- v112d `host-core/src/agent_env/presets.rs::launch_flags` + `AgentOpts.{model,permission,effort}`: spawn msg `launch` chỉ thành cờ `--model/--permission-mode/--effort` (claude) hoặc `-m/-s` (codex) khi qua whitelist; resume không nhận cờ.
