# PLAN: viết lại Orrery Remote (Android) bằng Kotlin + Jetpack Compose

Ngày 2026-12-15. Trạng thái: **nháp chờ chủ nhân chốt mục 3**. Chưa có code.

Nguồn: `apps/mobile/.code_index/mobile.md`, `docs/remote-integration.md` (hợp đồng phone), `docs/orrery-remote.md`,
`.planning/PLAN-orca-ui.md` (O12), `.planning/research/orca/orca-research.md` (mục 4, 6), `.planning/native-ui/EXECUTION.md`
(`ffi-swift`, UniFFI), `.planning/native-ui/DECISIONS.md` (ưu tiên hiệu năng), `scripts/dist-tauri.mjs`, `.github/workflows/desktop.yml`.

## 1. Mục tiêu

1. Thay app Flutter `apps/mobile` (Android) bằng app Kotlin + Compose, **cùng applicationId `dev.ccm.orrery.remote` + cùng
   key ký** để user update tại chỗ, không phải ghép lại máy.
2. Mượt hơn: mở app nguội < 1 s tới frame đầu (cache trước, refresh nền), cuộn chat / list 60 fps (120 fps máy hỗ trợ),
   gõ phím tới chữ hiện trên terminal < 16 ms phía phone, không jank khi chuyển tab.
3. Gọi Android API trực tiếp: FirebaseMessagingService, NotificationCompat, BiometricPrompt, PackageInstaller, NsdManager,
   CameraX + ML Kit, SpeechRecognizer, Glance widget, TileService, per-app language. Bỏ lớp plugin Flutter.
4. Giữ đủ tính năng bản Flutter 4.0.x (parity mục 6), giữ hợp đồng `docs/remote-integration.md` **không đổi** (desktop
   không phải biết phone là Flutter hay Compose).
5. Thêm 6 ý O12 từ Orca: outbox khi mất mạng, bản nháp bền, hàng phím phụ v2, Quick Commands đồng bộ, "Cần bạn" gom mọi máy,
   trạng thái kết nối êm + held retry.
6. **Release chỉ khi cả app này và native desktop UI (`.planning/native-ui/`) xong.** Trước đó Flutter vẫn là bản ship,
   chỉ nhận hotfix.

Không làm: iPhone (dùng PWA `apps/pwa`), đổi giao thức remote, đổi relay, Office / Agent Map (desktop đã bỏ, C1).

## 2. Khảo sát bản Flutter (2026-12-15)

### 2.1 Quy mô

- 312 file Dart, 59.4k dòng (11.1k dòng là l10n sinh ra, 2.7k là FRB sinh ra). Code tay khoảng 45k dòng.
- l10n: 849 key en + 849 key vi (`lib/l10n/app_{en,vi}.arb`, gen bằng `tool/gen_arb.mjs` + `tool/arb_*.mjs`).
- Test: 103 file `*_test.dart`, 1009 `test` / `testWidgets`; fake ở `test/support/` (gateway, push vector, seal maker,
  lock, media, ui). Rust: `rust/tests/{flow,vectors}.rs`, `rust/examples/{fake_gateway,phone_cli}.rs`.
- Font bundle: `CascadiaMono-Terminal`, `NotoSansSymbols-Terminal`, `NotoSansSymbols2-Terminal`. Fixture `assets/fixture.ansi`.

### 2.2 Inventory theo thư mục

| Thư mục | File / dòng | Nội dung |
|---|---|---|
| `lib/main.dart` | 1 / 303 | RustLib init, `buildRemoteHost()`, lifecycle `setForeground`, `AppLock.load()` trước `startAll` |
| `lib/app` | 20 / 2221 | Home (máy, nhóm, trùng, nhãn), `machine_card`, `pair_page` + `pair_confirm_sheet` + `pair_route_row`, `deep_link_host` (giữ link tới khi mở khoá), `pane_link`, `stop_action` / `stop_prompt`, `all_waiting_strip`, `home_states_tile`, boot |
| `lib/core/bootstrap` | 3 / 279 | Lỗi khởi động, màn boot failed + thử lại |
| `lib/remote` | 41 / 5214 | Crypto qua FRB, `wire`, `protocol::RemoteSession` (request timeout 10 s), `connection::MachineConnection` (LAN rồi relay, backoff 1-2-4-8-16-30 s, keepalive 30 s chết sau 75 s, close 4401 / 4426 / 4503), `pairing`, `machines` (token secure storage), `store` (snapshot `seq`, `ws.patch` `rev`, `json_patch` RFC 6902), `pty_stream` (max 4 attach, input gộp 30 ms), `cache`, `discovery` (mDNS bonsoir), `network_watcher`, `device_role`, `desktop_caps`, `away_*`, `clip_sync`, `chat_protocol`, `monitor_reducer`, `live_set`, `last_machine`, `secure_kv` |
| `lib/push` | 18 / 2692 | `push_service` (`push.register` / `unregister`, `sealOk`), `push_seal` (X25519 + HKDF + ChaCha20, Dart `cryptography`), `push_background`, `local_notifier` (kênh `attention`, `alerts`), `push_present`, pause / snooze, push menu, `waiting_*`, `push_apk` |
| `lib/security` | 6 / 936 | `AppLock` (everyOpen / 15 phút / 1 giờ / 4 giờ, mốc trong RAM), `lock_gate`, `device_auth` (local_auth), `privacy_screen` (FLAG_SECURE), `danger_rules`, trang cài đặt khoá |
| `lib/install` | 7 / 1125 | APK từ desktop (G16): offer, LAN, relay `apk.chunk` 256 KiB, sheet cài |
| `lib/update` | 7 / 999 | Tự update từ GitHub releases (banner, panel, tile, rules, feed) |
| `lib/media` | 7 / 722 | Ảnh (pick, prep, upload), dictation (`speech_to_text`), inbox ignore, prefs |
| `lib/prompts` | 6 / 690 | Saved prompts đồng bộ desktop (cap `prompts`, `prompts.save` / `delete`), sheet + strip |
| `lib/share` | 6 / 896 | Share intent text / ảnh vào pane |
| `lib/sleep` | 5 / 647 | Sleep digest (gom thông báo đêm), tile |
| `lib/ui` (gốc) | 8 / 744 | `machine_api`, `commands`, `danger_guard`, `role_gate::requireFull`, `offline_text`, providers |
| `lib/ui/workspace` | 25 / 4339 | Shell 4 tab (Workspace, Quỹ đạo, Inbox, Cài đặt), `tab_page`, `mission_page`, `inbox_page`, `all_inbox_page`, `open_pane_page`, pane grid / card / preview / actions / picker, `split_view` (tablet), `machines_state_page` (G12), settings body, rename |
| `lib/ui/terminal` | 16 / 2256 | Package `xterm` 4.0; `terminal_surface`, `terminal_pane` (không gửi `pty.resize`, `pty.ready` xoá), zoom, fonts, `input_bar` + `ExtraKeysRow` + `StickyModifiers`, `permission_bar`, read page, strips |
| `lib/ui/chat` | 27 / 5123 | Hộp thư (`chat_home_*`), `ChatScreen`, `ChatController`, list, markdown, ask (câu hỏi), composer, files, media, row menu / reply, reconnect strip |
| `lib/ui/viewers` | 30 / 5356 | Explorer, file, code view (`highlight`), diff (model, pager, view), changes, review (ghi chú dòng gửi agent), branches, commit, log, run page |
| `lib/ui/monitor` | 12 / 1991 | Quỹ đạo: monitor cards / filter, session detail, activity, subagent timeline (G9) |
| `lib/ui/queue` | 6 / 1480 | Hàng câu hỏi chờ (phase ready / sending / pendingUndo / snoozed / stale) |
| `lib/ui/pipeline` | 4 / 850 | G8 pipeline board, merge điền sẵn |
| `lib/ui/run` | 4 / 579 | Run log, crash draft / send |
| `lib/ui/testdev` | 2 / 684 | G21 máy test (`qa.devices` / `qa.shot` / `qa.act`) |
| `lib/ui/{kit,theme,widgets,model,away,checklist,clip}` | 37 / 4687 | Kit (chip, card, button, shimmer, skeleton, states, banner), theme Orrery, model thuần (workspace, inbox, all_inbox, machine_state, pane_facts), away card, checklist, clip |
| `lib/src/spike` | 3 / 362 | Spike cũ, không port |

