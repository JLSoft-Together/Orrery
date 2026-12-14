# R0: Tổng hợp khảo sát trước khi lên plan native UI (09/12/2026)

4 agent khảo sát (chỉ đọc). Số liệu `rg` / `wc`, "~" là ước lượng. Đường dẫn tương đối `apps/`.

## 1. Quy mô hiện tại

| Phần | File | Dòng |
|---|---|---|
| `web/src` (Vue 3 + TS) | 1 752 (409 `.vue`) | 231 325 |
| `shell/src` (Tauri 2) | 235 | 55 022 (riêng `remote/` 23 464) |
| `core/crates` (Rust) | 735 | 153 104 |
| Test web | 438 file, ~3 538 case | |
| Test Rust | ~1 350 `#[test]` (core-desk 638) | |
| E2E | `shell/e2e/*.cjs` ~50 script, chạy qua CDP (macOS: CDP giả `e2e_cdp.rs`) | |

## 2. Đường nối web với Rust (3 kênh)

1. **`window.ccmDesktop` shim**: `shell/shim/preload.ts` (566 dòng, preload Electron cũ) được `scripts/gen-desk-shim.mjs` bundle thành `shell/src/shim.js`, đổi `ipcRenderer` sang `__TAURI_INTERNALS__.invoke("ccm", {channel, args})`.
   - ~390 method request/response + 36 `onX` subscriber + `update.*`, `backup.*`. 404 kênh `ccm:*` invoke, 39 push event (`desk::emit_app`, `shell/src/desk.rs:57`).
   - Dispatch `shell/src/ccm.rs`: (1) kênh window / dialog / tray / capture / clipboard; (2) module shell `files_ipc`, `remote`, `disk_*`, `chat_ipc`, `sys_sample`, `preview_ipc`; (3) còn lại vào `core_desk::Desk` (310 kênh, `Desk::on(module, channel, Fn(&Ctx,&[Value]) -> Result<Value, DeskError>)`, `core-desk/src/lib.rs:241`).
   - Payload: tham số JSON theo vị trí, trả `serde_json::Value`. core-desk **gần 0% serde** (3 254 lần `json!`), hợp đồng duy nhất là type TS trong `packages/shared/src/*.ts`.
   - Chiều ngược: `DeskIo::host(method, params)` (`shell/src/hosts.rs`) cho keychain, dialog confirm, picker, `run.*`, `telegram.*`, `gate.*`; `backup.readLocal` eval JS lấy `localStorage`.
   - Page ask/reply: `ccm:orrery` (MCP), `ccm:focus`, `ccm:editor-save-all` (`shell/src/state.rs:49`).
2. **Monitor stream**: `core_serve::run_embedded` chạy thread trong shell, `127.0.0.1:CCM_PORT`, WS `/ws` text JSON (max 128 KiB/frame).
   - `ServerMessage {seq, events[], direct?}`, 1 `snapshot` khi connect, sau đó event tăng dần, lệch `seq` thì client gửi `resync`. 46 loại `MonitorEvent`, 35 loại `ClientMessage` (`packages/shared/src/types.ts:511-609`).
   - Rust đã có mirror serde đầy đủ: `core-store/src/{model,extra,event}.rs` + test parity `core-store/tests/shared_ts.rs`. Thiếu type: `OfficeSnapshot`, `ResourceReport` (`Value`).
   - Auth: header `x-ccm-app: <key>` (hợp cho client native) hoặc cookie; Host loopback + Origin local.
3. **PTY WS**: `orrery-core` (mặc định `core_pty::server::run`) do `shell/src/pty.rs` spawn, env chỉ 11 key, token 32 byte qua stdin `init`, WS subprotocol `ccm.pty.<token>`.
   - Binary frame = byte PTY thô; text frame = JSON điều khiển (`spawn`, `attach`, `resize`, `claim`, `kill`, `wt.*`; server: `ready`, `resized`, `exit`, `gone`, `cmd {phase}`, `{"replay":true}`).
   - Backpressure: credit 256 KB/pane, socket pause 512 KB / resume 128 KB, backlog 8 MB thì đóng 4001; ring 256 KB replay khi `attach`; client reset `ESC c` trước replay, reattach max 5 lần / 30 s. Max 16 session live.
   - Đã có client Rust mẫu: `shell/src/remote/pty_bridge.rs` + `pty_vt.rs` (crate `vt100`) cho điện thoại.

