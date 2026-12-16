# WIN-E2E-OPS: adapter Windows cài `e2e_host::Ops`

## Đã làm

- `apps/win/src/e2e/ops.rs`: `WinOps` (6 hàm của `Ops`), `mcp_targets_agent`, `mcp_call`, `map_mcp_error`. `Bridge::ops()` trả `WinOps`, `Bridge::targets_agent_pane` gọi `mcp_targets_agent`.
- `apps/win/src/e2e/bridge.rs`: `Job` đổi thành `{work: Work, reply}`, `Work::{Cmd, SeedWorkspace}`; `submit()` dùng chung; `attach` chạy `Work::SeedWorkspace` trên main thread qua `seed::workspace`.
- `apps/win/src/e2e/seed.rs`: `seed workspace`.
- `apps/win/src/boot/single/forward.rs` (feature `e2e`): `deliver_link`, `forward_second(_in)`; `single.rs` thêm `backend::deliver` cho 2 backend (host / không host).
- `apps/win/src/window/visibility.rs`: `live_core()` (feature `host`) lấy `HostCore` từ slot đã bind.
- `apps/core/crates/host-core`: feature mới `e2e = []`, `src/mcp/e2e.rs` với `HostCore::e2e_mcp(tool, args)`; `Cargo.toml` của win: `e2e` kéo `host-core?/e2e`.
- `apps/win/tests/e2e_socket.rs`: chạy qua `Work`, thêm assert WS cho open-link, second-instance, mcp, seed.

## Hành vi từng op

| Op | Cách làm | Kết quả |
|---|---|---|
| `app open-link` | `deliver_link`: kiểm `is_link`, rồi `host_core::links::handle(core, url)` + `OsEvent` (`event_for_link`) = nửa còn lại của `Ctl::link` khi link OS tới instance đang chạy | `{}`; URL không phải link app: `bad_args` |
| `app second-instance` | `Peer` tới ctl của chính data dir + `core_instance::second_instance` (đúng code tiến trình thứ 2). Ctl chưa publish (`NO_SINGLE`) thì giả lập: link thành `deliver`, không args thành `ShowMain`, `--hidden` không làm gì | `{exited:true, code}`, `Second::Done` = 0, còn lại 1 |
| `mcp` | `HostCore::e2e_mcp`: pane giả `e2e-mcp` (shell, cwd home) trong `Registry` của MCP server, đi qua `handle_mcp` `tools/call`; trả `structuredContent` (ví dụ `{ok:false,error}` là reply thường). Chạy trong `spawn_blocking` | tool lạ: `bad_args`; server MCP tắt / core chưa chạy: `unsupported` |
| gate `mcp` | `open_session submit:true` với `agent` khác `shell` (mặc định `claude`), và `send_to_session` tới session có `agent != shell` (tra `list_sessions`), bị `forbidden` khi chưa `--agent-input`. Session không tồn tại thì không gate để kịch bản `missing-session` chạy | |
| `seed workspace` | mở session waiting đầu tiên của VM (local trước, rồi peers), cộng `new_shell` x (`panes` + `addPane`) | `{panes:[<session id>, "tab-<id>"...]}` |

## Còn `unsupported` (kèm hook cần thêm)

- `seed telegram`: Bot API base là const `API_BASE` trong `apps/core/crates/core-desk/src/telegram/api.rs` (ngoài phạm vi, cần override `#[cfg(feature = "e2e")]` ở core-desk) và pairing chat id nằm trong desk.
- `seed phone`: cần relay loopback + pairing / role trong `host-core/remote` (không có điểm inject).
- `seed workspace` với `menu`: chưa có hook dựng click menu trong host-core `menu_toast`.
- `seed workspace waiting:true` khi VM không có session waiting (core thật không có agent): `unsupported`; với fixture (`t-review`) chạy được.

## Ghi chú / rủi ro

- `mcp` dùng 1 pane giả dùng chung, nên rate limit `send_to_session` (20 / phút) tính chung toàn phiên e2e.
- `forward_second` trên Windows dựa vào named pipe; test Mac chỉ phủ unix socket.
- `seed workspace` trả pane id kiểu `tab-<id>` khớp id element tab; chưa gắn `mark` cho tab nên chưa tìm bằng `find`.
- Không có gì ngoài feature `e2e` (host-core `e2e` chỉ bật qua `orrery-win --features e2e`; guard release `compile_error` giữ nguyên).

## Kiểm

- `cargo test --locked -j 3 --features e2e` (apps/win): lib 712 pass; `e2e_socket` (WS thật: open-link, bad scheme, second-instance, mcp unsupported khi không có core, seed workspace waiting, seed menu / telegram / phone unsupported) pass; mọi binary khác pass.
- `cargo test --locked -j 3` không feature: lib 679 pass, các binary còn lại pass; binary `update_ui` treo 0% CPU, con kill tay (không liên quan thay đổi này, code mới nằm sau `cfg(feature = "e2e")`), cần chủ nhân soát riêng.
- `cargo clippy --locked -j 3 --all-targets -D warnings` có và không `--features e2e`: sạch (chỉ còn warning deprecated `rustls` có sẵn ở host-core `remote/relay.rs:51`).
- `cargo test --locked -j 3 -p host-core`: 1182 pass; `--features e2e --lib mcp::`: 10 pass (2 test mới `mcp::e2e`); clippy `-p host-core --features e2e --all-targets` sạch.
- `node apps/e2e-native/run.mjs --stub --group shell`: load được, 5 scenario skip.
- `seed workspace panes / addPane` (spawn shell thật) chưa có test tự động: PTY reader thread làm test scheduler GPUI panic ("not deterministic"), nên test WS chỉ seed `waiting`.