### 2.3 Rust + phần native có sẵn

- `apps/mobile/rust` (crate `rust_lib_orrery_remote`, FRB 2.13, 261 dòng `api/remote.rs`): `decode_qr`, `pair_start`,
  `session_start`, `SecureChannel.seal / open` (khúc 60 KiB), `RemoteError`. Logic thật ở `apps/core/crates/core-remote-proto`
  (Noise qua `snow`, `#![forbid(unsafe_code)]`, `pair/`, `relay.rs`, `session.rs`, `frame.rs`). Không IO.
- Desktop native đã chọn UniFFI cho mac (`ffi-swift`, `OrreryCore.xcframework`). Windows terminal dùng `alacritty_terminal`
  trong `term-core`.
- Kotlin đã có trong `android/app/src/main/kotlin/dev/ccm/orrery/remote/`: `MainActivity`, `ApkInstaller`, `ApkFileProvider`,
  `OrreryTileService`, `OrreryWidgetProvider`, `ShareIntentReader`, `WaitingPushReceiver`, `WaitingStore`. Dùng lại được.
- Manifest: quyền INTERNET, multicast, camera, mic, POST_NOTIFICATIONS, biometric, REQUEST_INSTALL_PACKAGES; deep link
  `orrery-remote://m`, `orrery-remote://pair`, App Link `https://orrery-relay.jinvu.workers.dev/o/`; SEND `text/*`, `image/*`;
  QS tile; widget; `allowBackup=false`.

### 2.4 Build + release hiện tại

- `applicationId` / `namespace` = `dev.ccm.orrery.remote`, minSdk 24, AGP 9.1.0, Kotlin 2.4.0, Java 17, desugar.
- Ký: `apps/mobile/android/key.properties` (storeFile, storePassword, keyAlias, keyPassword), task `validateSigningRelease`
  chặn khi thiếu. `android/cert.sha256` = SHA-256 cert, `verifyApk` (apksigner) so khớp.
- Version gắn desktop: `buildRemoteApk(j, version)` ghi `pubspec.yaml` `version: X.Y.Z+code`, `phoneVersionCode` =
  `maj*10000 + min*100 + pat`; build `flutter build apk --release --target-platform android-arm64`.
- `scripts/remote-apk.mjs` build + in lệnh `gh release create remote-apk-v<ver>`; `.github/workflows/desktop.yml` tải
  `orrery-remote.apk` từ release `remote-apk-v<ver>` rồi `ORRERY_APK` vào `stageApk`. `scripts/qa-remote.mjs` cũng chạm `apps/mobile`.
- Firebase: không có `google-services.json`; options tới từ desktop qua event `push.config` (apiKey, appId, sender), lưu
  `SecureKv` khoá `push.configs`.

### 2.5 O12 so với bản Flutter

| Ý Orca | Flutter đã có | Còn thiếu |
|---|---|---|
| Outbox khi mất mạng | Không. Gửi khi rớt mạng là lỗi + toast | Toàn bộ |
| Bản nháp bền | Không (composer chỉ trong RAM; `crash_draft` riêng cho Run) | Toàn bộ |
| Hàng phím phụ | `ExtraKeysRow`, `StickyModifiers` (off / once / locked) | Tuỳ chỉnh phím, auto-repeat, theo loại pane |
| Quick Commands | Saved prompts cap `prompts` (đồng bộ, scope) | Loại `command` 1 chạm vào terminal, biến, ghim |
| "Cần bạn" mọi máy | `all_inbox`, `all_waiting_strip`, `WaitingStore` từ push | Gộp cả máy chưa nối (từ push + cache), 1 màn, sắp theo `since`, hành động tại chỗ |
| Kết nối êm | `ConnectionBanner`, `reconnect_strip`, backoff | Giữ state cũ đánh dấu stale, banner chỉ hiện sau deadline chờ 3 s, nút held retry + countdown |

## 3. Quyết định (mặc định con đề xuất, **in đậm**)

