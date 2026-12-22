# core-adb: agent riêng trên Android + client adb

Dex Java chạy `app_process` uid shell trên máy, nói JNAG v1 (chuyển từ jin-tools) qua socket abstract `orrery_agent_v1`, đi thẳng adb server (không `adb forward`). Phía desk: `core-desk-device-agent.md`.

## Đường vào

`apps/core/crates/core-adb/src/blocking.rs::AgentPool` (`agent(serial)` trả `DeviceAgent`, không IO; `remove` / `retain` khi máy rút). Lệnh đầu tiên mới deploy; `ui_release` chỉ nối vào agent đang chạy, không deploy.

## File chính

| Path | Làm gì |
|---|---|
| `apps/core/crates/core-adb/src/blocking.rs::DeviceAgent` | API blocking cho thread thường, runtime tokio riêng, khoá theo serial nên deploy 1 lần |
| `apps/core/crates/core-adb/src/deploy.rs::ensure` | probe, so sha, push, start, chờ socket; `kill_pattern` |
| `apps/core/crates/core-adb/src/client.rs::AgentClient` | client async, `req_id`, timeout, `NotSent` / `Closed` |
| `apps/core/crates/core-adb/src/api.rs` | method theo tag |
| `apps/core/crates/core-adb/src/proto.rs`, `msg.rs`, `reply.rs` | frame, request, reply, mã lỗi |
| `apps/core/crates/core-adb/src/wire.rs::AdbServer` | 127.0.0.1:5037 hoặc `ANDROID_ADB_SERVER_PORT`; device service, shell; push ở `wire/sync.rs` |
| `apps/core/crates/core-adb/src/ui/target.rs::tap_point` | chọn node, điểm chạm; fixture máy thật `tests/fixtures/agent-*.json` |
| `apps/core/crates/core-adb/src/fake.rs::FakeAgent`, `fake_adb.rs::FakeAdb` | agent giả + adb server giả cho test (D2 dùng được) |
| `apps/device-agent/src/dev/orrery/agent/Main.java` | entry `--sha [--socket] [--log]`; `Dispatcher.java` route tag |
| `apps/device-agent/src/dev/orrery/agent/TokenFile.java`, `Lifetime.java` | token đọc / tự tạo ở file mode 600; tự thoát sau 10 phút không client |
| `apps/device-agent/src/dev/orrery/agent/UiConn.java` | UiAutomation, tự nhả sau 15 s không dùng (`IDLE_CLOSE_MS`) |
| `apps/device-agent/src/dev/orrery/agent/DisplayPower.java`, `FrameReader.java`, `FrameUiShot.java` | tắt panel; frame qua virtual display; đường chụp thứ 3 |
| `scripts/build-device-agent.mjs` | javac + d8, ghi `assets/orrery-agent.dex` + `.sha256` |

## Bất biến

- Sửa Java phải chạy `node scripts/build-device-agent.mjs` và đưa dex + sha đi cùng; test `bundled_dex_matches_recorded_sha` chỉ so dex với sha, không so với source.
- Đổi tag, field body, mã lỗi: sửa `proto.rs` / `msg.rs` / `reply.rs` và `Dispatcher.java`, `Frame.java`.
- Chỉ `AgentError::may_fallback()` (`NotSent` hoặc unsupported) mới được đi đường adb cũ; `Closed` / `Timeout` là đã gửi, không gửi lại.
- Chữ gõ, clipboard, chữ trên màn không vào `Debug` / lỗi: `Req`, `Reply`, `Frame`, `UiNode`, `UiQuery` có `Debug` tay; lỗi agent của lệnh text / clipboard / UI bị xoá `msg`.
- Java: `SurfaceControl` / `DisplayControl` đi trước `requestDisplayPower` (vivo sdk 36 trả OK mà panel không tắt); `FrameReader` mở lại display chưa có frame; `FrameUiShot` là đường thứ 3.
- Tên riêng (socket, `/data/local/tmp/orrery-agent.*`, class) để chạy song song với jin-tools; `kill_pattern` hai bên không khớp nhau.
- Agent của bản Orrery khác (sha khác): lần thử đầu của kết nối thay nó, lần sau dùng luôn (`deploy.rs::plan`, `accept_other`), nên hai app không giành nhau.
- Token không nằm trong dòng lệnh nào: agent tự tạo file token nếu thiếu, client đọc file (`deploy.rs::ensure`, `wait_ready`). Bị từ chối token lúc chờ thì đọc lại file.
- Probe timeout 300 ms thì thử lại 1,5 s trước khi coi là vắng (`deploy.rs::probe`). `ui_release`: không có agent là xong, hết hạn hoặc bị từ chối là lỗi.
- `secure=false` ở mọi đường chụp: cửa sổ secure ra màu đen, khoá bằng test `secure_windows_are_never_captured`.
- Màn không sáng (`Hidden.screenLit`) hoặc vừa timeout frame đầu trong 10 s: đi thẳng `FrameShot`, không chờ 1,5 s.
- Agent thoát (`Lifetime.leave`: hết client 10 phút, `SHUTDOWN`): bật panel nếu chính nó đã tắt và máy còn thức, nhả UiAutomation, đóng display, max 3 s.
- Node bị bàn phím che: `UiNodeData.coveredBy` cắt phần dưới hoặc đặt không thấy được, nên không bị chọn làm điểm chạm.
- Frame max 32 MiB; header quá cỡ thì đóng kết nối.

## Liên kết

Plan: PLAN-2026-12-22-device-agent trong .planning (gói D1, D2). Luật tầng `apps/core/crates/layer-rules/tests/support/rules.rs`. Thiết bị phía desk: `apps/core/crates/core-desk/src/devices/manager.rs`.
