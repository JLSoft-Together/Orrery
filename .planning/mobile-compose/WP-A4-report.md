# WP MC-A4 report: `remote/connection` + `remote/discovery`

Ngày 2026-12-15. Port 1:1 từ `connection.dart`, `connect_route.dart`, `lan_dialer.dart`, `link_rules.dart`, `connection_config.dart`, `network_watcher.dart`, `discovery.dart`.

## File

| File | Vai trò |
|---|---|
| `remote/connection/MachineConnection.kt` | State machine: LAN rồi relay, backoff, keepalive, 44xx, nền / foreground, `refresh`, `retryNow`, generation counter |
| `remote/connection/ConnectionConfig.kt` | `ConnectionConfig` (ms), `ConnectionDeps`, `NetworkWatcher`, `NoNetworkWatcher` |
| `remote/connection/LinkRules.kt` | Thuần: `classifyClose`, `helloFailure`, `retryDelay`, `hintFor`, `isDead` |
| `remote/connection/BackoffGate.kt` | Chờ backoff, `wake()` bỏ qua lượt chờ |
| `remote/connection/LanDialer.kt` | `openLan` (lastHost song song mDNS, budget 1.5 s, sàn 500 ms), `openRelay` (token hết hạn thì không chạm relay), `openRoute` |
| `remote/connection/ConnectRoute.kt` | `helloFields` / `sendHello` (caps `chat`, `clip`), `startKeepalive` (ping đầu sau 3 s trên LAN, 30 s một lần, chết sau 75 s), `closeCodeAfterOffline` (500 ms) |
| `remote/connection/MachineUpdates.kt` | `routeUpdate` thuần + `rememberRoute`, `storeRelayToken`, `markRevoked` |
| `remote/connection/RelayUrls.kt` | `/p/<id>?t=` và `?pt=`, encode khớp Dart `Uri.encodeComponent` / `encodeQueryComponent` (đã so với `dart`) |
| `remote/connection/ConnectionModule.kt` | Factory cho `AppGraph`: deps thật (Rust, OkHttp, NSD, ConnectivityManager, HelloInfo), 1 `MachineConnection` mỗi máy |
| `remote/connection/data/AndroidNetworkWatcher.kt` | `registerDefaultNetworkCallback`, signature `wifi` / `mobile` / `ethernet` / `vpn` / `bluetooth` ghép `+`, mất mạng = `none` |
| `remote/discovery/LanDiscovery.kt` | `LanEndpoint`, `LanDiscovery`, `NoDiscovery`, `DiscoveryRules` (`_orrery._tcp`, khoá `machine` / `machineId` / `id`, chỉ IPv4) |
| `remote/discovery/data/NsdLanDiscovery.kt` | `NsdManager` discover + resolve tuần tự (resolve chỉ 1 lần một lúc) |

`AndroidManifest.xml`: thêm `ACCESS_NETWORK_STATE`.

## Hành vi (giữ nguyên bản Flutter)

- Thứ tự: `discovering` rồi `handshaking` rồi `ready`; session drop thì `reconnecting` + `attempt`, rồi `retryInMillis` + `retrySetAtMillis` cho countdown.
- Backoff 1, 2, 4, 8, 16, 30 s; 4429 luôn chờ 30 s; nối thành công thì reset.
- 4401 trên LAN handshake hoặc event `device.revoked`: lưu `revoked = true` qua `MachineRepository.save`, dừng hẳn. 4426 / reply `proto`: `ProtoTooOld` + `minProto`, dừng. 4503: `DesktopAbsent` (hoặc hint `RemoteOff` / `Restarting`).
- Nền: sau 30 s đóng socket, state `Idle` + `Background`; foreground trong 30 s thì `resync` + `ws.get`, sau 30 s thì nối lại. Không foreground service.
- Mạng đổi: nối lại ngay; mất mạng: `NetworkLost`, có mạng lại thì thử ngay.

## Đổi so với Dart

- `retryNow()` mới (MC-G6 held retry): đang chờ backoff thì bỏ lượt chờ, reset `attempt`; đang thử dở thì lần fail sau thử ngay. Không làm gì khi ready, idle, terminal.
- `HelloInfo` nằm trong `ConnectionDeps.helloInfo` thay vì `ConnectionConfig.info`.
- Các method public chạy trên dispatcher của scope (`ConnectionModule` dùng `Dispatchers.Default.limitedParallelism(1)`) nên state chỉ đổi trên 1 luồng như Dart.
- `onTransition` (internal) chỉ để test thấy mọi state, vì `StateFlow` gộp state trung gian.

## Test

- `MachineConnectionTest` (18) + `MachineConnectionLifecycleTest` (12): port đủ case `connection_test.dart` (LAN trước, relay sau 1.5 s, mDNS, backoff, reset backoff, 4401, 4426, 4503, 4429, token hết hạn, handshake timeout, drop giữa handshake, `device.revoked`, mạng đổi, nền / foreground, request timeout, lỗi `denied`, keepalive LAN / relay, peer im 75 s, token mới từ hello, 2 máy song song, hello info) + `retryNow`, countdown, `disconnect`, `readySessions`. Virtual time `kotlinx-coroutines-test`, Turbine.
- `LinkRulesTest` (8): luật thuần, URL relay, discovery, `routeUpdate`.
- `:app:testDebugUnitTest` toàn bộ: 106 test xanh.

## Chưa kiểm

- `NsdLanDiscovery` và `AndroidNetworkWatcher` chưa chạy trên máy thật. Android 17 (targetSdk 37) có thể cần quyền mạng local mới cho mDNS / LAN, cần soát khi QA.
- Signature mạng chỉ theo loại transport như Flutter: đổi từ wifi A sang wifi B không nối lại ngay, chờ keepalive (max 75 s).