| # | Câu hỏi | Lựa chọn | Mặc định |
|---|---|---|---|
| D1 | Đặt code ở đâu | Viết đè `apps/mobile/android` / **module mới `apps/android`** | **`apps/android`** (Gradle độc lập, không Flutter plugin). Flutter giữ nguyên tới cutover để còn hotfix; debug build `applicationIdSuffix ".dev"` cài song song |
| D2 | Giữ ghép máy khi update tại chỗ | **Migrator đọc store `flutter_secure_storage` cũ** / bắt ghép lại | **Migrator 1 lần** (spike MC-00.4 chứng minh đọc được khoá Keystore + SharedPreferences cũ). Spike fail thì fallback: màn "Ghép lại máy" có lý do rõ |
| D3 | minSdk | 24 (như cũ) / **26** / 29 | **26**: bỏ desugar, NotificationChannel + adaptive icon sẵn. Máy Android 7.x sẽ không cài được bản mới (`INSTALL_FAILED_OLDER_SDK`), giữ Flutter 4.x |
| D4 | Dùng lại Rust | FRB giữ / **UniFFI façade mới `ffi-remote`** / port crypto sang Kotlin | **UniFFI `apps/core/crates/ffi-remote`** (cùng cách `ffi-swift`), cargo-ndk, `arm64-v8a` + `x86_64` (emulator). Thêm `push_open` (đưa `push_seal` Dart vào Rust), `decode_qr`, pair, session, seal / open. Không crypto viết tay bằng Kotlin |
| D5 | Terminal | A: `alacritty_terminal` qua UniFFI + Canvas Compose / **B: port Termux `terminal-emulator` (Apache-2.0) sang Kotlin + renderer Canvas Compose riêng** / C: WebView xterm.js | **B nếu spike MC-00.3 đạt**, A dự phòng. C loại (desktop đã bỏ webview; IME + jank). Phone không gửi `pty.resize`, menu / link đã do desktop phân tích nên không cần `term-core` |
| D6 | DI | Hilt / **manual `AppGraph`** / Koin | **Manual** (`core/di/AppGraph` + factory ViewModel): app 1 process, ít scope, cold start nhanh, không kapt / ksp Hilt |
| D7 | Navigation | **Navigation 3** / Navigation Compose 2 | **Navigation 3** (back stack là state, hợp list + detail tablet); nav cấp 1 `NavigationSuiteScaffold`, list + detail `NavigableListDetailPaneScaffold` |
| D8 | Lưu trữ | **Room + DataStore + SecretStore (Keystore AES-GCM)** / chỉ DataStore | **Room** cho outbox, draft, cache snapshot / tail, waiting; **DataStore** cho prefs; secret (static key, token relay, mkey, push config) qua `SecretStore` AES-GCM khoá Keystore, không dùng `security-crypto` (deprecated) |
| D9 | State + async | **ViewModel + StateFlow + coroutines** | Kiến trúc `feature/<f>/{api,domain,data,engine,ui,di}`; logic thuần ở `domain` để unit test; connection sống ở `AppGraph`, nền thì suspend như Flutter (không foreground service) |
| D10 | Push | **FirebaseMessagingService + FirebaseOptions lúc chạy** | Init `FirebaseApp` bằng options từ `push.config`; giải mã trong service qua `ffi-remote::push_open`; thông báo gom nhóm theo máy (Orca ý 14) |
| D11 | Test | **JUnit + Turbine + Robolectric Compose UI + Roborazzi screenshot** | Port test thuần trước (model, reducer, json patch, role, rules), vector Rust chạy qua binding; screenshot 2 theme x en / vi; Macrobenchmark + baseline profile |
| D12 | l10n | **strings.xml sinh 1 lần từ arb** | Script `apps/android/tool/arb2xml.mjs` (plural ICU sang `<plurals>`, placeholder `%1$s`); sau đó sửa tay `values/` + `values-vi/`; test parity key + placeholder |
| D13 | Outbox gửi gì | **Chỉ text composer** / cả phím menu | **Chỉ text** (`ws.send`, `ws.reply`). Không xếp hàng `ws.menu`, `ws.keys`, quyền, git, file: app không bao giờ tự trả lời menu (ngoại lệ 6 `docs/core-principle.md`) |
| D14 | Quick Commands | Dùng saved prompts thêm `kind` / **saved prompts + field `kind:"command"` tuỳ chọn** | **Thêm field tuỳ chọn** vào `prompts.*` (field lạ bị bỏ qua, không phá Flutter / PWA); desktop native sửa 1 chỗ |
| D15 | Version | **`apps/android/version.properties`** (`versionName`, `versionCode`) | `buildRemoteApk` ghi file này thay `pubspec.yaml`, công thức `phoneVersionCode` giữ nguyên nên versionCode tăng đều qua cutover |

Câu hỏi treo cần chủ nhân trả lời: D2, D3, D5, D13, và thời điểm cắt Flutter (mục 8).

## 4. Kiến trúc `apps/android`

```
apps/android/
  settings.gradle.kts  build.gradle.kts  gradle/libs.versions.toml  version.properties
  key.properties (gitignore)  cert.sha256  tool/arb2xml.mjs
  rust/                       build cargo-ndk -> jniLibs, bindings UniFFI sinh vào build/
  app/src/main/kotlin/dev/ccm/orrery/remote/
    App.kt  MainActivity.kt
    core/{di,theme,kit,nav,log,prefs,secret,db,net,lifecycle,time,crash,i18n}/
    remote/{ffi,wire,session,connection,discovery,store,pairing,role,caps,cache}/
    feature/
      home/ pairing/ workspace/ terminal/ chat/ queue/ monitor/ inbox/ viewers/ git/ run/
      testdev/ pipeline/ machinestate/ push/ notify/ deeplink/ share/ media/ prompts/
      settings/ lock/ update/ apkinstall/ sleep/ away/ checklist/ clip/
      outbox/ drafts/ quickcmd/ needsyou/
    platform/{widget,tile,installer}/
  app/src/test  app/src/androidTest  benchmark/  baselineprofile/
apps/core/crates/ffi-remote/  façade UniFFI: pair, session, seal/open, push_open, decode_qr
```

- Quy tắc tầng kiểm bằng test Konsist: `ui` không import `data` của feature khác, `domain` không import Android.
- Mỗi file <= ~400 dòng, ViewModel <= ~300.
- Đường nóng (frame PTY, patch store, render terminal, list chat) có benchmark; lỗi hiệu năng chặn cổng như lỗi chức năng.
- Frame đầu đọc cache Room (snapshot + workspace + tail mỗi pane), chưa có dữ liệu thì shimmer đúng kích thước, có
  timeout -> lỗi + Thử lại tại chỗ.
- UI theo token Orrery (galaxy dark mặc định, orrery-light / orrery-dark), status = icon + chữ + màu, không gradient,
  không blur. Edge-to-edge, Window Size Class, không khoá xoay.
- Không comment trong code (rule chủ nhân). "Tại sao" ghi vào `.code_index/android.md` hoặc `.planning/`.

## 5. Phase + cổng