## 3. Shell Tauri: phần nào giữ được

- **(a) Rust thuần, dùng lại nguyên**: ~40 module (config, pty, serve, shell_init, vault, worktree, preview_serve, preview_*, disk_*_rules/fs/log, tray_state, strings…) + gần hết `remote/` (118 file, chỉ 4 file chạm `AppHandle`).
- **(b) Keo Tauri, viết lại theo OS**: `window.rs`, `ccm.rs`, `guest*.rs/js` (browser pane child webview), `webview.js`, `header.js`, `tray*.rs`, `badge.rs`, `attention.rs`, `menu_toast.rs` (541), `toast.rs`, `notice.rs`, `native.rs` + `shot.rs` (chụp webview), `mac_menu.rs`, `mac_note.rs`, `mac_move.rs`, `drop_paths.rs`, `e2e_cdp.*`, `folder_pick.rs`, `links.rs` (deep link `agent-monitor://`, single instance), `lifecycle.rs`, `main.rs` (6 plugin), `state.rs`, `power.rs`.
- **(c) Trộn, cần tách sau trait "host UI"** (~25 module, ~9 000 dòng): `desk.rs`, `hosts.rs`, `host_*.rs`, `files_ipc.rs`, `chat_ipc.rs`, `preview_ipc.rs`, `preview_host.rs`, `bug_report.rs`, `update_host.rs`, `mcp.rs`, `disk_map/snap/move/organize/clean/apps/ram.rs`. Mẫu chung: nhận `&AppHandle` để `.state()`, `emit_app`, `DialogExt` confirm.

## 4. State UI đang nằm trong `localStorage`

~191 key `ccm.*` (87 file, 70 Pinia store, tự `localStorage.setItem`). Rust đã giữ: appearance, zoom, bounds, locale, layouts, cmdhist, prompts, accounts, run, devices, telegram, remote, update, agent data, backup, vault (keyring), disk journals. **Rủi ro mất setting** nếu không migrate; `webstorage.rs` từng phải đọc LevelDB Electron.

## 5. Logic TS thuần phải port (ứng viên cho crate Rust dùng chung)

- Reducer: `core/lib/patch.ts`, `core/stores/{terminals,agents,activity,toolSpans,peers,extras,favorites}.ts`, seq/resync trong `app/stores/connection.ts`.
- Model dẫn xuất: `core/lib/sessionGroups.ts`, `features/monitor/lib/{sessionSort,monitorRows}.ts`, `features/rail/lib/railModel.ts` (485), `core/lib/headerStatus.ts`, `features/usage/stores/usage.ts` (397, cost qua `packages/shared/src/pricing.ts`), `features/history/lib/{recap,toolTimeline}.ts`, `features/next/lib/{railLive,railPeek}.ts`.
- Thuật toán: `features/git/lib/{diff,diffBlocks,splitDiff,commitGraph,gitRefs,logView}.ts`, `features/workspace/lib/{splitLayout,shellMarks,termBuffer,ptyClient,terminalProblems,workspaceKeys,launchTemplates}.ts`, `features/click-menu/lib/{termMenu,inbox}.ts` (có fixtures), `core/lib/fuzzy.ts`, `features/palette/lib/paletteSearch.ts`, `features/files/lib/{fileLinks,jsonTree,markdown,explorer/tree,editor/outline}.ts`, `explorer/fileIconRules.ts` (bảng dữ liệu 2 043 dòng), `features/run/lib/{runCrash,libVersions,multiRun}.ts`, `packages/shared/src/{status,agentStatus,toolSummary,pricing,secretMask,sensitive}.ts`.
- i18n: vue-i18n, `en` + `vi`, ~8 452 key/locale (snapshot `i18n/__snapshots__/keys.*.txt`), ~267 interpolation `{name}`, ~14 plural `|`.
- Token: `packages/mist-tokens/{tokens.css (196 var), palettes.css (303 var), palettes.ts}`, `style.css`, `themes.css`. Chưa có nguồn JSON.
- Fixture dùng lại được: `core-store/tests/golden/*.json`, `core-store/tests/replay/*` (trace event), `core-remote-proto/tests/vectors.json`, `core-pty/tests/fixtures/pty-control.json`, `click-menu/lib/__fixtures__`.

## 6. UI (Office 3D, Agent Map / Quỹ đạo bỏ)

