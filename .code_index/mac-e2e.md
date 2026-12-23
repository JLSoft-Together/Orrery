# mac-e2e: bridge adapter SwiftUI (WP-09.5)

Spec `.planning/native-ui/SPEC-09-testing-qa.md` mục 4. Server WS dùng chung là `e2e-host` (Rust), Swift chỉ cài adapter. Phía win: `win-e2e.md`. Report: `.planning/native-ui/wp/WP-09.5-report.md`.

## Luồng

`E2ELauncher.start` -> `e2eStart` (FFI `ffi-swift/src/e2e.rs`) -> `e2e-host` (loopback `127.0.0.1`, subprotocol `orrery.e2e.<token>`, 1 client, sandbox) -> mỗi lệnh gọi ngược `E2EAdapter.handle(cmdJson)` trên thread Rust (`spawn_blocking`) -> hop `@MainActor` -> `E2ERouter.run` -> trả `{"ok":..}`. Ghi `e2e.json` `{port, pid}` vào data dir (atomic).

## File chính (`apps/mac/Sources/E2EBridge/`)

| File | Vai trò |
|---|---|
| `E2EProtocol.swift` | `E2ECode` (8 mã), `E2EFailure`, `E2EBounds`, `E2ENode` (= NodeInfo), `E2EJSON` (reply ok / fail), accessor `at` / `obj` trên `JSONValue` |
| `E2ERole.swift` | AX role + id `kit.<kind>.<name>` -> 20 role đóng của spec (`kindOverrides` chart / terminal / editor / webview thắng AX role) |
| `E2ETree.swift` | `AppKitAXNode` (đọc AX qua KVC có `responds(to:)`, vì `AccessibilityNode` của SwiftUI không conform `NSAccessibilityProtocol`; bật `AXEnhancedUserInterface` mới có cây), `E2EFrameMap` (screen bottom-left -> window top-left), `E2ENodeBuilder` (group không id bị hoist; max 20000 node, depth 64), `E2EQuery` (glob `*`, find / within / ambiguous, tree prune, `nodeMet`, `signature` cho `idle`) |
| `E2EUI.swift`, `E2ECapture.swift`, `E2EKeys.swift` | `E2EUI` protocol + `AppKitUI`: click (NSEvent down / up vào `window.sendEvent`, `makeKey` không activate app), type (`NSTextInputClient.insertText`), key (`NSApp.sendEvent` keyDown / keyUp, combo parse), scroll (CGEvent -> NSEvent), screenshot (`cacheDisplay` PNG vào `ORRERY_E2E_OUT`, không cần quyền Screen Recording), window ops, quit / crash |
| `E2EMetrics.swift` | `E2EProc.sample` (`proc_pid_rusage` v4 `ri_phys_footprint`, `proc_pidinfo` thread + fd), `cpuPercent`, `E2EFrameClock` (`CVDisplayLink`, ring 8192, emit event `frame` max 20/s), `E2EFrameStats` p50 / p95 / p99 |
| `E2ECommon.swift` | 5 lệnh chung: `vm` / `status-item` qua `E2EHostHooks` (AppShell nối), `menu` (`E2EMenu` duyệt `NSApp.mainMenu` theo title, bỏ `…`), `answer` (`DialogAnswers`), `notify-log` (`NoticeLog`) |
| `E2ERouter.swift` | dispatch lệnh, `waitFor` (node cond / `idle` bằng chữ ký cây / `metric`), `app quit|crash`; `terminal.text` (viewport của `TerminalRegistry`), `prefs.*`, `seed`; còn lại `unsupported` (`ime.replay`, `terminal.grid|feed`, `latency.key`, `toast-reply`, `app restart|lag|evict|clock`, `key os:true`) |
| `E2EAdapter.swift`, `E2ELauncher.swift` | `E2eAdapterCallback`, `E2EEnv.parse` (token >= 16 ký tự), `E2EServerHandle` |

Phía app: `OrreryBridge/E2EHooks.swift` (`NoticeLog` ring 500, ghi từ `MacUi.notify`; `DialogAnswers` hàng đợi theo tên hộp, `MacDialogs.confirm / pick` tiêu thụ trước khi mở `NSAlert` / `NSOpenPanel`), `AppShell/E2E/E2EAttach.swift` (chỉ biên dịch thân hàm khi `ORRERY_E2E`; `vm` slices `snapshot` / `page` / `counts`), `AppShell/StatusItem/StatusItemProbe.swift` (`e2eRead` / `e2eClick`), `InstancePolicy.e2eNoSingle` (`ORRERY_E2E_NO_SINGLE=1` + token, chỉ khi `ORRERY_E2E`).

## Bật / tắt

- Rust: `ffi-swift` feature `e2e` (optional dep `e2e-host`, `e2e-proto`, `tokio`); không bật thì `e2e_start` trả `Unavailable`, `e2e_compiled()` false. `scripts/mac-core.mjs`: `e2e` bật cho Debug và QA, tắt cho Release (`--e2e` / `--no-e2e`), nằm trong cache key.
- Swift: `Package.swift` define `ORRERY_E2E` cho `AppShell` + `AppShellTests` ở Debug, hoặc mọi config khi manifest chạy với env `ORRERY_E2E=1` (build QA: `ORRERY_E2E=1 xcodebuild ... -configuration QA`). `project.yml` có config `QA` (= Release, bundle id `dev.ccm.orrery.shell`, `SWIFT_ACTIVE_COMPILATION_CONDITIONS ORRERY_E2E`). Release: không có `ORRERY_E2E` nên không khởi động server, lib Rust không có server.
- Runtime: chỉ chạy khi có `ORRERY_E2E_TOKEN` (>= 16), data dir trong temp có `.orrery-e2e-sandbox`.