| Phase | Nội dung | Cổng ra |
|---|---|---|
| P-0 | Spike + scaffold | ffi-remote chạy vector pair / session / seal trên emulator; terminal chọn xong theo số đo; migrator đọc được store cũ (hoặc chốt ghép lại); arb2xml ra 849 key x 2 |
| P-A | Core, kết nối, ghép máy, danh sách máy | Ghép QR LAN + relay trên máy thật; reconnect qua tắt Wi-Fi; kill app mở lại thấy cache < 1 s; test reducer / json patch / backoff pass |
| P-B | Workspace, terminal, chat, queue, Quỹ đạo, media, prompts | Soak 30 phút 4 terminal attach không rò RAM; gõ < 16 ms; chat 2000 dòng cuộn 60 fps (JankStats); menu chỉ trả lời khi chủ nhân bấm |
| P-C | Viewers, diff, git, run | Mọi lệnh xác nhận (§4.6) qua confirm; diff 5000 dòng cuộn mượt; role view / chat bị khoá đúng chỗ |
| P-D | Push, thông báo, deep link, inbox, share | Push tới khi app bị kill; giải mã qua Rust; tap mở đúng pane / testdev; link giữ tới khi mở khoá |
| P-E | Máy test, pipeline, trạng thái máy, cài APK | 5 action máy test; APK LAN + relay cài qua PackageInstaller |
| P-F | Cài đặt, khoá app, tự update, l10n | BiometricPrompt + mã máy; FLAG_SECURE; parity 849 key en / vi; update từ GitHub |
| P-G | 6 ý O12 | Outbox qua kịch bản máy bay 10 phút; draft sống qua kill; Quick Commands đồng bộ 2 chiều |
| P-H | Parity QA, hiệu năng, build, cutover | Checklist mục 6 xanh 100%; update tại chỗ từ Flutter 4.x giữ máy đã ghép; CI ra `remote-apk-v<ver>` từ Gradle; chờ native desktop xong rồi release |

## 6. Parity checklist (Flutter -> WP)

| Flutter | Compose WP |
|---|---|
| `main.dart` boot, `core/bootstrap/*`, lifecycle foreground | MC-A2, MC-A4 |
| `remote/crypto*`, `rust/api/remote.rs`, `src/rust/*` | MC-00.2 |
| `remote/{wire,protocol,session_handshake,connect_*,lan_dialer,link_*,connection*,network_watcher,keys}` | MC-A3, MC-A4 |
| `remote/discovery` (bonsoir mDNS) | MC-A4 (NsdManager) |
| `remote/{store,json_patch,cache,monitor_reducer,live_set,hello_info,desktop_caps,size_notes,queue_cap}` | MC-A5 |
| `remote/{machines,last_machine,device_name,secure_kv}` | MC-A2, MC-A5, MC-A8 |
| `remote/{pairing,pair_routes}`, `app/pair_*` | MC-A6 |
| `remote/{device_role,role_provider}`, `ui/role_gate`, `ui/danger_guard`, `security/danger_rules` | MC-B5 |
| `app/{home_*,machine_card,machine_labels,menu_action,all_waiting_strip,link_source}`, `ui/workspace/machine_switch` | MC-A7 |
| `app/{deep_link_host,pane_link}` | MC-D3 |
| `app/{stop_action,stop_prompt}` | MC-B5 |
| `ui/workspace/{workspace_*,shell_nav,tab_page,connection_gate,machine_scope,offline_notice,split_view}` | MC-B1 |
| `ui/workspace/{pane_*,open_pane_page,session_rename}` | MC-B1 |
| `ui/workspace/{inbox_page,all_inbox_page}`, `ui/model/{inbox_model,all_inbox}` | MC-D4, MC-G5 |
| `ui/workspace/{machines_state_page,machine_state_parts}`, `ui/model/machine_state_model` | MC-E2 |
| `ui/workspace/{settings_body,appearance_rows}` | MC-F1 |
| `ui/workspace/mission_page`, `ui/monitor/*` | MC-B7 |
| `ui/terminal/{terminal_surface,terminal_pane,terminal_zoom,terminal_fonts,anchored_terminal,pty_snapshot}`, `remote/pty_stream` | MC-00.3, MC-B2, MC-B3 |
| `ui/terminal/{input_bar,sticky_modifiers}` | MC-B3, MC-G3 |
| `ui/terminal/{permission_bar,pane_header,pane_notice,read_*,terminal_strips}` | MC-B3 |
| `ui/chat/{chat_home_*,chat_list,chat_rows,chat_items,chat_markdown*,chat_text,chat_plain,chat_glyph,chat_live}` | MC-B4a |
| `ui/chat/{chat_screen,chat_controller,chat_composer,chat_ask*,chat_files,chat_media,chat_row_*,chat_sheets,chat_header,chat_machine_sheet,reconnect_strip,chat_nav}`, `remote/{chat_protocol,chat_last}` | MC-B4b |
| `ui/queue/*` | MC-B6 |
| `media/*`, `ui/clip`, `remote/clip_sync`, `ui/checklist/*` | MC-B8 |
| `prompts/*` | MC-B9, MC-G4 |
| `ui/viewers/{viewer_api,viewer_menu,viewer_models,viewer_actions,async_panel,explorer_*,file_*,code_view,highlight_lines,fuzzy}` | MC-C1 |
| `ui/viewers/{diff_*,changes_*,review_*}` | MC-C2 |
| `ui/viewers/{branches_page,commit_page,log_*}` | MC-C3 |
| `ui/viewers/run_*`, `ui/run/*` | MC-C4 |
| `push/{push_service,push_seal,push_config,push_gateway,push_background,remote_host_push,push_providers}` | MC-D1 |
| `push/{local_notifier,push_present,push_notice,push_menu,push_pause,pause_prompt,waiting_*,push_apk}`, Kotlin `WaitingPushReceiver`, `WaitingStore`, widget, tile | MC-D2 |
| `share/*`, Kotlin `ShareIntentReader` | MC-D5 |
| `remote/away_*`, `ui/away/*`, `sleep/*` | MC-D4 |
| `ui/testdev/*` | MC-E1 |
| `ui/pipeline/*`, `ui/monitor/subagent_timeline*` | MC-E2, MC-B7 |
| `install/*`, Kotlin `ApkInstaller`, `ApkFileProvider` | MC-E3 |
| `security/*` | MC-F2 |
| `update/*` | MC-F3 |
| `l10n/*`, `tool/gen_arb.mjs`, `tool/arb_*.mjs` | MC-00.5, MC-F4 |
| `ui/{kit,theme,widgets}`, fonts | MC-A1 |
| `src/spike/*`, `rust/examples/phone_cli.rs` | Không port (`fake_gateway` giữ cho test, chuyển vào `ffi-remote`) |

## 7. Danh sách WP (50)

Model: `haiku` khảo sát / cơ học, `sonnet` UI + CRUD + test, `opus` crypto / auth / push / concurrency / terminal / dữ liệu user.
Mọi prompt giao subagent ghi rõ: không comment trong code, không tự commit, không tự build release.

### P-0 Spike + scaffold

