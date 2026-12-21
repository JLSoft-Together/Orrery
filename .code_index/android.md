# android: Orrery Remote Kotlin + Compose (`apps/android`)

App điện thoại viết lại (plan `.planning/PLAN-mobile-compose.md`; report `.planning/mobile-compose/{P0-report,WP-*-report}.md`). Flutter `apps/mobile` vẫn là bản ship tới cutover, chỉ hotfix.

## Đường vào

- Build local: `node apps/android/tool/build.mjs [debug|test|device|rust|all] [--skip-rust] [--same-id] [--abis=arm64-v8a]`; Gradle: `cd apps/android && ./gradlew -Porrery.skipRust=true :app:testDebugUnitTest :app:verifyRoborazziDebug :app:assembleDebug`. Không build release.
- Robolectric `@Config(sdk = [35])` (Java 17); Roborazzi ảnh tham chiếu `app/src/test/screenshots`, ghi `:app:recordRoborazziDebug`.
- l10n: `node apps/android/tool/arb2xml.mjs` sinh 1 lần `res/values{,-vi}/strings_arb.xml` (849 key, snake_case; `=0` -> thêm `<key>_zero`, dùng `core/i18n/Plurals.kt quantityResource`). Chuỗi mới: cặp `strings_<khu>.xml` (`core`, `kit`, `home`, `pairing`...). `StringsParityTest` soát key + placeholder en / vi.
- Version: `version.properties` từ `tool/sync-version.mjs`.

## Tầng

| Path (`app/src/main/kotlin/dev/ccm/orrery/remote/`) | Vai trò |
|---|---|
| `App.kt`, `MainActivity.kt` | `graph.start()` (crash guard, boot), theme `AppPrefs.theme` |
| `core/di/AppGraph.kt` | DI tay: `secretStore` (thô, chỉ migrator), `secureKv` (chờ migration), `prefs`, `db`, `cacheBlobs`, `machines`, `keyStore`, `lastMachine`, `foreground`, `connections`, `machineCache`, `host`, `boot` (bước `migration` rồi `host`) |
| `core/{log,crash,lifecycle,prefs,db,bootstrap,secret,time,i18n,nav}` | `AppLog`; `CrashGuard`; `AppForeground`; DataStore `AppPrefs`; Room `OrreryDb` v1 (`machine_cache`, schema `app/schemas`); `BootRunner` + màn boot lỗi / thử lại; `SecretStore` AES-GCM Keystore alias `dev.ccm.orrery.remote.secret.v1`, prefs `orrery_secret_v1`; Navigation 3 |
| `core/theme`, `core/kit` | Design system (mục dưới) |
| `remote/machines` | `Machine`, `RelayToken`, `MachineRepository` (`files/machines.json`, cùng format Flutter), `KeyStore` identity, `LastMachineStore`, `launchMachineId` |
| `remote/wire`, `remote/session` | `WireSocket` OkHttp, `Inbox`, `RemoteSession` (request 10 s theo id, events / pty `SharedFlow`, keepalive), handshake, `HelloInfo` |
| `remote/connection`, `remote/discovery` | `MachineConnection` (LAN rồi relay, backoff 1-2-4-8-16-30 s, keepalive 30 s chết 75 s, close 4401/4426/4429/4503, `retryNow` = held retry), `ConnectionModule`, `AndroidNetworkWatcher`, `NsdLanDiscovery` |
| `remote/store`, `remote/cache`, `remote/caps`, `remote/role` | `MachineStore` (reducer thuần `MachineReducer`, `JsonPatch` RFC 6902, `ws.get` khi lệch rev), `MachineCache` qua `CacheBlobStore` (Room), caps, `DeviceRole` |
| `remote/host/RemoteHost.kt` | Gom connection + store theo máy: `startAll`, `setLive`, `peek`, `forget`, `setForeground`, `setLocked` (pty ở MC-B2) |
| `remote/pairing`, `feature/pairing` | Ghép QR / deep link `orrery-remote://pair`, route LAN / relay (MC-A6) |
| `remote/command`, `remote/link` | Lớp lệnh chung (`MachineCommands`, `SessionCommands`, `HostCommands`, `CommandResult`, `ConnFailure`, `requireFull` / `requireChat`), MC-B5: `PaneKeys` (`ws.keys`, `ws.menu`), `RoleGate`, `RemoteMenu` (model menu duy nhất), `DangerRules` (`hello.dangerRules`); `CalmTracker` grace 3 s + `LinkReasonText` dùng chung Home / workspace |
| `feature/*` (home, workspace, chat, terminal, actions, prompts, queue, monitor) | Xem `android-features.md` |
| `feature/migration` | MC-A8: `SecretMigrator` chuyển secure storage Flutter sang `SecretStore`, verify rồi xoá store cũ, tombstone prefs `orrery_migration_v1`; `PairAgainRoute` khi thiếu identity |