## Bất biến

- Bind `127.0.0.1` (test `lsof`), token sai 401, 1 client, `Origin` bị chặn; input vào pane agent (`type` / `key` không `id`) bị `forbidden` nếu `agentFocus` true.
- Toạ độ `bounds` tính từ góc trên trái cửa sổ chính; cửa sổ phụ là node con `window.<n>`.
- `tree` trả root `id: "window"` (cùng win); `find` trả node hoặc mảng.
- `ids_coverage`: chưa có script (lint-test-ids chưa tồn tại).

## Ops dùng chung (MAC-E2E-OPS)

- `ffi-swift/src/e2e_ops.rs` (feature `e2e`): `MacOps` cài `e2e_host::Ops`, `Bridge::ops()` trả nó. `E2eAdapterCallback` thêm `core() -> Option<CoreHandle>` (Swift: `E2EHostHooks.coreHandle` = `controller.core.liveHandle`, nil trước khi core boot thì op cần core trả `unsupported`).
- `open_link` và `seed_workspace` gửi lại Swift qua `cb.handle` (`app {op:"open-link", url}`, `seed {fixture:"workspace", args}`): `E2ERouter` -> `hooks.openLink` / `hooks.seed` -> `AppShell/E2E/E2ESeed.swift`. `openLink` dựng `NSAppleEventDescriptor` GetURL rồi gọi `LinkIntake.handle` (cùng đường `NSAppleEventManager`), link không route được thì `bad_args`.
- `second_instance`: thuần Rust, tạo data dir tạm (`<tmp>/oe<pid>-<n>`), acquire owner + `publish(core, sink)`, rồi acquire lần hai với args (`no_single=false`, `compat_socket=None`); `Done` -> `{exited:true, code:0}` (kênh khác -> code 1); link thật chạy qua `links::handle` của core. Xoá dir tạm sau đó.
- `mcp`: bật `core.start_mcp()`, đăng ký pane giả `e2e-mcp` (`reg.add` + `reg.spawned`, token cache), POST JSON-RPC `tools/call` tới `127.0.0.1:<port>/mcp` bằng `std::net`, trả `structuredContent` (`{ok, ...}`); tool lạ -> `bad_args`, timeout 60s. `targets_agent_pane` cho `Cmd::Mcp` = `cmd.sends_input()` (`send_to_session`, `open_session submit:true` bị `forbidden` khi chưa `--agent-input`).
- `seed_workspace`: `panes` (mặc định 0) + `addPane` (+1), tối thiểu 1, max 16, mở shell pane qua `app.workspace.layout.openShell`, trả `{panes:[tabId]}`. `waiting` / `menu` -> `unsupported` (cần session agent thật). `seed_telegram` (`ffi-swift/src/e2e_telegram.rs`) cần `CCM_TELEGRAM_URL_OVERRIDE` = `api` lúc mở app (runner: `meta.telegram`), lần 1 lưu token + trả `pairCode`, lần 2 (đã ghép) bật nhận tin (`fixtures/bridge.mjs::pairTelegram`, đợi app poll rồi mới gửi `/start`). `seed_phone` -> `unsupported` (host ghép bằng Noise).
- `seed monitor` (`AppShell/E2E/E2EMonitorSeed.swift`): 3 record registry trong `CLAUDE_CONFIG_DIR` của sandbox, pid là `sleep 120` vì core bỏ pid chết. `prefs.get|set` (`E2EPrefs.swift`): chỉ `theme`, `locale`.
- Kịch bản không chạy được trên app thật ghi `meta.blocked.<os>` hoặc `meta.stubOnly` (runner skip kèm lý do).
- Test: Rust `e2e_ops::tests` (7, core thật + loopback MCP + instance tạm), Swift `OpsTests` (3, WebSocket thật) và `E2ESeedTests` (5).

Pane agent giả và `toast-reply`: `mac-e2e-agent.md`.

## Cô lập khi chạy app thật (2026-12-23)

- `apps/e2e-native/lib/sandbox.mjs` trên mac đặt `HOME`, `CFFIXED_USER_HOME`, cổng và keyring riêng (`e2e-keyring.json`), không đọc Keychain thật. `E2EAttach.resetPrefs()` xoá defaults của bundle QA khi có `ORRERY_E2E` + token.
- App không active (màn hình khoá): click trái vào `kit.row.*` đi qua accessibility press; nút dưới mép cuộn phải `app.scroll(<chữ trong trang>, {to})` trước khi click.
- `L.n(key, count)` dùng `key + ".one"` khi count là 1.
- `mcp` lần đầu gọi `TermHub::warm()` trước khi cấp token: pty host khởi động sẽ `reg.reset()`, xoá pane giả và làm token 401. `E2EBounds` đổi số vô hạn / NaN thành 0, nếu không cả `ui.tree` ra `null`. Tab Workspace có id `kit.tab.<tabId>`, nhãn là tên tab (`OrreryUI/Kit/Tabs.swift`). Kịch bản `mcp-open-pane`.