| WP | Phạm vi | Model | Phụ thuộc |
|---|---|---|---|
| MC-00.1 | Scaffold `apps/android`: Gradle KTS, version catalog, AGP 9.1, Kotlin 2.4, Compose BOM, minSdk theo D3, targetSdk 37, `applicationIdSuffix ".dev"` cho debug, signing đọc `key.properties`, `validateSigningRelease`, test Konsist quy tắc tầng | sonnet | - |
| MC-00.2 | Crate `ffi-remote` (UniFFI) bọc `core-remote-proto`: `decode_qr`, `pair_start`, `session_start`, `SecureChannel`, `push_open`; cargo-ndk arm64 + x86_64; chạy lại vector `rust/tests/vectors.rs` + test `push_vector` qua Kotlin | opus | MC-00.1 |
| MC-00.3 | Spike terminal A (alacritty qua UniFFI) vs B (Termux emulator port Kotlin): render `fixture.ansi`, 120x40 full redraw, cuộn 10k dòng, IME tiếng Việt, đo frame time + RAM; ghi kết quả vào `.planning/` | opus | MC-00.1 |
| MC-00.4 | Spike migrator: cài Flutter 4.x debug ký cùng key, ghép 2 máy, update lên build Compose, đọc store `flutter_secure_storage` (SharedPreferences + khoá Keystore) ra `SecretStore`; xoá store cũ khi xong | opus | MC-00.1 |
| MC-00.5 | `tool/arb2xml.mjs`: arb en / vi -> `values/strings.xml`, `values-vi/strings.xml`, plural, placeholder; map tên key camelCase sang snake_case; test parity | haiku | MC-00.1 |

Kết quả P-0 (2026-12-15, report `.planning/mobile-compose/P0-report.md`): MC-00.1 / 00.2 xong; MC-00.4 **đạt** (Compose
debug cài đè Flutter debug cùng applicationId, đọc 8 / 8 khoá + `machines.json`, verdict `Migratable`); MC-00.3 **B GO**
(`.planning/mobile-compose/P0-terminal-spike.md`): parse máy 10.8-27.1 MB/s warm (cold 2.2 MB/s, xử lý ở MC-B2), gõ phím
p95 0.035 ms, vẽ lại cả màn 120x40 p95 2.2 ms, cuộn 10k dòng p95 0.32 ms, fling janky 2.23% trên emulator swiftshader;
MC-00.5 chưa làm.

### P-A Core, kết nối, ghép máy

| WP | Phạm vi | Model | Phụ thuộc |
|---|---|---|---|
| MC-A1 | `core/theme` + `core/kit`: token Orrery 3 theme, font bundle, chip, card, button, shimmer, skeleton, states lỗi / thử lại, banner, segmented, pulse dot, motion spring | sonnet | MC-00.1 |
| MC-A2 | `core/{di,log,prefs,secret,db,time,crash,lifecycle}`: `AppGraph`, DataStore, `SecretStore` Keystore AES-GCM, Room schema v1, crash guard, ProcessLifecycle foreground | opus | MC-00.1 |
| MC-A3 | `remote/{wire,session}`: OkHttp WebSocket, frame json / pty / ping, `request` timeout 10 s theo `id`, close code 44xx, khúc 60 KiB, message max 1 MiB | opus | MC-00.2, MC-A2 |
| MC-A4 | `remote/{connection,discovery}`: state machine LAN rồi relay, backoff 1-2-4-8-16-30 s, keepalive 30 s chết sau 75 s, 4401 revoked / 4426 protoTooOld / 4503 desktopAbsent, NsdManager, ConnectivityManager, suspend khi nền | opus | MC-A3 |
| MC-A5 | `remote/{store,cache,caps,role}`: snapshot `seq`, `ws.patch` `rev` (JSON Patch RFC 6902), lệch -> `ws.get`, cache Room, `hello.role` + event `device.role`, caps | opus | MC-A3 |
| MC-A6 | `feature/pairing`: CameraX + ML Kit quét QR, deep link `orrery-remote://pair`, confirm sheet, route LAN / relay `/p/<id>?pt=`, `PairFailure` | opus | MC-A4, MC-A5 |
| MC-A7 | `feature/home`: danh sách máy, nhóm, trùng, nhãn, menu, all waiting strip, states tile, machine switch sheet, empty state | sonnet | MC-A1, MC-A5 |
| MC-A8 | Migrator thật (theo MC-00.4) + màn "Ghép lại máy" fallback; chạy 1 lần, idempotent, có tombstone | opus | MC-00.4, MC-A2 |

Tiến độ P-A (2026-12-15): [x] MC-00.5, [x] MC-A1, [x] MC-A2, [x] MC-A3, [x] MC-A4, [x] MC-A5, [x] MC-A6, [x] MC-A7, [x] MC-A8
(report `.planning/mobile-compose/WP-<id>-report.md`). Cổng P-A trên máy thật (QR LAN + relay, tắt Wi-Fi, cache < 1 s) chưa chạy.
Nợ A7: test Compose `NameDialog` (Robolectric idle timeout), `RemoteHomeSource` với `RemoteHost` thật, swipe-to-forget,
`UpdateBanner` / `PushTile` / lock action, push waiting override, live set = active + open như Flutter.

### P-B Workspace, terminal, chat

| WP | Phạm vi | Model | Phụ thuộc |
|---|---|---|---|
| MC-B1 | `feature/workspace`: `NavigationSuiteScaffold` 4 tab, connection gate, machine scope, offline notice, pane grid / card / preview, list + detail tablet, open pane, pane actions (rename / move / close / reopen / compact), picker | sonnet | MC-A7 |
| MC-B2 | `feature/terminal/engine`: emulator theo MC-00.3, `PtyStreams` max 4 attach, input gộp 30 ms, suspend / resume, `pty.ready` reset, snapshot tail | opus | MC-00.3, MC-A3 |
| MC-B3 | `feature/terminal/ui`: surface Canvas, zoom, font, anchored, pane header / notice, permission bar, read page, strips, IME + `ExtraKeysRow` + sticky Ctrl / Alt | opus | MC-B2 |
| MC-B4a | `feature/chat` đọc: hộp thư + search + sheets, list `LazyColumn` key ổn định, markdown, rows, glyph, live | sonnet | MC-B1 |
| MC-B4b | `feature/chat` gửi: `ChatScreen`, controller, composer, ask, files, media, row menu / reply, reconnect strip, chat nav (agent + chat -> chat, còn lại -> terminal) | sonnet | MC-B4a |
| MC-B5 | Hành động nhạy: `ws.menu`, `ws.keys`, stop action / prompt, danger guard, role gate `requireFull`, toast `errRoleDenied` | opus | MC-A5, MC-B1 |
| MC-B6 | `feature/queue`: hàng câu hỏi chờ, phase, snooze, undo, nudge | sonnet | MC-B5 |
| MC-B7 | `feature/monitor` (Quỹ đạo): cards, filter, session detail, activity, subagent timeline, size notice, view prefs | sonnet | MC-B1 |
| MC-B8 | `feature/{media,clip,checklist}`: ảnh pick / nén / upload, SpeechRecognizer, clip sync, checklist | sonnet | MC-B4b |
| MC-B9 | `feature/prompts`: saved prompts sheet + strip, `prompts.save` / `delete`, scope, lỗi | sonnet | MC-B4b |

