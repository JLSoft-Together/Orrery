# apps/mobile index (Orrery Remote, Flutter)

Hợp đồng: `docs/remote-integration.md`. Crypto + frame ở crate `apps/core/crates/core-remote-proto`, Dart gọi qua FRB 2.13.

Cũ (nhiều máy U3/F9, share F10, review diff F11, sleep F12): `archive/mobile-v114-f12.md`.

## Rust (rust/)

- `src/api/remote.rs` (FRB, không IO): `decode_qr`, `pair_start`, `session_start`, `SecureChannel.seal / open` (khúc 60 KiB), `RemoteError`.

## Dart lib/remote/

- `crypto.dart` (`RemoteCrypto`, `SecureLink`, `PairHandshake`, `SessionHandshake`), `crypto_rust.dart` (`RustRemoteCrypto`), `wire.dart` (`WireSocket`, `Inbox`, `IoWireSocket`).
- `protocol.dart::RemoteSession`: frame json / pty / ping, `request(t, fields)` timeout 10 s theo `id`; `CloseCode` 44xx.
- `connection.dart::MachineConnection`: state machine (`LinkState` trong `link_state.dart`), LAN rồi relay, backoff 1-2-4-8-16-30 s, keepalive 30 s chết sau 75 s; 4401 -> revoked, 4426 -> protoTooOld, 4503 -> desktopAbsent.
- `connect_route.dart` (`openRoute`, `sendHello`, `startKeepalive`), `link_rules.dart` (`classifyClose`, `rememberRoute`, `markRevoked`), `connect_attempt.dart`, `lan_dialer.dart`, `session_handshake.dart`.
- `pairing.dart::Pairing.pair(qr, onRoute:)`: LAN trước (`pair_routes.dart`), lỗi trước msg3 thì thử relay (`/p/<id>?pt=`); `PairFailure`.
- `machines.dart`: `Machine`, `RelayToken`, `MachineRepository`; token ở secure storage.
- `store.dart::MachineStore` / `MachineView`: snapshot theo `seq`, `ws.patch` theo `rev`, lệch -> `ws.get`; `json_patch.dart` (RFC 6902).
- `pty_stream.dart::PtyStreams`: tối đa 4 attach, input gộp 30 ms, suspend / resume khi nền.
- `cache.dart::MachineCache` (snapshot + workspace + tail mỗi pane), `remote_host.dart::RemoteHost` (bundle connection + store + pty mỗi máy), `providers.dart` (`machinesProvider`, `linkProvider`, `machineViewProvider`).

## App, bảo mật, push, deep link

- `main.dart`: RustLib init, `buildRemoteHost()`, lifecycle -> `setForeground`, `AppLock.load()` trước `startAll`.
- `app/home_page.dart`, `app/machine_card.dart`, `app/pair_page.dart`, `app/bootstrap.dart`, `app/deep_link_host.dart` (link giữ tới khi mở khoá), `app/pane_link.dart::parsePaneLink`, `app/stop_action.dart::runStopAction`.
- `security/app_lock.dart::AppLock` (timeout everyOpen / 15 phút / 1 giờ / 4 giờ, mốc trong RAM), `lock_gate.dart::LockGate`, `device_auth.dart`, `privacy_screen.dart` (FLAG_SECURE).
- `push/push_service.dart::PushService` (`push.register` / `push.unregister`, `sealOk`), `push_seal.dart::openSeal` (X25519 + HKDF + ChaCha20), `push_background.dart`, `local_notifier.dart`, `push_present.dart::PushPresenter`.

## UI lib/ui/ + lib/l10n/

- `ui/theme/orrery_theme.dart::buildOrreryTheme`, `orrery_colors.dart` (`OrreryColors`), `orrery_shape.dart`; `ui/kit/` (barrel `kit.dart`: `OrreryChip`, `OrreryCard`, `OrreryButton`, `LinkPill`, `ConnectionBanner`, `AnimatedItems`, `ShakeBox`).
- `ui/workspace/workspace_page.dart` (`_Shell` / `WorkspaceShell`, tab Workspace, Quỹ đạo, Inbox, Cài đặt), `tab_page.dart`, `mission_page.dart`, `inbox_page.dart`, `open_pane_page.dart`, `connection_gate.dart`, `machine_scope.dart`.
- `ui/chat/chat_home_page.dart::ChatHomePage` (hộp thư), `chat_screen.dart::ChatScreen`, `chat_controller.dart::ChatController`, `chat_nav.dart::openSession` (agent + chat -> ChatScreen, còn lại -> TabPage).
- `ui/terminal/terminal_pane.dart` (không gửi `pty.resize`; `pty.ready` xoá terminal), `permission_bar.dart`, `anchored_terminal.dart`.
- `ui/monitor/` (monitor_page, session_detail_page); `ui/viewers/`; `ui/model/workspace_model.dart`, `inbox_model.dart`; `ui/machine_api.dart::MachineApi`.
- `lib/l10n/app_{en,vi}.arb`: thêm key vào `tool/gen_arb.mjs` + arb (append), rồi `flutter gen-l10n`. KHÔNG chạy gen_arb.
- G21 Máy test: `ui/testdev/test_dev_model.dart` (thuần: `TestDevView`, `TestAction` 5 nút, `actionEnabled` khoá khi không `full` / máy chưa ready / thiếu APK, `TestShot.parse` JPEG max 400 KiB, `testErrorOf`), `test_dev_page.dart` (lệnh `qa.devices` / `qa.shot` / `qa.act`, Xoá dữ liệu + Cài lại qua `authorizeNow` trước, ảnh chỉ giữ RAM, nút Run log mở `RunLogPage`). Mục trong `viewer_menu.dart` khi desktop có cap `qadev`. Chuỗi `qd*` ở `tool/arb_testdev.mjs`. Test `test_dev_model_test.dart`.