## Design system (`core/theme` + `core/kit`)

- Feature chỉ ghép component kit + token. Konsist `DesignSystemRulesTest` cấm `Color(0x`, `FontFamily(` trong `feature/**`; `LayerRulesTest` cấm android trong `domain` / `engine`, feature chỉ gọi nhau qua `api`, file <= 400 dòng.
- Token: `Orrery.colors` (light / dark như `orrery_colors.dart`), `Orrery.type`, `Orrery.spacing` (xxs 2 .. xxl 32 dp), `Orrery.shape` (card 10, control 8, sheet 14, pill), `Orrery.motion` (`reduced` theo ANIMATOR_DURATION_SCALE). Chỉ theme sáng + tối.
- Action: `OrreryButton` (Primary / Secondary / Ghost / Danger, loading), `OrreryIconButton`, `ViewModeButton`, `OrreryFilterChip`, `OrrerySegmented`.
- Status (icon + chữ + màu): `OrreryChip` (10 tone), `StatusBadge`, `RailChip`, `AgentTile`, `PulseDot`, `LinkPill`, `LinkChip`.
- Surface: `OrreryCard`, `SectionLabel`, `ListRow`, `OrreryTopBar`, `OrreryBanner`, `NoticeCard`, `ConnectionBanner` (lý do + countdown + "Thử lại ngay"; cha quyết deadline 3 s).
- Input: `OrreryTextField`, `OrrerySearchField`, `NameDialog`, `ExpandableText`.
- State: `UiState<T>` + `StateHost`, `EmptyState`, `ErrorState`, `ErrorRetry`, `LoadingState`, `ShimmerHost` + `SkeletonBlock/Lines/Rows` (1 infinite transition chung).
- Badge: `OrreryIconTile`, `LinkDot`, `CountBadge`; `rememberNowMillis`.
- Overlay: `OrreryBottomSheet`, `OrreryDialog`, `ConfirmDialog`, `OrreryToastHost`. Helper: `Modifier.shake`, `pressScale`, `quietSize`, `rememberCountdown`.

## Bất biến

- Không comment trong code (mọi loại). "Tại sao" ghi ở đây hoặc `.planning/mobile-compose/`.
- Cùng applicationId + cert Flutter; debug `.dev`, `-Porrery.sameId=true` chỉ khi thử migrator.
- Migration là bước boot bắt buộc: lỗi tạm chặn vào app (không sinh identity mới), 3 lần lỗi thì tombstone `failed:<reason>`; xoá store Flutter ngay khi mọi key đọc lại khớp.
- `seal` + `sendBinary` chạy dưới 1 lock (nonce Noise đúng thứ tự). Pty `SharedFlow` emit chờ, không rơi byte.
- Không log secret / token / nội dung session / QR. `testkit` của `ffi-remote` chỉ bật ở debug.
- Outbox (MC-G1) chỉ text; app không tự trả lời menu.

## Liên kết

Hợp đồng `docs/remote-integration.md`, app cũ `apps/mobile/.code_index/mobile.md`, `protocol.md`, `rust-core.md`, desktop kit `.planning/native-ui/SPEC-04-design-system.md`.

## MC-C1 (hardening)

- Roborazzi chuẩn là mac; ghi baseline lọc `recordRoborazziDebug --tests '*X*'`, không ghi cả bộ.
- Home: `HomeModel.phase` (`HomePhase` Connected / Connecting / Offline, `homePhaseOf`); Offline thì `OfflineNotice` (icon CloudOff + chữ + nút "Thử lại" gọi `onReconnect` mọi máy chưa revoked), nhãn section theo phase (`home_section_*`, thay `home_connected` sai nghĩa).
- App lock: `AppLock.load` khi chưa có `applock.enabled` thì mặc định = `!isDeviceInsecure()`; khoá đã lưu thì giữ nguyên; `applock.default.v`=2 ghi lúc load (bump khi đổi default).
- Insets: `core/kit/Insets.kt::navBarContentPadding` (bottom + nav bars) cho list route đứng riêng; màn trong `OrreryNavSuite` (tab) KHÔNG pad (bar đã chiếm inset); `SettingsRoute` / `UpdateRoute` / `ViewerMenu` pad ở entry / cột scroll.