Tiến độ P-B (2026-12-15): [x] MC-B2 (parse ngoài main thread, cold 9.5 MB/s, warm p50 100.9 MB/s; baseline profile dời MC-H2),
[x] MC-B7 (chưa port `MissionBody` grid, chờ MC-B1; chưa có timeout chờ snapshot), [x] MC-B1 (lớp lệnh chung
`remote/command`; chưa port `MachineScope` enter / leave, swipe đổi máy, `ClipListener`, `TabPage` + `SplitView` terminal),
[x] MC-B3 (gõ -> vẽ p95 < 0.2 ms phía phone trên Robolectric; gõ tiếng Việt cần máy thật; font zoom Flutter không migrate;
phím cứng ở chế độ dòng chưa nối), [x] MC-B5 (`remote/command/{PaneKeys,RoleGate,RemoteMenu,DangerRules}`, `feature/actions`;
terminal `RemoteTerminalActions` đi qua `MachineCommands`; danger chặt hơn Flutter: chưa có app lock nên luôn hỏi trong app;
input dòng terminal chưa gọi `DangerController`), [x] MC-B4a (2000 dòng parse 9.2 ms trên JVM; fake gateway không có
dữ liệu chat nên chưa thử emulator; chưa nối `ChatHomeRoute` khi máy `chatEnabled`; code block chưa tô cú pháp),
[x] MC-B4b (composer `ws.send` / `ws.reply`, ask qua `MenuAnswerer`, stop, danger cả chat lẫn dòng terminal, `machineHomeRoute`
mở chat home khi máy `chatEnabled`, `PaneActionsRoute`; composer không khoá khi offline, gửi lỗi thành "Chưa gửi" + Gửi lại;
fake gateway không có chat nên chưa thử emulator phần chat).
[x] MC-B9 (strip + sheet trong composer chat, giữ `kind` + field lạ cho G4; thêm / sửa / xoá chặn trước nếu role chưa full;
gateway giả không có cap `prompts` nên chưa thử emulator).
[x] MC-C2 (2026-12-16: Changes read-only + diff + pager + review gửi agent qua ô soạn chat; stage / commit để MC-C3; chưa thử emulator, chưa có test perf diff 5000 dòng).
[x] MC-F1 (2026-12-16: settings appearance / cỡ chữ / ngôn ngữ / máy đã ghép; `ClipTile` chưa gắn; push chờ MC-D1; chưa thử emulator).
[x] MC-B8 (2026-12-16: photo / mic, clip sync, checklist; `ClipTile` chưa đặt, chờ MC-F1; `ChecklistRoute` chờ viewer menu; chưa thử emulator, gateway giả không có cap `fsput` / `clip` / `checklist`).
Nợ đã trả (WP-debt-1): `NameDialog` test được (nguyên nhân `usePlatformDefaultWidth` trong `OrreryDialog`, nay full width + lề 24 dp,
chạm lề vẫn đóng), Quỹ đạo timeout 10 s, Mission Control dùng lại `MissionGrid` (mục More của workspace).
[x] MC-B6 (lối vào tạm: nút + badge ở header workspace tới khi có Inbox D4; `Nudge` chưa gắn vào màn terminal; snooze lưu ở desktop).

### P-C Viewers, git, run

| WP | Phạm vi | Model | Phụ thuộc |
|---|---|---|---|
| MC-C1 | `feature/viewers`: viewer api / menu, async panel, explorer, fuzzy, file page, code view + highlight (tokenizer nhẹ, sau đổi sang `core-syntax` khi desktop P6 xong) | sonnet | MC-B1 |
| MC-C2 | Diff: model, pager, view, changes, review (ghi chú dòng gửi agent) | sonnet | MC-C1 |
| MC-C3 | Git: branches, commit, log, stage / commit / discard / push với xác nhận §4.6, role full | opus | MC-C2, MC-B5 |
| MC-C4 | Run: run page, run log, crash draft / send | sonnet | MC-C1 |

Tiến độ P-C (2026-12-15): [x] MC-C1 (tokenizer tự viết ~25 ngôn ngữ, token `syn*` trong theme; code view 5000 dòng nhảy
7 dòng median 3.5 ms trên JVM; vào từ chat More > Tools và thẻ Files; header terminal chưa có lối vào vì thiếu `cwd`).
Tiến độ P-C (2026-12-16): [x] MC-C4 (run page + run log + gửi crash vào ô soạn chat; 37 test; chưa thử với desktop thật `run.*`).
Tiến độ P-C (2026-12-16): [x] MC-C3 (stage / unstage / discard / commit trong Changes, Git Log + Commit + Branches, push có preview; dialog xác nhận discard / xoá branch / push + confirm §4.6; 1452 test xanh; chưa thử emulator với desktop thật `log.*` / `branch.*`).
Tiến độ P-G (2026-12-16): [x] MC-G4 (QuickBar + sheet trong terminal, `{branch}` từ pane, biến khác hỏi trước khi gửi, ghim local; 1479 test xanh; ghim chưa sync desktop, chưa thử emulator).
Tiến độ P-G (2026-12-16): [x] MC-G5 (màn Cần bạn gom mọi máy: store + cache + số đếm push, sắp theo `since`, menu inline / Hoãn 15 phút / Mở pane, badge launcher bằng thông báo im lặng, Home strip mở màn này; 1706 test xanh; chưa thử máy thật).
Tiến độ P-G (2026-12-16): [x] MC-G1 (Room outbox v3 + Migration 2->3 + schema 3.json; flush khi link Ready theo turn marker, hết hạn 30 phút, kiểm role, danger không vào hàng; thẻ Đang chờ gửi sửa / huỷ / vẫn gửi; 1516 test xanh; chưa thử máy bay thật, chỉ máy đang kết nối được flush).

### P-D Push, thông báo, inbox

| WP | Phạm vi | Model | Phụ thuộc |
|---|---|---|---|
| MC-D1 | `feature/push`: `FirebaseApp` từ `push.config`, `push.register` / `unregister`, `sealOk`, `FirebaseMessagingService` giải mã qua `push_open`, nhiều máy | opus | MC-00.2, MC-A5 |
| MC-D2 | `feature/notify`: kênh `attention` / `alerts`, tag `<machine>:<kind>`, gom nhóm theo máy, clash / crash luôn hiện, pause / snooze, push menu, `WaitingStore`, widget Glance, QS tile | opus | MC-D1 |
| MC-D3 | `feature/deeplink`: parse `orrery-remote://m/<id>/...`, `pair`, `testdev`, App Link `/o/`, giữ tới khi mở khoá, tap thông báo | sonnet | MC-D2, MC-F2 |
| MC-D4 | `feature/{inbox,away,sleep}`: inbox mỗi máy + all inbox, away card / chips, sleep digest + tile | sonnet | MC-D2, MC-B6 |
| MC-D5 | `feature/share`: SEND text / ảnh, chọn máy + pane, insert, role | sonnet | MC-B4b |

