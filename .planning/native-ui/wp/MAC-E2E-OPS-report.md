# MAC-E2E-OPS: adapter mac cài `e2e_host::Ops`

Ngày 2026-12-16. Chưa commit. Không đụng host-core, apps/win, e2e-proto, e2e-host, specs.

## Đã làm

- `apps/core/crates/ffi-swift/src/e2e_ops.rs` (mới, feature `e2e`): `MacOps` cài 6 hàm của `Ops`. `e2e.rs`: `Bridge::ops()` trả `MacOps`, `targets_agent_pane` cho `Cmd::Mcp` = `cmd.sends_input()`; trait `E2eAdapterCallback` thêm `core() -> Option<Arc<CoreHandle>>` (lấy core lười, vì bridge khởi động trước khi core boot). `lib.rs`: khai báo `mod e2e_ops`.
- `open_link(url)`: Rust gửi `app {op:"open-link", url}` về Swift; `E2ERouter` gọi `hooks.openLink`; `AppShell/E2E/E2ESeed.swift` dựng `NSAppleEventDescriptor` GetURL rồi gọi `LinkIntake.handle` (đường `NSAppleEventManager`, sau đó `LinkRouter` + queue + `noticeAction`). Link không route được thì `bad_args`. `LinkIntake.handle` đổi `private` thành internal, `AppController.links` đổi `private` thành internal (không thêm dòng).
- `second_instance(args)`: thuần Rust. Tạo data dir tạm (`<tmp>/oe<pid>-<n>`, đủ ngắn cho socket), acquire owner + `publish(core, sink)`, acquire lần hai với args (`no_single=false`, `compat_socket=None` để không chạm socket Tauri thật), link chạy qua `links::handle` của core. Trả `{exited:true, code:0}` khi `Done`; kênh khác `code:1`; dọn dir tạm. Lý do không dùng instance của app: kịch bản e2e chạy với `ORRERY_E2E_NO_SINGLE=1` nên app không giữ lock.
- `mcp(tool,args)`: `core.start_mcp()` (idempotent), đăng ký pane giả `e2e-mcp` (`reg.add` + `reg.spawned`, token cache), POST JSON-RPC `tools/call` tới `127.0.0.1:<port>/mcp` bằng `std::net` (cùng đường server MCP thật: gate Host / token / tool list). Trả `structuredContent` (`{ok, ...}`, kể cả `ok:false`); tool lạ `bad_args`; timeout 60s. Không sửa host-core, chỉ dùng `HostCore::{start_mcp, mcp_link}` qua `facade::HostCore`.
- `seed_workspace {panes, addPane}`: Rust gửi `seed {fixture:"workspace"}` về Swift, `E2ESeed.workspace` mở shell pane bằng `app.workspace.layout.openShell` (page = workspace), tổng = `panes` (mặc định 0) + `addPane` (+1), tối thiểu 1, max 16; trả `{panes:[tabId...]}`. Không có seed helper nào có sẵn, nên viết mới.
- Giữ `unsupported`: `seed_telegram`, `seed_phone` (chờ hook host-core của gói win), `seed_workspace` với `waiting:true` hoặc `menu` (trạng thái chờ / menu click chỉ có khi có session agent thật qua monitor, chưa có đường tiêm vào mac). Danh sách này cần cập nhật SPEC-09 4.2 cho mac.

## Quyết định / lệch

- AppModel.swift không đổi. `AppController.swift` giữ 395 dòng.
- `targets_agent_pane` cho mcp trả `true` với mọi `send_to_session` / `open_session submit:true` (không biết pane đích là agent hay shell), nên cần `--agent-input` để chạy; ma trận `missing-session` sẽ thấy `forbidden` thay vì `not_found` khi chưa bật cờ.
- `second_instance` chạy được cả khi không có app khác; nó xác nhận đường forward link / show của core, không kiểm tiến trình thứ hai thật.

## Kết quả kiểm

- `cargo test --locked -j 3 -p ffi-swift --features e2e`: xanh (lib 54, gồm 6 test mới `e2e_ops::tests`: forward link + seed, unsupported, thiếu core, second-instance thật, MCP loopback, input tool = agent input). Không feature: xanh.
- `cargo clippy --locked -j 3 -p ffi-swift --no-deps --all-targets -D warnings`: sạch, cả có và không `--features e2e`.
- `node scripts/mac-core.mjs --force` (debug, e2e bật): build OK.
- `cd apps/mac && swift test`: `OpsTests` 3 / 3 (WebSocket thật), `E2ESeedTests` 5 / 5, `E2EBridgeTests` + `AppShellTests` 92 test 0 lỗi. Chạy full có lỗi không liên quan, đổi theo lần chạy do tree đang bị agent khác sửa: `CodeEditorTests.testS7TimingTwentyThousandLines` (timing 528ms vs 300ms khi máy tải) và `PaletteTests.testFileWalkSkipsHeavyDirs` (đường dẫn tuyệt đối, FeaturePalette).
- `node scripts/mac-arch-check.mjs`: 0 violation (sửa test để chuỗi URL trong raw string không bị bắt nhầm là comment). `node scripts/lint-ui-strings.mjs`: 0. `node scripts/index-check.mjs`: ok 126 file (`_meta.md` sát 8 KB).

## Cho SPEC-09 4.2 (mac)

`app open-link`, `app second-instance`, `mcp`, `seed workspace {panes, addPane}`: hỗ trợ. `seed workspace {waiting, menu}`, `seed telegram`, `seed phone`: `unsupported` trên mac.
