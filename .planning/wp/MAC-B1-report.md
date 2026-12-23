# MAC-B1: báo cáo

Kết quả e2e mac trên app QA (lần chạy cuối): 16 đạt, 1 lỗi, 10 bỏ qua. Đầu gói đo lại trên bản QA cũ: 13 đạt, 4 lỗi, 10 bỏ qua (handoff ghi 14 / 3 / 10). Chưa đạt mục tiêu "hết bỏ qua".

## Đã đổi

| File:dòng | Nội dung |
|---|---|
| `apps/mac/Sources/AppShell/E2E/E2EPrefs.swift:1` (mới) | `prefs.get` / `prefs.set` cho `theme`, `locale`, đi qua `ThemeStore` và `SettingsModel` |
| `apps/mac/Sources/AppShell/E2E/E2EMonitorSeed.swift:1` (mới) | fixture `monitor`: 3 session trong `CLAUDE_CONFIG_DIR` của sandbox, pid là `sleep 120` |
| `apps/mac/Sources/AppShell/E2E/E2ESeed.swift:14` | thêm fixture `monitor` |
| `apps/mac/Sources/AppShell/E2E/E2EAttach.swift:45` | hook `prefsGet`, `prefsSet`, `terminalText` |
| `apps/mac/Sources/E2EBridge/E2ERouter.swift:67`, `E2ECommon.swift:14` | lệnh `terminal.text` (viewport) |
| `apps/core/crates/ffi-swift/src/e2e_telegram.rs:1` (mới), `e2e_ops.rs:76`, `lib.rs` | `seed telegram`; lý do `unsupported` của `phone`, `waiting`, `menu` nói đúng |
| `apps/core/crates/e2e-proto/src/ext.rs:74` | token telegram được có `:` (dạng token bot thật) |
| `apps/e2e-native/lib/runner.mjs`, `scenarios.mjs` | `meta.telegram` (Bot API giả + `CCM_TELEGRAM_URL_OVERRIDE` trước khi mở app), `meta.blocked`, `meta.stubOnly`, lý do skip in đủ câu |
| `apps/e2e-native/fixtures/{bridge,telegram,fixtures.test}.mjs` | `pairTelegram`, token giả đúng dạng, đúng tên biến môi trường |
| `apps/e2e-native/scenarios/**` | meta của sample / toast / telegram / remote; `telegram-unpaired-ignored` ghép chủ trước và thêm assert có poll; `shots-sample` trên mac chụp rồi skip so ảnh |
| Test mới | `E2EPrefsTests.swift`, `E2ESeedTests.swift`, `RouterTests.swift`, `e2e-proto/tests/protocol.rs`, test trong `e2e_telegram.rs` |

Vì sao trước đây báo `unsupported: seed` dù có `E2ESeed.workspace`: runner chỉ in tên lệnh. Kịch bản seed `monitor` thì Swift chưa có fixture đó; `waiting`, `telegram`, `phone` bị `MacOps` từ chối.

## Kịch bản e2e

| Kịch bản | Kết quả | Lý do |
|---|---|---|
| a11y-keyboard-only | lỗi | Trong dialog layouts, bấm Tab không có node nào `focused`; sau Esc cũng không. Chạy được lần đầu nhờ có seed. Chưa biết lỗi app hay cầu AX (Full Keyboard Access) |
| agent-palette, mcp-open-pane, mcp-tools-matrix, settings-pages, settings-search | đạt | `settings-pages` lỗi timeout ở lần đo đầu, đạt ở 3 lần sau |
| shell-deep-link, shell-menu, shell-open-app, shell-single-instance, shell-tray | đạt | |
| smoke-hello-tree, smoke-metrics, smoke-notify-answer, smoke-screenshot, smoke-vm-counts | đạt | |
| telegram-unpaired-ignored | đạt | |
| shots-sample | bỏ qua | Chụp 3 cảnh không lỗi; baseline mac là render offscreen 1x của SceneSnapshotTests, ảnh cửa sổ app là 2x, không so được |
| sample-disabled-click, sample-menu, sample-rail-filter | bỏ qua | chỉ để thử runner, chỉ chạy `--stub` (node giả) |
| toast-reply, toast-reply-closed, toast-reply-nolog | bỏ qua | cần pane đang chờ (cần agent thật), cầu mac chưa có lệnh `toast-reply` |
| telegram-paired-submit | bỏ qua | app chỉ nhận từ topic nhóm đã gán vào agent đang chạy; fixture gửi chat riêng |
| telegram-send-button | bỏ qua | cần pane đang chờ; nút trong kịch bản `{text,value}` khác tool `{label,value}` |
| remote-host-real | bỏ qua | host ghép bằng Noise qua LAN / relay; điện thoại giả nói JSON thường qua WebSocket |

## Số test

- `swift test`: `E2EBridgeTests` 60 đạt 0 lỗi; `AppShellTests` 316 đạt 0 lỗi (trước lần sửa cuối `E2EMonitorSeed`); sau sửa chạy lại `AppShellTests.E2E*` 10 đạt 0 lỗi.
- `cargo test -p e2e-proto -p e2e-host -p ffi-swift --features ffi-swift/e2e`: 191 đạt, 0 lỗi; clippy 3 crate `-D warnings` sạch; `layer-rules` đạt.
- `node --test lib perf fixtures`: 50 đạt, 3 lỗi (`shape: ok tool...`, `name round trip...`, `mac: scene filter...`), nằm ở file gói này không sửa.
- `run.mjs --stub` toàn bộ: 5 đạt, 3 lỗi, 19 bỏ qua (kịch bản app thật không chạy được trên stub).
- `native-arch-check`, `lint-ui-strings`, `lint-feedback`: 0 lỗi. `index-check`: 1 lỗi `CLAUDE.md` 7.7 KB vượt 7.5 KB, gói này không sửa file đó.

## CHƯA KIỂM

- `npm run qa` (mac-kit/rules.md cấm), `swift test` toàn bộ bundle.
- Bản Release: không build, không chạy `check-no-bridge`.
- `terminal.text` mới được dùng qua `telegram-unpaired-ignored` (pane shell đang hiện); pane không hiện trả `not_found`.
- Máy Windows: `runner.mjs`, `scenarios.mjs` và `telegram-unpaired-ignored` đổi chung; `seed telegram` trên win vẫn `unsupported`.

## Cần main xem

- `terminal.text` trong `E2EBridge` không bọc `#if ORRERY_E2E` (target này không define cờ, cả file cũ cũng không bọc); phần nối ở `AppShell` và Rust thì nằm sau cờ.
- `seed workspace {menu}` và `{waiting}` chưa làm: shell pane không có cách dựng đồng bộ trạng thái của agent. `seed phone` chưa làm.
- SPEC-09 mục 4.2, 4.6 còn ghi regex token cũ và biến `CCM_TELEGRAM_API` (tên thật là `CCM_TELEGRAM_URL_OVERRIDE`).

## Commit message đề xuất

test(mac): wire prefs, monitor and telegram seeds into the e2e bridge and report why other scenarios are blocked