Tiến độ P-D (2026-12-16): [x] MC-D5 (SEND text / url / ảnh / file, che secret, upload ảnh qua `MediaUpload`; 31 test; chưa giữ share khi app khoá, chờ MC-F2).
Tiến độ P-D (2026-12-16): [x] MC-D1 (FirebaseApp từ `push.config` lúc chạy + khôi phục khi app bị kill, register / unregister + hàng chờ máy offline, `sealOk`, `FirebaseMessagingService` giải mã qua Rust `push_open`, nhiều máy + tiêu đề có tên máy, Settings push; chưa thử Firebase thật), [x] MC-D2 (4 kênh, tag + gom nhóm theo máy, nút menu / stop / install / open, tạm dừng 1 giờ + prompt từ QS tile, WaitingStore + widget Glance + QS tile; tap -> link chờ MC-D3; 1573 test xanh).

Tiến độ P-D (2026-12-16): [x] MC-D3 (parse `orrery-remote://m/...`, `sleep`, App Link `/o/`; `DeepLinkInbox` dedupe 2 s + giữ tới khi mở khoá, pair cũng giữ; menu / stop link qua RoleGate + undo / xác nhận, không bao giờ gửi prompt; tap push -> `push.links`; 1611 test xanh; chưa thử emulator, `assetlinks.json` chưa kiểm).

Tiến độ P-D (2026-12-16): [x] MC-D4 (inbox mỗi máy + all inbox thay `ComingSoon` / lối vào tạm B6, away card + chip lọc Chat home, sleep digest AlarmManager + tile trong Settings, quiet push nối `PushInbox`; 1654 test xanh; chưa thử máy thật, digest không sống qua reboot tới lần mở app).

### P-E Run, máy test, pipeline

| WP | Phạm vi | Model | Phụ thuộc |
|---|---|---|---|
| MC-E1 | `feature/testdev`: `qa.devices` / `qa.shot` / `qa.act`, 5 action, wipe / reinstall xác nhận + `authorizeNow`, ảnh chỉ RAM max 400 KiB | sonnet | MC-B5 |
| MC-E2 | `feature/{pipeline,machinestate}`: board 4 cột, gate / failed lên đầu, merge điền sẵn, trạng thái máy max 6 project, handoff | sonnet | MC-B1 |
| MC-E3 | `feature/apkinstall`: offer (ticket, version, notes), LAN rồi relay `apk.chunk` 256 KiB, PackageInstaller session, FileProvider, lỗi expired / interrupted | opus | MC-A4 |

Tiến độ P-E (2026-12-16): [x] MC-E1 (máy test: 5 action, ảnh chỉ RAM, `ActionAuth` chờ MC-F2; 31 test; vào từ menu Viewer khi có cap `qadev`).
Tiến độ P-E (2026-12-15): [x] MC-E2 (board 4 cột, `ws.merge` / `ws.handoff` chỉ role full, vào từ thẻ trạng thái máy;
`remote/command/RemoteFetch` gọi qua `host.peek`; gateway giả thiếu `machine.state` / `pipeline.get` nên chỉ thử được đường lỗi).
Tiến độ P-E (2026-12-16): [x] MC-E3 (ApkOffer parse như Flutter, tải LAN qua OkHttp rồi relay `apk.chunk` 256 KiB, SHA-256 + size + expired / interrupted, PackageInstaller session + receiver xác nhận, sheet cài từ push `k=apk`, giữ khi app khoá; 1585 test xanh; chưa cài thật trên máy).

### P-F Cài đặt, khoá, update, l10n

| WP | Phạm vi | Model | Phụ thuộc |
|---|---|---|---|
| MC-F1 | `feature/settings`: appearance (theme, cỡ chữ), kết nối, push, máy đã ghép + thu hồi, role, ngôn ngữ (per-app locale), about | sonnet | MC-A7 |
| MC-F2 | `feature/lock`: BiometricPrompt + DEVICE_CREDENTIAL, timeout everyOpen / 15 phút / 1 giờ / 4 giờ, mốc RAM, lock gate, FLAG_SECURE, recents che | opus | MC-A2 |
| MC-F3 | `feature/update`: feed GitHub releases, rules, banner / panel / tile, tải + cài qua `apkinstall` | sonnet | MC-E3 |
| MC-F4 | l10n chốt: soát 849 key x 2, test parity key + placeholder + plural, glossary check | haiku | MC-00.5, mọi WP UI |

Tiến độ P-F (2026-12-16): [x] MC-F2 (AppLock + BiometricPrompt WEAK|DEVICE_CREDENTIAL, timeout theo max(tường, elapsedRealtime), LockGate + cover, FLAG_SECURE + recents che; đã cắm ActionAuth (E1), giữ share khi khoá (D5), danger qua `lock.confirm()` (B5); 1541 test xanh; chưa thử máy thật).

Tiến độ P-F (2026-12-16): [x] MC-F3 (feed GitHub releases + rules + cache found / dismissed / pending, banner Home -> trang Update, tile trong Settings, tải qua `RedirectApkSource` + cài qua `ApkInstallFlow` (`ApkInstallEntry.ReleasePanel`), sai SHA không cài; 1693 test xanh; chưa thử GitHub / máy thật).

Tiến độ P-F (2026-12-16): [x] MC-F4 (l10n chốt: 948 key en = vi, 0 key thiếu, 0 placeholder lệch, 17 plurals đủ `other`, glossary vi sạch; thêm test `everyPluralHasOtherInBothLocales` trong `StringsParityTest`; không đổi XML; 1707 test xanh, Roborazzi verify xanh; xem `.planning/mobile-compose/WP-F4-report.md`).

### P-G Ý O12 (Orca, MIT, giữ notice khi chép logic)

| WP | Phạm vi | Model | Phụ thuộc |
|---|---|---|---|
| MC-G1 | `feature/outbox`: Room bảng outbox (machine, paneKey, turn marker = `inbox.since` / `menu.since`, text, createdAt), chỉ text theo D13; nối lại thì gửi nếu pane vẫn cùng turn, khác turn thì giữ + hỏi; hết hạn 30 phút; kiểm lại role; chip "Đang chờ gửi" + sửa / huỷ | opus | MC-B4b, MC-B5 |
| MC-G2 | `feature/drafts`: draft theo (machine, paneKey) lưu Room debounce 300 ms, khôi phục sau kill / restart, xoá khi desktop ack | sonnet | MC-B4b |
| MC-G3 | Hàng phím phụ v2: chọn + sắp phím, auto-repeat mũi tên, Esc / Tab / Ctrl-C, haptic, bộ phím theo loại pane (agent / shell) | sonnet | MC-B3 |
| MC-G4 | `feature/quickcmd`: saved prompts + `kind:"command"` (D14), 1 chạm gửi vào terminal, biến `{branch}` / `{file}`, ghim; WP nhỏ phía desktop native thêm field | sonnet | MC-B9 |
| MC-G5 | `feature/needsyou`: 1 màn gom mọi máy (máy đang nối từ store, máy chưa nối từ `WaitingStore` + cache), sắp theo `since`, mở / snooze tại chỗ, badge launcher | sonnet | MC-D4 |
| MC-G6 | Kết nối êm: giữ state cũ đánh dấu stale, banner chỉ sau deadline chờ 3 s, countdown lần thử tới, nút held retry (thử ngay, reset backoff), không nháy khi rớt < 3 s | sonnet | MC-A4 |

