# E2E-OPS: lệnh bridge dùng chung (open-link, second-instance, mcp, seed telegram / phone / workspace)

## Đã làm

- `apps/core/crates/e2e-proto/src/ext.rs` (mới): `app_ext` đọc frame thô cho `app open-link` / `app second-instance` (không đổi `Cmd::App`, adapter win match `Cmd::App { op, at, ms }` vẫn compile); struct có kiểu `TelegramSeed`, `PhoneSeed`, `WorkspaceSeed`; `seed_*` validate; `check_mcp`; `check_phone_link`; `loopback_url`.
- `e2e-proto/src/cmd.rs`: `Cmd::Mcp {tool, args}` (lệnh thứ 28, `CMD_NAMES`, `name()`); `sends_input` đúng khi `send_to_session` hoặc `open_session` với `submit:true`; `masks_result` bật cho `mcp`.
- `e2e-proto/src/validate.rs`: `Cmd::Mcp`, và `Cmd::Seed` validate args typed cho 3 fixture mới (đã nằm sẵn trong `FIXTURES`).
- `e2e-proto/src/schema.rs` + `schema.json` regen: `app` thêm `url`, `args`; `mcp` mới.
- `e2e-host/src/ops.rs` (mới): trait `Ops` 6 hàm, mặc định trả `unsupported`; `NoOps`. `adapter.rs`: `Adapter::ops()` mặc định `&NoOps`. `dispatch.rs`: chặn `app` ext, `mcp`, `seed telegram|phone|workspace` trước `Adapter::handle`; seed phone kiểm result có `relayUrl` loopback + `token`, sai thì `forbidden` / `bad_args`.
- `apps/e2e-native/lib/stub.mjs`: `app open-link` (scheme sai `bad_args`), `app second-instance` trả `{exited:true, code:0}`, `mcp` + 3 seed mới `unsupported`; `e2e.test.mjs` thêm assert.
- `.code_index/e2e-map.md` (mục mới), `_meta.md` (1 dòng cuối).

## Quyết định

- `PROTO_VERSION` giữ 1: thay đổi chỉ thêm, `hello` so bằng đúng, client JS / Swift gửi cứng `proto:1`, bump sẽ làm vỡ cả hai. Nếu sau này đổi hành vi cũ thì mới bump.
- `Cmd::App` không thêm field: tránh vỡ `apps/win/src/e2e/exec.rs:210`. Đổi lại `app_ext` chạy trước `Request::parse`, nên `validate(&Cmd)` không thấy hai op này (đã có validate riêng).
- An toàn: không có thêm gì ngoài feature `e2e` (crate chỉ được link khi bật feature). Telegram `api` bắt buộc `http://` loopback, không `user@host` (không gọi mạng thật); `relayUrl` phone phải loopback; `open-link` chỉ scheme app; `mcp` có `masks_result`; `mcp send_to_session` / `open_session submit` đi qua `targets_agent_pane` như `type` / `key` (adapter cần override cho `Cmd::Mcp` khi cài `ops()`; mặc định `false` để kịch bản matrix dùng `missing-session` chạy được).
- Adapter win / mac chưa cài `ops()`: toàn bộ op mới trả `unsupported`, kịch bản skip mềm. WP sau chỉ cần override `ops()`.

## Kết quả kiểm

- `cargo test --locked -j 3 -p e2e-proto -p e2e-host`: xanh (proto 11 test, host ops 6 + security 9, schema khớp).
- `cargo clippy --locked -j 3 -p e2e-proto -p e2e-host --no-deps --all-targets -- -D warnings`: sạch.
- `cargo check --locked -j 3 -p ffi-swift --features e2e` (apps/core): xanh.
- `cargo check --locked -j 3 --features e2e` (apps/win): xanh (1 warning deprecated có sẵn ở host-core).
- `node --test apps/e2e-native/lib`: 24 pass, 0 fail.
- `node scripts/index-check.mjs`: 126 file, 0 lỗi.

## Bảng cho SPEC-09 mục 4.2 (dán thẳng)

| Lệnh | args | result | lỗi |
|---|---|---|---|
| `app` op `open-link` | `{op:"open-link", url}`; `url` bắt buộc, chỉ `agent-monitor://` hoặc `orrery://`, max 2048 ký tự, không ký tự điều khiển | `{}` sau khi app nhận link (adapter xử lý như deep link từ OS) | `bad_args` (thiếu url, scheme khác, quá dài), `unsupported` |
| `app` op `second-instance` | `{op:"second-instance", args?: string[]}`; max 32 phần tử, mỗi phần tử max 1024 ký tự, không NUL | `{exited:true, code:0}` khi tiến trình thứ hai chuyển args cho instance chính rồi thoát | `bad_args`, `unsupported` |
| `mcp` | `{tool, args?}`; `tool` = `[A-Za-z0-9._-]{1,64}`, `args` là object | reply của tool MCP, dạng `{ok, ...}` (vd `{ok:true, paneKey}`); result bị `secretMask` | `bad_args`, `forbidden` (`send_to_session` / `open_session submit:true` vào pane agent khi chưa có `--agent-input`), `unsupported`, `timeout` |
| `seed` fixture `telegram` | `{api, token, pairedChatId}`; `api` bắt buộc `http://` tới `127.0.0.1` / `localhost` / `[::1]` (không `user@`), `token` `[A-Za-z0-9._-]{1,128}`, `pairedChatId` số hoặc chuỗi | `{}`; app gọi Bot API giả tại `api` thay cho `api.telegram.org`, đã pair với `pairedChatId` | `bad_args` (api không loopback, thiếu field), `unsupported` |
| `seed` fixture `phone` | `{role?: "view"\|"chat"\|"full"}` | `{relayUrl, token}`; `relayUrl` loopback (host kiểm, sai thì `forbidden`) | `bad_args`, `forbidden`, `unsupported` |
| `seed` fixture `workspace` | `{waiting?: bool, panes?: 1..16, menu?: string, addPane?: bool}`; `menu` `[A-Za-z0-9._-]{1,32}` (vd `permission`) | `{panes:[<paneId>...]}`: pane id mới; `waiting:true` đưa pane vào trạng thái chờ trả lời, `menu` dựng menu click, `addPane` thêm 1 pane | `bad_args`, `unsupported` |

Ghi chú cho spec: `PROTO_VERSION` vẫn 1 (chỉ thêm lệnh); lệnh thứ 28 `mcp`; `seed` 3 fixture trên đã có trong danh sách `FIXTURES`, chỉ thêm kiểu args.
