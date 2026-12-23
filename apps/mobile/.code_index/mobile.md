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

## Android + cập nhật trong app

Chi tiết: `archive/mobile-update-v4.md` (manifest, intent-filter, icon; `lib/update/`, `updateProvider`; mục Test cũ: `test/support/` fakes, `connection_test`, `pairing_test`, `push_*_test`).

## APK qua relay (G16) + Trạng thái máy (G12)

- `install/apk_offer.dart`: thêm `ticket` (`^[A-Za-z0-9_-]{16,64}$`), `version` (40), `notes` (240); hợp lệ khi có url LAN hoặc ticket. `ApkError.relay`.
- `install/apk_relay.dart::RelayApkSource` (`ApkRelay`): lệnh `apk.chunk {ticket, offset}` khúc 262144, kiểm offset / total / b64, lỗi `relayErrorOf` (invalid, expired, used -> expired; offline -> relay; còn lại interrupted). `apk_relay_link.dart::relayFor` giữ máy live qua `openMachinesProvider.enter/leave`, chờ link ready 25 s.
- `ApkInstallFlow(relay:)`: thử LAN, lỗi mạng (không phải 4xx) mới rơi relay; `route` (`ApkRoute.wifi/relay`) hiện ở sheet cùng version + notes. Test `apk_relay_test`.
- `ui/model/machine_state_model.dart` (thuần: `MachineState.parse` max 6 project, `canHandoffRole(hello)`: thiếu `role` = full), `ui/workspace/machines_state_page.dart` (thẻ mỗi máy, lệnh `machine.state`, chưa nối thì `RemoteHost.peek`; `ws.handoff {paneKey, name}` chỉ điền sẵn), `machine_state_parts.dart`. Vào từ `MachineSheet` (`machine-switch-states`). Chuỗi `ms*` ở `tool/arb_state.mjs`. Test `machine_state_model_test`, `machines_state_page_test`.
- Cũ (khởi động an toàn, skeleton): `archive/mobile-boot-skeleton.md`.

## Role máy (F14) + push clash / crash

- `remote/device_role.dart` (thuần: `DeviceRole` view / chat / full, `parseDeviceRole` thiếu = full, lạ = view, `isShellText`, `canSendText`, `isRoleDenied`), `remote/role_provider.dart::machineRoleProvider(machineId)` đọc `hello.role`; `MachineStore` nhận event `device.role` ghi đè `hello.role`.
- Full-only thêm (ngoài composer / terminal / Run / handoff / máy test): pane open/close/rename/move/reopen/compact, file save, git stage/commit/discard, branch.*, checklist, clip, ảnh upload (`ui/role_gate.dart::requireFull`). Lỗi `detail:'role'` toast chung `errRoleDenied` qua `errorText` / `viewerErrorText`. Chưa khoá: prompts.save/delete (toast lỗi chung). Test `device_role_test`, `role_gate_test`.
- Push `clash` / `crash` (`alertKinds`, `isForcedKind`: hiện cả khi app mở và khi pause): kênh `alerts` (`local_notifier.dart`), tag `<machine>:<kind>`, payload thêm `k`. Chạm: clash có `p` mở pane, không thì mở máy; crash -> `orrery-remote://m/<id>/testdev` (`PaneLink.testDev`, `opensTestDev` cần cap `qadev`, thiếu thì chỉ mở máy). Test `push_alert_test`.

## Pipeline (G8) + subagent theo thời gian (G9) + lối vào Home (G12)

- `ui/pipeline/pipeline_model.dart` (thuần: `PipelineData.parse`, `buildCards` cột waiting / running / todo / done giống desktop `buildBoard`, gate / failed lên đầu, `canMerge` cần diff chưa merge), `pipeline_fetch.dart::fetchPipeline` (`pipeline.get`, chưa nối thì `peek`), `pipeline_page.dart::PipelinePage(machineId)` (skeleton, lỗi + Thử lại tại chỗ, Mở pane, Merge qua `ws.merge` chỉ điền sẵn, khoá khi không full), `pipeline_cards.dart`. Vào từ nút trên `MachineStateCard`.
- `ui/monitor/subagent_timeline_model.dart::parseSubTimeline` (từ `snapshot.agents`, chỉ tên / status / giờ, max 60 thanh) + `subagent_timeline.dart::SubagentTimelineStrip` (gập được, dưới `ChatHeader`, `Ticker1s` khi còn thanh chạy). `monitor_model.dart::railOfStatus` công khai.
- `app/home_states_tile.dart::HomeStatesTile` (Home, mở `MachinesStatePage`). Chuỗi `pip*` / `stl*` ở `tool/arb_pipeline.mjs`. Test `pipeline_model_test`, `pipeline_page_test`.
- Open in Orrery (23/12, ngoại lệ 18): `ui/adopt/adopt_model.dart` (thuần: payload `session.adopt` list / start / confirm / cancel / wait, parse plan idle / busy / asking / gone + stage, text theo plan + lý do lỗi, `canAdopt` = role chat / full), `adopt_controller.dart::AdoptController` (start, confirm gửi `stamp`, long-poll `wait` 8 s tới stage cuối, cancel khi đang chờ), `adopt_provider.dart::externalIdsProvider` (gọi `op:"list"` khi link ready + khi chữ ký status terminal đổi; role `view` không gọi; điện thoại không nhận event `ccm:session-adopt-event`), `adopt_sheet.dart` (`ExternalTag` "Ngoài Orrery", `AdoptButton`, bottom sheet có shimmer lúc start, không chặn cả màn). Gắn vào `SessionCard` (tag + nút), `SessionRow` (tag), `SessionDetailPage` (nút). Chuỗi `adopt*` trong `app_en.arb` / `app_vi.arb`. Test `adopt_test`.