Tiến độ P-G (2026-12-16): [x] MC-G2 (draft Room v2 theo máy + pane, debounce 300 ms, giữ tới khi `ws.send` ack; 19 test; migration 1 -> 2 chưa test trên máy), [x] MC-G3 (phím phụ v2: chọn / sắp / reset theo loại pane, auto-repeat; 30 test; nút chỉnh phím cuối danh sách cuộn), [x] MC-G6 (calm 3 s nay phủ cả Terminal / Queue / dòng dữ liệu cũ ở Home; phần còn lại đã có từ A4 / A7; 5 test).

### P-H Parity QA, hiệu năng, cutover

| WP | Phạm vi | Model | Phụ thuộc |
|---|---|---|---|
| MC-H1 | Chạy checklist mục 6 trên máy thật + tablet (skill `jin-qa`), Roborazzi 2 theme x en / vi, so với `apps/mobile/shots` | sonnet | P-A tới P-G |
| MC-H2 | Hiệu năng: baseline profile, Macrobenchmark cold start, JankStats chat / terminal / diff, soak 8 giờ RAM | opus | MC-H1 |
| MC-H3 | Build: `buildRemoteApk` gọi `./gradlew :app:assembleRelease` (`apps/android`), ghi `version.properties`, `verifyApk` trỏ `apps/android/cert.sha256`, sửa `remote-apk.mjs`, `qa-remote.mjs`, `test.yml` thêm Gradle test, `docs/orrery-remote.md` | sonnet | MC-00.1 |
| MC-H4 | Update tại chỗ: cài Flutter 4.x release, ghép 2 máy, bật push, cài Compose release cùng key; kiểm máy còn, push còn, khoá app còn; thử cả minSdk biên | opus | MC-A8, MC-H3 |
| MC-H5 | Cutover: xoá Flutter (mục 9), cập nhật `.code_index/`, `CLAUDE.md`, `docs/`, chuyển `key.properties` + `cert.sha256` sang `apps/android` | haiku | MC-H4, native desktop xong |

Tiến độ P-H (2026-12-16): [x] MC-H3 (đường build Compose sau cờ `--compose` / `ORRERY_PHONE_BUILD=compose`, mặc định vẫn Flutter tới MC-H5; job `android` trong `test.yml`; cert + key.properties ở `apps/android` chưa kiểm bằng build thật; report `.planning/mobile-compose/WP-H3-report.md`).

## 8. Cutover + release

1. Compose chỉ phát hành khi P-H xanh **và** native desktop (`.planning/native-ui/`) xong (chủ nhân chốt).
2. Trước đó Flutter vẫn build qua `buildRemoteApk`; hotfix Flutter giữ versionCode theo công thức cũ.
3. Bản cutover: cùng `applicationId`, cùng cert (`cert.sha256` không đổi), versionCode theo `phoneVersionCode` của desktop
   version mới nên lớn hơn mọi bản Flutter. Lần mở đầu chạy migrator (D2).
4. Desktop CI không đổi: vẫn tải `orrery-remote.apk` từ release `remote-apk-v<ver>`.
5. Tự update trong app Flutter (`lib/update`) đọc GitHub releases nên user đang dùng Flutter nhận bản Compose như update bình thường.

## 9. Xoá sau cutover

- `apps/mobile/` toàn bộ: `lib/`, `test/`, `tool/`, `rust/` (crate FRB, `phone_cli`), `rust_builder/`, `pubspec.*`,
  `l10n.yaml`, `flutter_rust_bridge.yaml`, `analysis_options.yaml`, `dart_test.yaml`, `shots/` (giữ vài ảnh so sánh ở
  `docs/qa/` nếu cần), `android/` (sau khi chuyển key + cert), `.code_index/mobile.md` (đưa vào `archive/`).
- `fake_gateway` chuyển sang `ffi-remote/examples` trước khi xoá.
- `scripts/dist-tauri.mjs`: bỏ `syncPubspecVersion`, `pubspecVersionName`, nhánh `flutter build`.
- Không xoá: `core-remote-proto`, `docs/remote-integration.md`, relay, PWA.

## 10. Rủi ro

| Rủi ro | Hệ quả | Giảm |
|---|---|---|
| Không đọc được store `flutter_secure_storage` cũ | Mọi user phải ghép lại máy | Spike MC-00.4 sớm; fallback màn ghép lại có lý do |
| Terminal Compose chậm hơn xterm Flutter | Hỏng mục tiêu mượt | Spike MC-00.3 có số đo, cổng P-B < 16 ms, damage theo dòng |
| UniFFI + cargo-ndk làm build chậm / khó trên CI | CI dài, máy Windows build lỗi | Build Rust tách task có cache, chỉ arm64 cho release |
| Outbox gửi tin vào turn đã đổi | Agent nhận câu trả lời sai ngữ cảnh | Gắn turn marker, khác turn thì giữ + hỏi, hết hạn 30 phút, không queue menu / quyền |
| minSdk 26 bỏ máy Android 7 | Một số máy không update | Hỏi chủ nhân (D3); giữ Flutter 4.x cho máy đó |
| Firebase init lúc chạy khác Flutter | Mất push sau update | MC-H4 kiểm token mới + `push.register` lại khi khởi động |
| 2 app song song lâu (Flutter hotfix + Compose) | Lệch tính năng | Đóng băng tính năng mới trên Flutter từ P-A; chỉ hotfix |
| Parity sót màn nhỏ | Regression sau release | Checklist mục 6 theo file, MC-H1 tick từng dòng |
| Chép code Orca | Vi phạm MIT nếu thiếu notice | Giữ file `THIRD_PARTY_NOTICES` cho Orca (MIT) + Termux (Apache-2.0) |

## 11. Bước tiếp

1. Chủ nhân chốt D2, D3, D5, D13, mốc đóng băng Flutter.
2. Thêm WP vào hệ WP (`wp.json` riêng `apps/android` hoặc mục mới), tạo `.code_index/android.md`.
3. Chạy P-0 (5 WP, MC-00.2 / 00.3 / 00.4 song song sau MC-00.1).
