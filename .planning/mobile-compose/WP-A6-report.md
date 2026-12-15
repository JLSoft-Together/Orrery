# WP MC-A6: Pairing (Kotlin + Compose)

## Kết quả

- `remote/pairing`: port 1:1 `pairing.dart` + `pair_routes.dart`. LAN song song (QR v2 `lan[]` + mDNS, budget `pairLanBudgetMillis`), lỗi trước msg3 thì sang relay `/p/<id>?pt=<ticket>` (chỉ khi QR có `relay` + `pt`), lỗi sau msg3 không fallback. `PairFailure` 8 loại map giống Dart. Lưu `Machine` qua `MachineRepository`, dùng `KeyStore` identity + device name.
- `feature/pairing/{api,domain,data,ui,di}`: `PairingRoute(qr?, fromShell, fromLink)`, `PairIntents.take()` (deep link `orrery-remote://pair?q=` + extra `pairQr` từ adb), `PairLinkInbox` (dedupe 2s, giữ request tới khi nav sẵn sàng), `PairLinkParser`, `PairConfirmRules` (nguồn, địa chỉ, chặn khác subnet /24), CameraX + ML Kit (QR only), quyền camera có rationale + settings fallback, tab nhập mã chỉ ở debug (giống Flutter).
- UI dùng kit (`OrreryTopBar`, `OrreryButton`, `OrrerySegmented`, `OrreryTextField`, `NoticeCard`, `OrreryBottomSheet`) + token `Orrery.colors/type/spacing/shape`. Không có `Color(0x` / `FontFamily(`.
- App Link `https://orrery-relay.jinvu.workers.dev/o/...` là pane link, Flutter không pair ở đó, nên không xử lý ở WP này.

## Quyết định

- Sau khi pair OK: `onPaired(machine)` (lead gắn `host.start(id)` + `lastMachine.write(id)`), lỗi trong callback không làm hỏng trạng thái success.
- Exception không phải `PairException` trong VM map thành `Network` (Dart để crash).
- Scanner: sau failure, cùng mã QR bị bỏ qua tới khi bấm Retry, tránh vòng lặp pair liên tục mỗi frame.
- Deep link `fromLink` với QR chỉ có `127.0.0.1` bị chặn khác mạng (giữ nguyên bản Flutter). Đường USB dùng extra `pairQr`.
- `@OptIn(ExperimentalMaterial3Api::class)` cần ở `PairScreen` vì `OrreryBottomSheet` có default `rememberModalBottomSheetState()` experimental, nên kit có thể tự opt-in phía trong để feature không phải opt-in.

## Test

- JVM: `PairingTest` (15, port `pairing_test` + `pair_routes_test`), `PairRulesTest` (7), `PairLinkTest` (10, `pair_link_test` phần parser / subnet / confirm / dedupe), `PairViewModelTest` (7, Turbine), `PairScreenTest` (3, Robolectric Compose: route LAN rồi relay, failure + Retry, confirm sheet có tên máy, link bị chặn ẩn nút Pair).
- `GatewayIntegrationTest` giờ pair qua `Pairing` + `RustPairCrypto` với `fake_gateway` thật.
- `:app:testDebugUnitTest` xanh (191 testcase).

## Emulator (API 37, `.dev`)

- `fake_gateway 47811` + `adb reverse tcp:47811`, `am start -e pairQr '<qr>'`: confirm sheet "Pair with Fake Desktop?", "Via USB cable", "Over USB cable". Bấm Pair: logcat `link Discovering`, `Handshaking Lan`, `Ready Lan`, quay về Home.
- `am start -a VIEW -d 'orrery-remote://pair?q=<qr>'`: sheet "Opened from a web page", "Address 127.0.0.1", "This code is not on the current Wi-Fi network", không có nút Pair (đúng Flutter). Cancel về Home.
- Log `OrreryPair` chỉ nằm trong `AppGraph` bản worktree để verify, không đưa vào main.

## Chưa verify

- Relay route với server thật: `fake_gateway` không phát ticket `pt` và relay URL là giả, chỉ test bằng fake JVM.
- Camera scan trên máy thật (emulator không có QR thật).
