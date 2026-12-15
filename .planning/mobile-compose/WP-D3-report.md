# WP MC-D3 report (xong 2026-12-16)

Làm tuần tự trong main tree, chưa commit. Đường dẫn dưới `apps/android/app/src/main/kotlin/dev/ccm/orrery/remote/`.

Trạng thái: `:app:testDebugUnitTest :app:verifyRoborazziDebug` xanh, 1611 test, 0 fail. Chưa thử emulator / máy thật (App Link `autoVerify` cần `assetlinks.json` phía relay).

## Hành vi (port `app/{deep_link_host,pane_link}.dart`)

- `parseDeepLink` (domain, thuần): `orrery-remote://m/<id>`, `/queue`, `/testdev`, `/p/<pane>` (+ `?menu=<sig>&i=<1..99>`, `?stop=1`), `orrery-remote://sleep`, App Link `https://orrery-relay.jinvu.workers.dev/o/<id>/<pane>`. Regex id / sig / pane như Flutter; menu sai thì rơi về mở pane; host / scheme lạ, `http`, path lạ -> null.
- Pair link (`orrery-remote://pair?q=`) vẫn qua `PairIntents` / `PairLinkInbox` có sẵn (A6); thêm: `lockIfExpired()` khi nhận, và `AppNav` chỉ mở `PairingRoute` khi `lock.shut == false` (giữ tới khi mở khoá).
- `DeepLinkInbox`: dedupe cùng link trong 2 s, `lockIfExpired()` khi nhận, giữ `pending` tới khi `DeepLinkHost` thấy `shut == false` mới consume. Mọi đường vào (VIEW intent trong `MainActivity.takeLink`, tap thông báo / nút push qua `push.links` collect ở `AppGraph.startHost`) đi qua inbox này, nên qua lock gate F2.
- `DeepLinkRunner` (engine): máy lạ / đã thu hồi -> toast `link_unknown_machine`; chọn máy (`MachineSwitcher.switchTo`), reset back stack = Home + trang máy (`machineHomeRoute`); `queue` -> `QueueRoute`; `testdev` -> `TestDevRoute` chỉ khi có cap `qadev`; pane -> chờ workspace tối đa 20 s (không toast khi hết giờ), pane không còn khi workspace tươi -> toast `link_pane_gone`; mở `ChatRoute` (agent + chat bật) hoặc `TerminalRoute`.
- Menu link (`?menu=&i=`): chỉ role chat trở lên (RoleGate, toast nếu thiếu), `MenuAnswerer` kiểm `sig` còn khớp menu hiện tại (không khớp -> toast `push_menu_stale`), có cửa sổ Hoàn tác 3 s. Stop link (`?stop=1`): chờ link Ready + không stale max 20 s (hết thì toast `stop_offline`), role chat, hộp xác nhận `StopPromptHost`, sau khi gửi hiện thông báo "stopped" (`PushEntry.showStopped`, mới). Link không bao giờ gửi text prompt; không có menu / stop thì chỉ mở màn.
- `DeepLinkHost` (Compose, vẽ trên `NavDisplay`): chạy runner, hiển thị toast, `StopPromptHost`, `MenuUndoHost`.
- `Navigator.reset(keys)` (thêm keys mới rồi bỏ cũ, không để stack rỗng).
- Manifest: filter VIEW thêm host `m`, `sleep`; filter App Link `https` `orrery-relay.jinvu.workers.dev` `/o/` `autoVerify`.

## File mới

- `feature/deeplink/api/{DeepLinkInbox,LinkPort}.kt`; `domain/{DeepLink,PanePeek}.kt`; `engine/DeepLinkRunner.kt`; `ui/DeepLinkHost.kt`; `di/{DeepLinkModule,GraphLinkPort}.kt`.
- Test `feature/deeplink/`: `DeepLinkParseTest` (8 + `PushLinkRoundTripTest` 1, pushLink -> parse khớp), `DeepLinkRunnerTest` (15), `DeepLinkHostTest` (2: giữ link khi khoá, mở sau khi mở khoá; link pane thường không gửi lệnh nào).

## File sửa

`MainActivity.kt` (`takeLink`, pair lock), `core/di/AppGraph.kt` (`deepLink`, collect `push.links`), `core/nav/{AppNav,Navigator}.kt`, `feature/push/{api/PushEntry,di/PushModule}.kt` (`showStopped`), `AndroidManifest.xml`.

## Còn treo

- Chưa thử emulator / launcher thật; `assetlinks.json` cho App Link phía relay chưa kiểm.
- `Navigator.reset` mất back stack cũ khi mở link (giống Flutter `popUntil first` + push).
- Không có ảnh Roborazzi mới (không có màn mới, chỉ toast / dialog dùng chung).