## Android

- `network_security_config` (cleartext), minSdk 24, `MainActivity` (FlutterFragmentActivity), intent-filter `orrery-remote://m/`, https relay `/o/`, `SEND`; channel `attention`. iOS đã bỏ (iPhone dùng `apps/pwa`).
- Icon: `mipmap-*` ic_launcher / foreground / monochrome + `mipmap-anydpi-v26`, nền `@color/ic_launcher_background`; nguồn `apps/web/public/favicon.svg`.

## Cập nhật trong app

- `lib/update/`: `update_rules.dart` (thuần: semver, `parseRelease`, `pickApk`, `shouldCheck` 12 giờ, key `update.lastCheck.v1.<version>`), `update_feed.dart` (GitHub `releases/latest`, repo public, không token), `update_source.dart` (theo redirect, host allow list).
- `update_controller.dart::updateProvider` (`checkOnLaunch` từ `main.dart`; nhớ bản tìm thấy ở `update.found.v1`, ẩn banner `update.dismissed.v1`), `update_panel.dart` dùng lại `ApkInstallFlow`, `update_tile.dart` trong Settings (chấm trên tab Settings qua `NavItem.dot`), `update_banner.dart` (banner đóng được ở Home + `UpdatePage`). Không digest thì không cài.
- Vòng lặp version: APK release có thể mang versionName cũ (4.1.1 dùng lại APK 4.0.11, chủ ý). Khi mở trình cài ghi `update.pending.v1`; lần mở sau nếu `PackageInfo.updateTime >= at` thì chuyển sang `update.installed.v1`, so version dùng `effectiveVersion` (max của versionName và bản đã cài). Pending quá 1 ngày bị bỏ.

## Test

- `test/support/` (fakes, ui_fakes, ui_samples), `connection_test`, `pairing_test`, `multi_machine*_test`, `push_*_test`, `integration_test` (tag `integration`, cần `cargo build --examples`).
- fake_async: không `await` `StreamSubscription.cancel()` của broadcast stream. F10: `share_*_test`. U2: `read_text_test`, `terminal_u2_test`. F11: `review_model_test`, `review_ui_test`. Update: `update_{rules,controller,panel}_test`.

## APK qua relay (G16) + Trạng thái máy (G12)

- `install/apk_offer.dart`: thêm `ticket` (`^[A-Za-z0-9_-]{16,64}$`), `version` (40), `notes` (240); hợp lệ khi có url LAN hoặc ticket. `ApkError.relay`.
- `install/apk_relay.dart::RelayApkSource` (`ApkRelay`): lệnh `apk.chunk {ticket, offset}` khúc 262144, kiểm offset / total / b64, lỗi `relayErrorOf` (invalid, expired, used -> expired; offline -> relay; còn lại interrupted). `apk_relay_link.dart::relayFor` giữ máy live qua `openMachinesProvider.enter/leave`, chờ link ready 25 s.
- `ApkInstallFlow(relay:)`: thử LAN, lỗi mạng (không phải 4xx) mới rơi relay; `route` (`ApkRoute.wifi/relay`) hiện ở sheet cùng version + notes. Test `apk_relay_test`.
- `ui/model/machine_state_model.dart` (thuần: `MachineState.parse` max 6 project, `canHandoffRole(hello)`: thiếu `role` = full), `ui/workspace/machines_state_page.dart` (thẻ mỗi máy, lệnh `machine.state`, chưa nối thì `RemoteHost.peek`; `ws.handoff {paneKey, name}` chỉ điền sẵn), `machine_state_parts.dart`. Vào từ `MachineSheet` (`machine-switch-states`). Chuỗi `ms*` ở `tool/arb_state.mjs`. Test `machine_state_model_test`, `machines_state_page_test`.
- Cũ (khởi động an toàn, skeleton): `archive/mobile-boot-skeleton.md`.
