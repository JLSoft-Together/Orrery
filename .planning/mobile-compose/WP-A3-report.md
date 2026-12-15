# WP MC-A3 report: `remote/wire` + `remote/session`

Ngày 2026-12-15. Port 1:1 từ `apps/mobile/lib/remote/{wire,protocol,session_handshake,hello_info,crypto,crypto_rust}.dart`.

## File

| File | Vai trò |
|---|---|
| `remote/wire/WireSocket.kt` | `WireSocket` (incoming `ReceiveChannel<WireMessage>`, `closeCode`, `sendBinary`, `sendText`, `close`), `WireConnector`, `SocketClosedException`, `FrameKind` (0 json, 1 ptyOut, 2 ptyIn, 3 ping) |
| `remote/wire/Inbox.kt` | `next(timeout)`, `nextBinary(timeout)` bỏ qua text, hết hạn thì `InboxTimeoutException`, đóng thì `SocketClosedException(closeCode)` |
| `remote/wire/OkHttpWireSocket.kt` | OkHttp 5 WebSocket, `pingInterval` 0 (keepalive tự làm), `connectTimeout` theo từng lần nối, close code ngoài 1000 / 3000..4999 thì gửi 1000 |
| `remote/session/SecureLink.kt` | `SecureLink`, `SessionCrypto`, `SessionHandshaker`, `CryptoException(CryptoFailure, value)` |
| `remote/session/RustSessionCrypto.kt` | Bọc UniFFI `sessionStart` / `SecureChannel.seal/open`, map `RemoteException` sang `CryptoException` (`guardCrypto`) |
| `remote/session/RemoteSession.kt` | Loop đọc, `request` id `c<base36>` timeout 10 s, reply theo `re` (chỉ khi không có `t`), `ok` / `error` / `detail`, JSON max 1 MiB, ping LAN đo RTT, relay text `ping`, đóng thì mọi request chờ ra `offline` |
| `remote/session/WireJson.kt` | decode / encode JSON, `isOk()`, `stringOf()` |
| `remote/session/SessionHandshake.kt` | `runSessionHandshake`: msg1, chờ msg2 timeout 5 s, 4401 trên LAN thì lưu `revoked`, `ProtoTooOld` ra `minProto` |
| `remote/session/HelloInfo.kt` | `HelloInfo`, `cleanHelloText`, `androidOsLabel`, `CachedHelloInfo` (timeout 3 s, cache 1 lần) |
| `remote/session/data/AndroidHelloInfo.kt` | Đọc `PackageManager` (versionName, versionCode) + `Build` (model qua `friendlyDeviceName`, `Android <release>`) |

## Quyết định

- Chunk 60 KiB và reassemble nằm trong Rust (`SecureChannel.seal/open`), Kotlin không tự chia.
- `seal` + `sendBinary` chạy trong 1 lock: nonce Noise tăng theo thứ tự seal, gửi lệch thứ tự là desktop giải mã lỗi.
- `events` / `ptyOutput` là `SharedFlow` buffer 256, `emit` có backpressure (không mất byte pty). Subscriber phải đăng ký trước `start()` (`MachineConnection` dùng `CoroutineStart.UNDISPATCHED`).
- Lỗi giải mã / frame trong loop: đóng socket 4400, `closed` trả 4400 (giống Dart).
- Ping từ desktop khi phone không chờ ping thì trả lại 1 ping (giống Dart). Desktop hiện không tự gửi ping nên không có vòng lặp.
- Pairing tối thiểu chỉ nằm trong test (`GatewayIntegrationTest.pair`), không tạo API production; `remote/pairing` để MC-A6.
- Không thêm chuỗi UI nào nên không tạo `strings_remote.xml`.

## Test

- `RemoteSessionTest` (7): id base36, JSON quá 1 MiB bị chặn tại chỗ, đóng thì `offline`, pty echo + event, RTT LAN, ping text relay, cipher lỗi ra 4400.
- `HelloInfoTest` (4): port `hello_info_test.dart` + loader timeout / cache.
- `GatewayIntegrationTest` (1): chạy `fake_gateway` thật (`apps/mobile/rust`, tự `cargo build` nếu thiếu, `Assume` khi không có cargo), pair qua QR, nối LAN qua OkHttp, `hello`, `resync`, pty echo. Process gateway luôn bị dừng ở `finally`.

## Chưa kiểm

- Chưa chạy trên máy thật / emulator (OkHttp trên Android, cleartext `ws://` đã cho phép trong `network_security_config.xml`).
- Chưa thử relay thật (`wss://`), chỉ có fake.