- 7 view: monitor, workspace, usage, history, extensions, devices, disk. Giao diện `next` (Mist) là mặc định từ 4.1 (`core/lib/uiGeneration.ts::startUi`), `classic` còn sau switch.
- 44 `*Dialog.vue`, ~5 sheet, ~10 popover; Settings 12 trang.
- Độ lớn native: XL = workspace, git, next shell, disk; L = files, run, agent-tools, remote, devices; M = rail, monitor, settings, telegram, click-menu, usage, history, extensions, palette, chat, diffComments; S = phần còn lại.
- Widget khó: terminal, code editor (CodeMirror 6 + merge), syntax highlight (shiki/lezer), diff inline/split + conflict 3 chiều, commit graph, list/tree ảo hoá, chart / heatmap / timeline, canvas chia pane kéo thả, tab kéo thả, markdown, QR, lottie, so ảnh, webview nhúng, wizard, bắt phím rebind, tour spotlight.
- Hệ thống chung: 18 theme (15 legacy) + 8 palette next, token màu / radius / spacing / type / shadow / z, motion token (80/150/220/320 ms, easing, rule max loop), font bundle ~20 họ OFL, a11y (focus trap, roving tabindex, aria-live), 2 hệ menu, toast max 3, OS toast có nút reply, badge, Inbox.

## 7. Công nghệ đích (nghiên cứu web 09/12/2026)

- **GPUI**: crates.io `gpui` 0.2.2 (22/10/2025, cũ) nên phải pin git rev của repo zed (Zed v1.31.0, 02/12/2026). Apache-2.0. Windows: renderer DirectX 11 + DirectWrite, ra mắt 15/10/2025. Không cam kết API ổn định. **IME Windows còn lỗi mở** (huỷ composition khi mất focus, cửa sổ candidate lệch, TSF rect) nên phải test gõ Telex sớm. Không có tray / webview / notification sẵn.
- **gpui-component** (longbridge, repo hiện tên gpui-kit): 0.13.0 (07/12/2026), Apache-2.0, 60–75+ component: dock + tab kéo, table / list ảo hoá, code editor tree-sitter + LSP ("ổn ở 200K dòng"), form, overlay, theme, module `webview`. Chưa xác nhận: tree, markdown, chart, terminal. Pre-1.0; nó quyết định rev GPUI.
- **Terminal**: `alacritty_terminal` 0.26.0 (Apache-2.0). Crate mẫu `gpui-terminal` 0.1.0, `gpui_xterm` 0.1.1 (non, pin gpui 0.2.2) nên vendor / tự viết renderer.
- **WebView2 trong GPUI**: wry `build_as_child` + HWND Win32; `gpui-wry` 0.5.0 thử nghiệm. Child HWND luôn vẽ đè DX11 surface: overlay GPUI (menu, dialog, toast) không che được webview, focus bị chia.
- **Rust ↔ Swift**: UniFFI 0.33.0 (20/11/2026, MPL-2.0): async, callback interface, XCFramework; Swift 6 còn cảnh báo `Sendable`. Mẫu stream: trait `EventSink` callback, hop `@MainActor` rồi sửa model `@Observable` (macOS 14+).
- **macOS widget**: SwiftTerm (MIT, v1.99.6 08/12/2026, rất sống); CodeEditSourceEditor tự nhận chưa production; STTextView 2.4.1 license chưa rõ (phải đọc LICENSE); Runestone thiên iOS. List lớn: `NSTableView` / `NSOutlineView` qua `NSViewRepresentable` hơn SwiftUI `List` khi > 10k dòng.
- **Test**: GPUI `#[gpui::test]` + `TestAppContext` / `VisualTestContext`; screenshot test upstream chỉ có trên macOS Metal. SwiftUI: XCTest, swift-snapshot-testing, XCUITest (runner `macos-latest` có GUI).
- **Đóng gói**: Windows `cargo-packager` (NSIS / MSI) + `cargo-packager-updater`, hoặc Velopack (delta update). macOS: Xcode + notarytool + Sparkle 2.10.1 (EdDSA appcast).

## 8. Số đo gốc (BACKLOG-native-ui.md, bản 4.0.11, chạy 6,5 giờ, `--hidden`)

WebView2 7 process: 725 MB RAM private, ~38% 1 nhân trung bình. `Orrery.exe` (Rust) 109 MB. `orrery-core` ×2 568 MB.
