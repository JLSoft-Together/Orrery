# SPEC-06: App macOS bằng SwiftUI (`apps/mac`)

Bản 2 (sau R1), 09/12/2026. Phase: P0 (spike S2, S5 phần mac, S6, S7; S2 chủ SPEC-03 WP-03.S2, S5 chủ SPEC-07 WP-07.0, S8 chủ SPEC-01 WP-01.S8), P3 (khung app), P4 đến P12 (port view). Nguồn: `PLAN-native-ui.md`, `DECISIONS.md` (C2, C5, C6, C7, C8, C9, C10, C11, C12, C13, C15, C16), `research/R0-digest.md`, `SPEC-00` đến `SPEC-04`, `SPEC-07` (WebHost, 1 instance Vue fallback), `SPEC-09` (E2E bridge chung, định nghĩa RAM C15), `SPEC-10` (`core-instance`, bundle id, feed). Chốt cắt ngang theo `reviews/RESOLUTIONS-R1.md` (X1 đến X26) và `reviews/RESOLUTIONS-R2.md` (Y1 đến Y18); câu ghi **[chờ chủ nhân, câu `<id>`]** trỏ id câu hỏi ở trang `https://orrery.jinvu.vn/migrate-engine/r3/`. Cây thư mục Swift mục 1.2 là chuẩn cho mọi spec (X17). Dẫn chứng `file:line` tính theo nhánh `feat/new_engine_ui` ngày viết, đường dẫn tương đối gốc repo. "Chưa kiểm" = chưa đọc code hoặc chưa chạy thử để xác nhận.

Quy ước iOS của chủ nhân (skill `ios-swiftui-conventions`) áp phần dùng được cho macOS: MVVM feature-first, XcodeGen `project.yml` (không commit `.xcodeproj`), View không gọi service hệ thống trực tiếp, `init` rẻ và việc nặng vào `.task`, list lớn dùng AppKit, continuation phải resume ở mọi nhánh. Không áp: String Catalog (C: i18n từ Rust, SPEC-04 mục 4.3), Asset Catalog cho màu (SPEC-04 mục 1.8), một `NavigationStack` (app desktop nhiều vùng, dùng router riêng ở mục 6).

## 0. Phát hiện cần chủ nhân biết trước

| # | Phát hiện | Dẫn chứng | Hệ quả |
|---|---|---|---|
| F1 | Bản mac hiện tại **không ký Developer ID, không notarize, không hardened runtime**: `signingIdentity: "-"` (ký ad-hoc), `hardenedRuntime: false`, `minimumSystemVersion: "11.0"` | `apps/shell/tauri.release.json:34-37` | Chủ nhân chốt **không đăng ký Apple Developer** (ANSWERS-R3 C18): bản native giữ ký ad-hoc, không notarize, không hardened runtime như hôm nay. Sparkle 2 cần Developer ID nên **không dùng Sparkle**; giữ updater tự viết (mục 9.4) |
| F2 | `dist-tauri.mjs` không có bước `codesign`, `notarytool`, `stapler`; build **2 dmg riêng** arm64 và x64, không universal | `scripts/dist-tauri.mjs:19-22`, `:26`, `:163-177` | Script mac mới chỉ ký ad-hoc (`codesign --sign -`), không notarize (C18); **giữ 2 dmg theo arch** tới khi hết bản 4.x vì updater 4.x chọn asset theo arch (`core-desk/src/update/pick.rs:15`, R1B-12, SPEC-10 mục 5.3); binary bên trong vẫn universal được |
| F3 | Update mac hiện tại tự viết: tải dmg, `ditto` sang `.ccm-new`, `xattr -dr com.apple.quarantine`, `hdiutil detach`, `open` | `apps/shell/src/update_host.rs:52-69` | Giữ cơ chế này, port sang native (C18, mục 9.4): xoá quarantine thủ công vẫn cần vì app không notarize |
| F4 | Bundle id: release `dev.ccm.monitor`, dev `dev.ccm.orrery.shell` | `apps/shell/tauri.release.json:3`, `apps/shell/tauri.conf.json:5` | Bản chính giữ `dev.ccm.monitor` (C13). Preview dùng **id riêng `dev.ccm.monitor.preview`** (chủ nhân chốt C14; R1A-12, SPEC-10 mục 2.1): 2 app cùng id cài song song làm LaunchServices, quyền notification, login item, updater, Keychain ACL nhập nhằng. Data dir vẫn chung vì đường dẫn cố định `Application Support/ccm` (`core-store/src/persist/datadir.rs:22`), prefs ở Rust từ P1 nên không cần localStorage WK cũ |
| F5 | Chữ ký ad-hoc đổi mỗi bản build (C18: không có Developer ID nên designated requirement gắn với cdhash), mở Preview khác bundle id, hay đổi từ bản Tauri sang native đều làm đổi "designated requirement": Keychain có thể từ chối đọc mục `safe-storage-key`. Bug có sẵn: `Vault::master(create=true)` coi mọi lỗi đọc là "chưa có" rồi sinh khoá mới đè, mất mọi secret `o1:` | `apps/shell/src/vault.rs:172-180` (`None if create` sinh khoá mới), `:28` (lỗi bị nuốt) | Sửa **trong 4.2.0**, trước mọi thay đổi chữ ký (X12, SPEC-01, SPEC-10 mục 4.3): phân biệt "không có" với "lỗi đọc", lỗi thì không tạo khoá mới, báo user + thử lại. SPEC-10 WP-10.4 chạy test máy thật đổi chữ ký theo SPEC-10 |
| F6 | `menu_toast.rs` trên mac **không** phải popup từ status item: nó là notification hệ thống có tối đa 3 nút trả lời menu (`mac_note::show`), chỉ hiện khi cửa sổ không focus, chờ 2 s (`GRACE`) | `apps/shell/src/menu_toast.rs:14`, `:344-350`, `:355-363`; `apps/shell/src/mac_note.rs:52-63` | Native giữ cùng hành vi qua `UNUserNotificationCenter` (mục 5.4). Toast thường trên mac chỉ làm Dock nảy, không bắn notification (`apps/shell/src/toast.rs:184-186`) |
| F7 | `power.rs` không xử lý sleep / resume: chỉ giữ máy thức khi agent bận (`desk:awake-busy`) và poll pin mỗi 30 s | `apps/shell/src/power.rs:9`, `:30-41`, `:53-64` | Native giữ nguyên; thêm lắng nghe sleep / wake là **đổi hành vi**, để tuỳ chọn (mục 5.9) |
| F8 | Các spec khác đặt thư mục Swift khác nhau: `apps/mac/Orrery/` (SPEC-00 mục 1.1), `apps/mac/Orrery/Term/` (SPEC-03 WP-03.10M-a, WP-03.10M-b), `apps/mac/Sources/OrreryUI/` (SPEC-04 mục 1.8, 5), `apps/mac/Orrery/Web/` (SPEC-07), `Sources/OrreryE2E/` (SPEC-09) | các spec đó | Mục 1.2 là chuẩn (X17): `Sources/FeatureTerminal`, `Sources/Router`, `Sources/AppShell`, `Sources/WebHost`, `Sources/E2EBridge`, `Tests/<Target>Tests`; các spec khác đổi theo |
| F9 | STTextView **GPLv3 hoặc license thương mại** (Gumroad, 25 EUR). Repo MIT (`package.json:4`). Dùng bản GPLv3 thì bản app phát hành phải theo GPLv3 | LICENSE.md của STTextView, tra 09/12/2026 | Chủ nhân chốt **tự viết editor trên TextKit 2**, bỏ STTextView (ANSWERS-R3 C9: "làm native hết, macOS dùng Swift để code"); S7 chỉ đo TextKit 2 (mục 7.3) |

## 1. Cấu trúc project `apps/mac`

### 1.1 Quyết định

| # | Quyết định | Lý do |
|---|---|---|
| M1 | **AppKit lifecycle** (`NSApplicationDelegate` + `NSWindow` + `NSHostingView`), không dùng `App` / `Scene` của SwiftUI. Mọi nội dung vẽ bằng SwiftUI | Cần toàn quyền `NSApp.mainMenu` dựng từ `MenuSpec` (SwiftUI dựng lại main menu khi scene đổi; chưa kiểm trên macOS 15 nhưng là rủi ro đã biết), status item động, đóng cửa sổ chính = ẩn, khoá single instance trước khi có UI, `applicationShouldTerminate` trả `.terminateLater`. Spike nhỏ ở WP-06.1 xác nhận |
| M2 | Swift package nội bộ `apps/mac/Package.swift`, mỗi feature + tầng là 1 target; app target chỉ có `main.swift` + `AppDelegate` | Trình biên dịch chặn import sai tầng (không cần test quét như `importRules.test.ts`); build song song |
| M3 | Bindings UniFFI nằm trong target riêng `OrreryFFI` biên dịch Swift 5 mode; mọi target khác Swift 6 strict | Cảnh báo concurrency của mã sinh không lan sang code app (mục 2.6) |
| M4 | Rust là 1 staticlib `libffi_swift.a` đóng trong `OrreryCore.xcframework` (1 slice macOS universal) | 1 cửa FFI (SPEC-00 A3); staticlib không cần nhúng / ký thêm dylib |
| M5 | 2 app target `Orrery` và `OrreryPreview` dùng chung toàn bộ source, khác bundle id + Info.plist + icon + feed update + khoá cargo-packager-updater (Ed25519, SPEC-10 mục 5.2) | C12, C14, C18, SPEC-10 mục 2.1 |

### 1.2 Cây thư mục

```
apps/mac/
  project.yml                    XcodeGen; .xcodeproj trong .gitignore
  Package.swift                  package "OrreryKit", swift-tools-version 6.0, platforms [.macOS(.v15)]
  App/                           main.swift, AppDelegate.swift, Orrery.entitlements (ký ad-hoc, không hardened runtime, không sandbox, mục 9.3),
                                 Info-Orrery.plist + Info-Preview.plist (sinh từ project.yml), Icons/
  Sources/
    OrreryFFI/                   OrreryCore.swift (sinh), module map + orrery_term.h (đường nóng)
    OrreryBridge/                CoreHost, ApiGateway, FrameBridge, MacUi, MacEffects, PaneHub, ErrorMap, Log
    OrreryUI/                    Theme/, Fonts/, Motion/, L10n/, Kit/, Focus/, Lists/ (NSTableView, NSOutlineView)
    WebHost/                     WebHost, WebPool, WebSlotView, Bridge, KeyMonitor, Overlay/, Browser/ (SPEC-07)
    AppShell/                    Windows/, Menu/, StatusItem/, Notify/, Dock/, Links/, Lifecycle/, Drop/, Update/
    Router/                      RootView, Route, RouteTable, WebFallbackView (SPEC-07)
    FeatureMonitor/              Model/, Views/
    FeatureRail/  FeatureWorkspace/  FeatureTerminal/  FeatureFiles/  FeatureEditor/  FeatureGit/
    FeatureAgentTools/  FeaturePalette/  FeatureRun/  FeatureDevices/  FeatureSettings/
    FeatureTelegram/  FeatureRemote/  FeatureDisk/  FeatureUsage/  FeatureHistory/
    E2EBridge/                   adapter UI cho e2e-host, chỉ có trong cấu hình Debug và QA (mục 8)
  Tests/
    OrreryBridgeTests/  OrreryUITests/ (snapshot)  Feature<X>Tests/
  UITests/                       XCUITest smoke
  Frameworks/                    OrreryCore.xcframework (sinh, .gitignore) + .stamp
```

Quy tắc phụ thuộc (khai trong `Package.swift`, compiler kiểm): `OrreryFFI` không import gì; `OrreryBridge` chỉ `OrreryFFI`; `OrreryUI` chỉ `OrreryBridge` (DTO token, i18n); `WebHost` chỉ `OrreryUI` + `OrreryBridge`; `Feature<X>` chỉ `OrreryUI` + `OrreryBridge` (+ `WebHost` nếu có pane webview), **không** import feature khác (dùng chung thì đưa xuống `OrreryUI` / `OrreryBridge`); `Router` import mọi `Feature<X>`; `AppShell` import `Router`; `E2EBridge` import `AppShell`; app target chỉ `AppShell` (+ `E2EBridge` trong Debug / QA).

File Swift ≤ 400 dòng, model / store ≤ 300 dòng. Script `scripts/mac-arch-check.mjs` (mới) đếm dòng file trong `apps/mac/Sources` và báo trong `npm run qa`; chạy cùng bước `arch` của project.

### 1.3 `project.yml` (phác thảo)

```yaml
name: Orrery
options: { bundleIdPrefix: dev.ccm, deploymentTarget: { macOS: "15.0" } }
packages:
  OrreryKit: { path: . }
settings:
  base: { SWIFT_VERSION: "6.0", SWIFT_STRICT_CONCURRENCY: complete, ENABLE_HARDENED_RUNTIME: NO, CODE_SIGN_IDENTITY: "-" }
targetTemplates:
  OrreryApp:
    type: application
    platform: macOS
    sources: [App/main.swift, App/AppDelegate.swift]
    dependencies:
      - { package: OrreryKit, product: AppShell }
      - { framework: Frameworks/OrreryCore.xcframework, embed: false }
    preBuildScripts:
      - name: Build Rust core
        script: node "$SRCROOT/../../scripts/mac-core.mjs" --xcode
        inputFileLists: [Frameworks/rust-inputs.xcfilelist]
        outputFiles: [$(SRCROOT)/Frameworks/.stamp]
    postBuildScripts:
      - name: Copy orrery-core
        script: node "$SRCROOT/../../scripts/mac-core.mjs" --copy-bins "$TARGET_BUILD_DIR/$EXECUTABLE_FOLDER_PATH"
targets:
  Orrery:
    templates: [OrreryApp]
    info:
      path: App/Info-Orrery.plist
      properties:
        CFBundleName: Orrery
        CFBundleIdentifier: dev.ccm.monitor
        LSMinimumSystemVersion: "15.0"
        ATSApplicationFontsPath: Fonts
        CFBundleURLTypes: [{ CFBundleURLName: dev.ccm.monitor.link, CFBundleURLSchemes: [agent-monitor] }]
        NSLocalNetworkUsageDescription: Orrery Remote lets your paired phone reach Orrery on this local network.
        NSBonjourServices: [_orrery._tcp]
        OrreryFeedURL: https://github.com/JLSoft-Together/Orrery/releases/download/feed-stable/latest.json
        OrreryChannel: stable
  OrreryPreview:
    templates: [OrreryApp]
    info: { path: App/Info-Preview.plist, properties: { CFBundleName: Orrery Preview, CFBundleIdentifier: dev.ccm.monitor.preview, OrreryFeedURL: https://github.com/JLSoft-Together/Orrery/releases/download/feed-preview/latest.json, OrreryChannel: preview } }
```

- `NSLocalNetworkUsageDescription` và `NSBonjourServices` chép từ `apps/shell/Info.plist:5-10`. URL scheme từ `apps/shell/tauri.conf.json:17-20` (`agent-monitor`, `apps/shell/src/config.rs:8`). SwiftTerm, swift-snapshot-testing khai trong `Package.swift` (target `FeatureTerminal`, test).
- Feed: GitHub Releases theo SPEC-10 mục 5.4 (release cố định `feed-stable` / `feed-preview`, `prerelease: true`, không thêm hạ tầng; R1A-35). `ORRERY_ARCH` là biến build (`arm64` / `x86_64`) vì giữ 2 dmg theo arch (F2). Bỏ đề xuất `orrery.jinvu.vn/update/...`. Bản `SwiftTerm` 1.99.6 theo R0 mục 7, khoá lại ở WP-06.0. Không dùng Sparkle (C18).
- Cấu hình build: `Debug` (bundle id `dev.ccm.orrery.shell`, cùng id dev của Tauri `apps/shell/tauri.conf.json:5` và của Windows SPEC-05 mục 4.4; `ONLY_ACTIVE_ARCH`, data dir tạm qua env của scheme như `shell:dev`), `Release`, `QA` (= Release + cờ `ORRERY_E2E`, mục 8; bundle id `dev.ccm.orrery.shell`, data dir tạm; cùng nghĩa build QA `--profile qa --features e2e` của Windows, tên chuẩn ở SPEC-09 mục 4.5, R2A-26). Bỏ id `dev.ccm.monitor.dev` (R1A-11).

### 1.4 Build Rust XCFramework

Script mới `scripts/mac-core.mjs` (Node, cùng kiểu `dist-tauri.mjs`):

| Bước | Lệnh | Ghi chú |
|---|---|---|
| 1 | Tính khoá cache: hash `apps/core/Cargo.lock` + `git ls-files -s` của các crate trong cây phụ thuộc `ffi-swift` (`cargo metadata` lọc path dep) + bản `rustc` + `--release` / debug + danh sách arch | So với `Frameworks/.stamp`; khớp thì thoát 0 ngay (< 300 ms) |
| 2 | `cargo build -p ffi-swift --lib --target <triple> -j $JIN_MAX_THREADS` (`--release` cho Release / E2E) | Debug từ Xcode chỉ build `$NATIVE_ARCH_ACTUAL`; Release build `aarch64-apple-darwin` + `x86_64-apple-darwin` |
| 3 | `lipo -create` 2 file `libffi_swift.a` thành 1 universal | |
| 4 | `cargo run -p ffi-swift --bin uniffi-bindgen -- generate --library <lib> --language swift --out-dir <tmp>` | Library mode (proc-macro), cùng bản UniFFI 0.33.0 với crate; ra `OrreryCore.swift`, `OrreryCoreFFI.h`, `.modulemap` |
| 5 | Chép `.swift` vào `Sources/OrreryFFI/`; header + `orrery_term.h` vào thư mục headers | |
| 6 | `xcodebuild -create-xcframework -library <universal.a> -headers <dir> -output Frameworks/OrreryCore.xcframework` | Ghi `.stamp` sau cùng để build hỏng không để lại stamp đúng |
| 7 | `--copy-bins <dir>`: build `orrery-core`, `orrery-bridge` (`-p core-bin -p core-bridge`, như `dist-tauri.mjs:161`) theo arch, `lipo`, chép vào `Contents/MacOS/` | Thay `externalBin` của Tauri (`tauri.release.json:19`) |

- Gọi từ Xcode: pre-build script phase (mục 1.3). Xcode chạy script với `PATH` tối giản, nên script tự thêm `$HOME/.cargo/bin` và `/opt/homebrew/bin` vào `PATH`. Tiền lệ trong repo: app điện thoại build Rust bằng script phase `before_compile` của cargokit (`apps/mobile/rust_builder/macos/rust_lib_orrery_remote.podspec:28-36`).
- `Frameworks/rust-inputs.xcfilelist` do script sinh (danh sách file `.rs` + `Cargo.toml`) để Xcode chỉ chạy phase khi Rust đổi.
- Build tay ngoài Xcode: `node scripts/mac-core.mjs --release --universal`. Agent được tự build debug / QA và chạy E2E nhóm của WP mình (ANSWERS-R3 C31, riêng dự án này); không build phát hành.

## 2. Lớp cầu `ffi-swift` nhìn từ Swift

### 2.1 Bề mặt FFI

| Nhóm | Kiểu UniFFI | Swift thấy | Luồng |
|---|---|---|---|
| Khởi động | `#[uniffi::export] async fn core_prepare(cfg: HostConfigDto) -> Result<Arc<CoreHandle>, OrreryError>` (bọc `host_core::facade::prepare`) | `try await corePrepare(cfg:)` | SPEC-00 mục 5.2 |
| Boot phụ | `mac_adopt_login_shell_path()`, `appearance_bounds()` / `set_appearance_bounds()`, `instance_acquire()` (bọc `host_core::facade`) | gọi đồng bộ | mục 3.1, 3.2, 4 |
| Gắn vỏ | `CoreHandle::attach(ui: Arc<dyn HostUiCallback>, fx: Arc<dyn UiEffectsCallback>)` bọc `host_core::facade::attach`, façade gọi **chữ ký duy nhất** `HostCore::attach(ui, ShellKind::Native(fx))` ở SPEC-00 mục 5.2 (Y7, R2A-09); Swift không thấy `WorkspaceHost` | protocol `HostUiCallback`, `UiEffectsCallback` | SPEC-01 mục 4 (`HostUi` là nguồn duy nhất), `UiEffects` (X4) |
| View model | `CoreHandle::vm() -> Arc<VmHandleFfi>`; `VmHandleFfi::start(observer: Arc<dyn VmObserver>)`, `set_focus`, `set_visible`, `observe(DerivedView) -> Arc<ObserveGuard>`, `send(ClientMsgDto)`; pump monitor chạy trong `host-core` (X2), FFI chỉ nhận frame | protocol `VmObserver { func onFrame(frame: FrameDto) }` | SPEC-02 mục B4 |
| API có type | mỗi domain 1 object: `CoreHandle::git() -> Arc<GitApiFfi>` ...; hàm `async` hoặc đồng bộ trả ngay | `try await git.changesDiff(req:)` | SPEC-02 mục A5 |
| Event `ccm:*` | `HostUiCallback::emit(target, event: UiEventDto)` (enum có dữ liệu; lô đã gom ở `HostCore::emit`, Swift không gom thêm) | `switch event` | SPEC-00 F3, T7 |
| i18n, theme | `i18n_t(key, args) -> String`, `i18n_table(locale) -> [String: String]`, `theme_resolve(id, scheme, custom) -> TokensDto` (từ `ui-base`, X2), `menu_spec(locale) -> MenuSpecDto`, `shortcut_match(KeyEventDto) -> Option<String>` | gọi đồng bộ | SPEC-04 mục 1.8, 4.2, 6.2, 6.3 |
| Webview | `web_boot(slot) -> WebBootDto { url, init_script }` (bọc `host_core::facade::web_boot`), `web_nav(kind, url) -> NavDecision`, `ipc_dispatch(page, ch, args_json) async` (cùng qua façade) | `WebHost` (SPEC-07) | SPEC-07 mục 2.6, 5.2 |
| Terminal | `TermHubFfi` (UniFFI) cho input, resize, lệnh, event; byte output qua **C ABI** | mục 2.5 | SPEC-03 mục 4.2 |
| Log | `log_line(level, tag, text)` | `Log.ui.error(...)` | SPEC-00 mục 7 |

Ranh giới (X2): `ffi-swift` chỉ được gọi `host_core::facade` (façade hẹp), `ui-api`, `ui-base`, `core-vm` (type) và `term-core` (đường nóng); không gọi module khác của `host-core` (`mac_env`, `appearance`, `web::nav`, `e2e`... đều đi qua façade). `layer-rules` (SPEC-00 mục 3.2) kiểm cạnh này.

Danh sách hàm façade: **SPEC-00 mục 5.3 là bảng đủ** (Y7, R2A-10; `prepare`, `attach(core, ui, ShellKind::Native(fx))`, `shutdown`, `confirm_quit`, `mac_adopt_login_shell_path`, `appearance_bounds` / `set_appearance_bounds`, `instance_acquire`, `vm`, `term_hub`, `web_boot` / `web_nav` / `ipc_dispatch`, `tray_state`, `log_line` / `install_panic_hook`, `e2e_attach`). Spec này còn gọi 3 hàm chưa có trong bảng đó, phải thêm vào SPEC-00 mục 5.3 cùng PR với WP-06.2 (luật của SPEC-00):

| Hàm cần thêm | Bọc | Dùng ở |
|---|---|---|
| `flush_prefs(core)` | `Prefs::flush` (đồng bộ) | mục 3.4 (`NSSetUncaughtExceptionHandler`) |
| `handle_link(core, raw)` | `links::handle` + `LinkGate` | mục 5.6 |
| `login_item_get(core)`, `login_item_set(core, on)` | `host-core::autostart` (SPEC-10 mục 3.5) | mục 5.5 |

`menu_spec`, `menu_state`, `shortcut_match`, `route_table` đi qua `ui-api` / `ui-base` / `core-vm` (không qua façade).

Token PTY, app key, URL WS không bao giờ qua FFI (SPEC-00 mục 9), **trừ một ngoại lệ có tên** (R1A-14): `WebBootDto` mang URL `{origin}/?k={key}&...` và init script chứa bridge token 32 byte, vì `WKWebView` tạo trong Swift phải tải URL đó. `WebBootDto` mờ với Swift (Swift chỉ chuyển nguyên cho `WKWebView.load` / `WKUserScript`, không đọc, không log; `Debug` description trả `"<redacted>"`). Test Rust `ffi-swift/tests/no_secret.rs` quét `#[derive(uniffi::Record)]` theo danh sách tên cụ thể (`app_key`, `token`, `secret`, `password`, `api_key`; không quét chữ `key` chung vì báo nhầm pane key, i18n key, R1A-30) với allowlist đúng 1 mục `WebBootDto`. Phương án thay nếu chủ nhân không chấp nhận: Rust đặt cookie `ccm_app` qua `WKHTTPCookieStore` để URL không chứa key (SPEC-07 mục 5.5).

### 2.2 Model `@Observable` nhận `FrameDto`

Swift giữ 1 object `@Observable` mỗi hàng, sửa field tại chỗ; view list chỉ phụ thuộc mảng `order` (SPEC-02 B4). Observation (macOS 14+) theo dõi từng property, nên đổi 1 field của 1 hàng chỉ vẽ lại view đọc field đó.

```swift
@MainActor
@Observable
final class MonitorStore {
    private(set) var order: [String] = []
    private(set) var header = HeaderDto.empty
    @ObservationIgnored private var rows: [String: TerminalRowModel] = [:]
    @ObservationIgnored private var rev: UInt64 = 0
    @ObservationIgnored var onGap: (() -> Void)?

    func row(_ id: String) -> TerminalRowModel? { rows[id] }

    func apply(_ frame: FrameDto) {
        guard frame.full || frame.baseRev == rev else { onGap?(); return }
        rev = frame.rev
        if frame.full { rows.removeAll(keepingCapacity: true) }
        for id in frame.changes.removed { rows[id] = nil }
        for dto in frame.changes.upserted {
            if let row = rows[dto.id] { row.apply(dto) } else { rows[dto.id] = TerminalRowModel(dto) }
        }
        if frame.full || frame.orderChanged, let next = frame.terminalOrder { order = next }
        if let h = frame.header { header = h }
    }
}
```

- `TerminalRowModel.apply` chỉ gán field khác giá trị cũ để không kích hoạt vẽ lại thừa.
- Struct `Frame` / `FrameDto` của SPEC-02 B4 là nguồn duy nhất (R1A-26): code mẫu dùng đúng trường `rev`, `base_rev`, `full`, `changes` (`upserted` đã map sang `TerminalRowDto`, `removed`), `terminal_order` (optional), `order_changed`, `header`; Swift không tự thêm field. Lệch rev thì `onGap` gọi `vm.resync()` thay vì tự đoán.
- Sắp xếp, lọc, nhóm làm trong `core-vm`; Swift không sort trong `body` (quy ước iOS).
- Slice lớn (rail, inbox, usage) mỗi slice 1 store, chỉ `observe(DerivedView::...)` khi view hiện (giữ guard trong `.task`, thả khi view biến mất).

### 2.3 MainActor hop

```swift
final class FrameBridge: VmObserver {
    let frames: AsyncStream<FrameDto>
    private let sink: AsyncStream<FrameDto>.Continuation

    init() { (frames, sink) = AsyncStream.makeStream(of: FrameDto.self, bufferingPolicy: .unbounded) }

    func onFrame(frame: FrameDto) { sink.yield(frame) }
}
```

- App tạo `Task { @MainActor in for await f in bridge.frames { store.apply(f) } }`, huỷ khi shutdown.
- `FrameBridge` chỉ giữ `Continuation` (vốn `Sendable`), nên conform protocol UniFFI (Swift cài trait Rust phải `Sendable`, tài liệu UniFFI Swift) không cần `@unchecked`.
- Rust Pump không bao giờ chờ UI (không `DispatchQueue.main.sync` cho frame). `.unbounded` vì delta không được bỏ; Rust đã gộp max 60 frame/s khi hiện, 1 frame/s khi ẩn (SPEC-02 B3). Hàng đợi > 120 frame thì gọi `vm.resync()` và bỏ hàng đợi.
- `HostUiCallback` chặn (`confirm`, `pick`, `save_as`) bị gọi từ thread Rust không phải main (SPEC-00 T4): cài bằng `DispatchQueue.main.sync` + `NSAlert.runModal()` / `NSOpenPanel.runModal()`, debug assert `!Thread.isMainThread`. Hàm không chặn (`notify`, `badge`, `tray_refresh`, `emit`) dùng `Task { @MainActor in }`.

### 2.4 Actor gọi `ui-api` async + error mapping

```swift
actor ApiGateway {
    private let core: CoreHandle
    private var inflight: [String: Task<ChangesStatusDto, Error>] = [:]

    init(core: CoreHandle) { self.core = core }

    func changesStatus(root: String) async throws(AppError) -> ChangesStatusDto {
        if let running = inflight[root] { return try await AppError.wrap(running) }
        let git = core.git()
        let task = Task { try await git.changesStatus(root: root) }
        inflight[root] = task
        defer { inflight[root] = nil }
        return try await AppError.wrap(task)
    }
}
```

- `AppError` (enum `denied, notFound, busy, cancelled, invalid, failed(String?), unknown`) dựng từ `OrreryError` (`#[derive(uniffi::Error)]` sinh từ `ApiErrorCode`, SPEC-02 A4; có nhánh `Unknown` để Rust thêm mã mới không vỡ Swift). `AppError.wrap` đổi `CancellationError` thành `.cancelled`. Không string-matching lỗi (SPEC-00 mục 6).
- `ApiGateway` gom request trùng khoá và là chỗ duy nhất map lỗi. ViewModel `@MainActor` gọi `try await api.changesStatus(root:)` trong `.task`.
- Huỷ: view huỷ `.task` thì `Task` Swift huỷ; UniFFI drop future Rust (chưa kiểm ở 0.33, S6 mục 6).
- Panic Rust: release `panic = "abort"` (SPEC-00 mục 6) làm app chết, crash report hệ thống ghi lại (mục 3.4). Không bật unwind trừ khi S6 thấy cần.

### 2.5 Đường nóng byte terminal (C ABI)

Header viết tay `orrery_term.h`, export từ `ffi-swift/src/term_hot.rs` (SPEC-03 mục 4.2, WP-03.9):

```c
typedef void (*orrery_term_bytes_cb)(void *ctx, uint64_t pane, const uint8_t *ptr, size_t len);
void orrery_term_set_byte_cb(void *ctx, orrery_term_bytes_cb cb);
void orrery_term_clear_byte_cb(void);
```

```swift
import Synchronization

final class PaneHub: Sendable {
    private let feeds = Mutex<[UInt64: PaneFeed]>([:])

    func push(_ pane: UInt64, _ ptr: UnsafePointer<UInt8>, _ len: Int) {
        let chunk = [UInt8](UnsafeBufferPointer(start: ptr, count: len))
        feeds.withLock { $0[pane, default: PaneFeed()].append(chunk) }
    }

    func install() {
        orrery_term_set_byte_cb(Unmanaged.passRetained(self).toOpaque()) { ctx, pane, ptr, len in
            guard let ctx, let ptr else { return }
            Unmanaged<PaneHub>.fromOpaque(ctx).takeUnretainedValue().push(pane, ptr, len)
        }
    }
}
```

- Con trỏ chỉ hợp lệ trong callback nên luôn copy. `Synchronization.Mutex` có từ macOS 15 (C6), `Sendable`.
- Main thread: display link của view (`NSView.displayLink(target:selector:)`, macOS 14+) lấy max 512 KiB / frame / pane rồi `feed(byteArray:)` (SPEC-03 mục 4.2). Display link **chỉ bật khi `PaneFeed` có dữ liệu** (`push` bật qua `Task { @MainActor }` nếu đang tắt) và tự tắt sau 1 frame rỗng (R1A-34); pane không có byte thì không có vòng lặp 60 đến 120 Hz. `PaneFeed` > 4 MiB thì gọi `TermHubFfi.pause_read(pane)`.
- `ctx` sống suốt đời app; `orrery_term_clear_byte_cb` gọi trong shutdown.
- S2 đo cả C ABI và UniFFI `Vec<u8>`; UniFFI đạt < 0,1 ms / 64 KiB thì bỏ C ABI cho gọn (0.32 truyền `Data` Swift sang Rust không copy; chiều Rust sang Swift vẫn copy `RustBuffer`, chưa kiểm).

### 2.6 Tránh cảnh báo Swift 6

| Vấn đề | Cách làm |
|---|---|
| Mã sinh UniFFI còn cảnh báo concurrency; async không `Sendable` (tài liệu UniFFI Swift bản latest, issue #2448; 0.33.0 ghi "Fixed more strict concurrency errors", tra CHANGELOG 09/12/2026) | Target `OrreryFFI` đặt `swiftLanguageMode(.v5)` + `-strict-concurrency=minimal`; target khác `@preconcurrency import OrreryFFI` |
| Record / enum DTO | Bật `experimental_sendable_value_types = true` trong `ffi-swift/uniffi.toml` (có từ 0.27 theo CHANGELOG) nếu 0.33 chưa mặc định; DTO chỉ chứa value type |
| Object UniFFI (`CoreHandle`, `GitApiFfi`) | Rust phía sau là `Send + Sync`; Swift cầm trong `actor ApiGateway` hoặc `let` của object `Sendable`; không đánh dấu `@unchecked Sendable` hàng loạt (rủi ro che race, thảo luận PR UniFFI 01/2025) |
| Callback Swift cài trait Rust | class `final`, chỉ `let` bất biến hoặc `Mutex`; không giữ tham chiếu tới model `@MainActor` (hop bằng `AsyncStream` / `Task { @MainActor in }`) |
| View, ViewModel | `@MainActor` (Swift 6.2 có thể đặt default isolation MainActor cho target UI; cần Xcode 26, chưa kiểm bản Xcode trên máy chủ nhân) |
| Kiểm | `npm run qa` mở rộng: build `OrreryKit` với `-warnings-as-errors` cho mọi target trừ `OrreryFFI` (bước build này do chủ nhân / CI chạy, agent không tự build) |

## 3. App lifecycle

### 3.1 Khởi động

| # | Bước | Ở đâu | Thất bại |
|---|---|---|---|
| 1 | `main.swift`: gọi `macAdoptLoginShellPath()` (FFI qua `host_core::facade` tới `mac_env::adopt_login_shell_path`, hiện ở `apps/shell/src/mac_env.rs:25-54`, chạy đầu `main` `apps/shell/src/main.rs:147`) | trước mọi thứ, max 5 s (`mac_env.rs:37`) | quá 5 s thì bỏ, giữ PATH cũ |
| 2 | Đọc arg: `--hidden` (`apps/shell/src/config.rs:177`), link `agent-monitor://` (`apps/shell/src/links.rs:106-109`) | `AppDelegate.applicationWillFinishLaunching` | |
| 3 | Đăng ký nhận URL (`NSAppleEventManager` `kAEGetURL`) **trước** `didFinishLaunching` để link mở app không bị mất; link xếp hàng như `LinkGate` (`links.rs:22-55`, max 10) tới khi workspace sẵn sàng | `AppShell/Links` | |
| 4 | Single instance (mục 3.2): `instanceAcquire()` **trước** mọi đọc prefs (bước 5), trước `corePrepare` (SPEC-10 mục 3.1) | `AppShell/Lifecycle` | instance khác đang chạy: chuyển link / hỏi tắt rồi thoát |
| 5 | Tạo cửa sổ chính ngay với nền token đã lưu (prefs đọc đồng bộ qua FFI, < 20 ms mục tiêu), nội dung skeleton; `--hidden` thì không `orderFront` | `AppShell/Windows` | |
| 6 | `try await corePrepare(cfg)` trên thread nền: log, Desk boot, serve nhúng đợi `/health`, `PtyHost` (SPEC-00 mục 5.2); `PtyHost` gắn lại `orrery-core` đang giữ session từ lần crash trước nếu `pty-session.json` (do `orrery-core` ghi, Y2) còn hạn và `proto` khớp (mục 3.5, X1); `instance.json` (của `core-instance`) là file khác, chỉ ghi sau bước gắn lại / spawn này (thứ tự SPEC-00 mục 2.4 bước 3) | `OrreryBridge/CoreHost` | `PortInUse` / `Start`: `NSAlert` với chuỗi `host.port_in_use` / `host.start_failed` (thay `apps/shell/src/main.rs:156-160`) rồi `exit(1)` |
| 7 | `core.attach(MacUi, MacEffects)`; `vm().start(FrameBridge)` | | lỗi từng phần chỉ log (SPEC-00 mục 5.2) |
| 8 | Menu từ `menu_spec(locale)`, status item, delegate notification, Dock | `AppShell` | |
| 9 | Router hiện route đầu (Monitor); P3 là 1 instance Vue fallback `embed=app`, P4 `embed=app&chrome=none` (SPEC-07 mục 4.8) | `Router` | |
| 10 | Đề nghị chuyển vào Applications chạy nền sau khi cửa sổ hiện (giống `main.rs:217-225`) | mục 5.8 | |
| 11 | Updater tự viết (port `update_host.rs`, mục 9.4) bắt đầu lịch kiểm feed | `AppShell/Update` | |

Mục tiêu C15 "mở app tới thấy Monitor < 1,5 s": bước 5 hiện khung trước, bước 6 chạy song song. Đo bằng `os_signpost` từ `main` tới frame đầu có dữ liệu monitor.

### 3.2 Single instance và kênh Preview

Một thiết kế duy nhất: `core-instance` của SPEC-10 mục 3 (X10). Swift không tự thiết kế khoá.

- Khoá: `flock(LOCK_EX | LOCK_NB)` trên `<data>/instance.lock` (data dir mac `~/Library/Application Support/ccm`, `apps/core/crates/core-store/src/persist/datadir.rs:22`), kênh điều khiển Unix socket `<data>/ctl.sock` mode `0600`, `instance.json` có `ctlToken`; op `hello` / `quit` / `link` / `show`. Swift gọi `instanceAcquire()` (FFI qua `host_core::facade`, bước 4 mục 3.1) và xử lý kết quả theo bảng SPEC-10 mục 3.2 (cùng kênh: `link` hoặc `show` rồi thoát; khác kênh mở bằng link: `link` không hỏi; khác kênh mở bằng icon: hộp "Thoát và mở", `quit` chờ max 30 s; `declined` thì báo và thoát). Tên file khoá cũ `orrery.lock` bỏ.
- Lớp tương thích Tauri 4.0 / 4.1 trên mac (cùng tinh thần X10 Windows): plugin `tauri-plugin-single-instance 2.5.5` trên mac dùng Unix socket `/tmp/<identifier đổi . và - thành _>_si.sock`, tức `/tmp/dev_ccm_monitor_si.sock`; bản mở sau `connect`, ghi `cwd\0\0arg1\0arg2...` rồi `exit(0)`; nếu `connect` lỗi `NotFound` / `ConnectionRefused` thì tự xoá file và nhận làm chủ (source plugin `src/platform_impl/macos.rs:31-61`, `:63-74`, `:80-97` trong cache cargo). Native (Preview và 5.x) **cũng nghe** socket này, nhận args và chuyển vào cùng đường `Peer::link` / `show`; nhờ vậy 4.0 / 4.1 mở sau native thì chuyển link rồi thoát, không bind lại cổng 4317.
- Siết socket `/tmp` (Y11, R2A-22; socket này không có token như plugin gốc): tạo socket với `umask` cho quyền `0600`; mỗi kết nối kiểm `getpeereid` cùng uid với app, khác uid thì đóng ngay; chỉ nhận đối số là URL `agent-monitor://` qua được `links::parse` hoặc `--hidden`, mọi đối số khác (và `cwd`) bỏ; gói > 8 KiB bỏ; đi qua `LinkRate` (max 10 / phút) như link thường. Lọc nằm trong `core-instance::compat` (Rust, dùng chung với bộ lọc `WM_COPYDATA` của SPEC-05 mục 4.4), test L0 `compat_socket_rejects_other_uid`, `compat_args_filter`. Giữ tới P12 (SPEC-10 mục 6.1). Chiều ngược (4.0 / 4.1 đang chạy): native thấy socket sống nhưng không có `instance.json` thì theo dòng "Bản đang chạy là Tauri 4.0 / 4.1" của SPEC-10 mục 3.2 (báo đóng bản cũ, không kill; phát hiện bằng `NSRunningApplication` bundle id `dev.ccm.monitor`). 4.2.x Tauri có `core-instance` (SPEC-10 WP-10.1).
- E2E: cờ duy nhất `ORRERY_E2E_NO_SINGLE=1` theo điều kiện SPEC-10 mục 3.3 (cấu hình QA + data dir tạm + keyring service khác `Orrery`); vẫn lấy `flock` trên data dir tạm, không nghe socket tương thích.
- Test: L0 `core-instance` (SPEC-10 WP-10.1); ma trận chéo theo SPEC-10 WP-10.1 (G3: {4.0.11, 4.1.0, 4.2.N, Preview}; 5.0 vào từ G5, R2B-13) x thứ tự mở x kiểu mở (icon, link, login item) trên VM macOS.

### 3.3 Shutdown

| Đường vào | Xử lý |
|---|---|
| Cmd+Q, menu Quit, status item Quit, Dock Quit, `NSApp.terminate`, op `quit` từ `core-instance` | `applicationShouldTerminate` trả `.terminateLater`, chạy `try await core.confirmQuit()` (async trên host-rt, không chặn main thread; R1A-16) |
| Đóng cửa sổ chính (nút đỏ, Cmd+W khi focus ở cửa sổ) | ẩn, không thoát (`apps/shell/src/window.rs:289-296`); mac không có thông báo "đang chạy nền" (`window.rs:306` chỉ Windows) |
| Đóng cửa sổ cuối | `applicationShouldTerminateAfterLastWindowClosed` = `false` (khớp `main.rs:241-247`) |
| Bấm Dock khi không có cửa sổ hiện | `applicationShouldHandleReopen` hiện cửa sổ chính (`main.rs:250`) |
| Updater cài bản mới (mục 9.4) | Updater gọi `core.confirmQuit()` trước khi `ditto`; user huỷ thì hoãn cài, giữ file đã tải |

`core.confirmQuit()` giữ đúng logic `lifecycle.rs` dời sang `host_core::lifecycle` (SPEC-00 mục 5.2):
1. File chưa lưu (`confirm_unsaved`, `apps/shell/src/lifecycle.rs:277-296`): có auto save thì lưu hết; không thì hỏi 3 nút Lưu / Không lưu / Huỷ (`unsaved_prompt`, `lifecycle.rs:143-146`; chọn nút `lifecycle.rs:155-163`); lưu lỗi thì báo và huỷ thoát. Chờ lưu max 15 s (`SAVE_WAIT`, `lifecycle.rs:15`).
2. Pane còn chạy + run đang sống (`confirm_quit`, `lifecycle.rs:303-312`; census chờ 3 s, `lifecycle.rs:14`): hỏi xác nhận nếu có.
3. Đồng ý: lưu bounds, `Prefs::flush()` đồng bộ (X15, không chờ gom 250 ms), `core.shutdown()` (hook remote, power dispose, `lifecycle::clean`, `pty.stop`, serve stop deadline 3 s), `NSApp.reply(toApplicationShouldTerminate: true)`.

Nguồn "file chưa lưu": P3 đến P5 editor nằm trong instance Vue fallback duy nhất (SPEC-07 mục 4.1, X5), `WorkspaceService` của `host-core` (code WP-01.14, bật thực thi WP-01.18) hỏi qua bridge `ccm:editor-save-all` tới đúng instance đó; từ P6 `EditorStore` Swift báo `workspace.editor_dirty(files, auto_save)` mỗi khi đổi, `save_all` gọi lưu native và trả kết quả, trong giai đoạn lai `WorkspaceService` hỏi cả 2 nguồn. Logic hỏi vẫn ở Rust, chỉ nguồn dữ liệu đổi. Chống hỏi 2 lần: cờ `CONFIRMING` như `apps/shell/src/tray.rs:113`, `:127-139`.

### 3.4 Crash log

- Panic Rust (abort): crash report hệ thống `~/Library/Logs/DiagnosticReports/Orrery-*.ips`; `bug_report` (`apps/shell/src/bug_report.rs`, dời `host-core` theo SPEC-01) thêm lấy file `.ips` mới nhất của bundle id, chỉ phần stack, không env.
- Crash Swift: MetricKit `MXCrashDiagnostic` giao ở lần chạy sau, Swift ghi tóm tắt qua `log_line("error", "mac", ...)`.
- Thoát không sạch: giữ cờ `unclean` từ `desk:run-boot` (`lifecycle.rs:319-336`). Log UI: `os.Logger(subsystem: "dev.ccm.monitor")` (Preview: `dev.ccm.monitor.preview`), lỗi quan trọng sang `shell.log` (SPEC-00 mục 7).
- Prefs khi crash (X15, Y12): panic hook Rust flush prefs bằng `try_lock` có deadline 200 ms (thread panic có thể đang giữ khoá prefs; quá hạn thì ghi snapshot cuối, không chờ khoá vô hạn, SPEC-02) rồi abort; test `panic_while_prefs_locked_still_exits`; Swift cài `NSSetUncaughtExceptionHandler` gọi `core.flushPrefs()` (cố gắng, không đảm bảo với crash do signal). Mất tối đa 1 lô gom 250 ms ở crash Swift do signal; test kill -9 ở SPEC-02 WP-02.5.
Không gửi crash ra mạng (local-only, CLAUDE.md).

### 3.5 Crash và gắn lại PTY (X1)

- Sự thật về code: `orrery-core` thoát khi stdin EOF (`apps/core/crates/core-pty/src/server.rs:47-64`, `:98`). App mac là cha của `orrery-core`; app crash thì pipe stdin đóng, `orrery-core` thoát, mọi pane và agent chết. Câu cũ "PTY sống qua crash UI" bỏ.
- Chốt X1: `orrery-core` có chế độ giữ session `CCM_PTY_GRACE` (mặc định 10 phút **[chờ chủ nhân: C10/C22 mâu thuẫn, đã hỏi]**; C10 chọn "không giữ", C22 chọn "giữ terminal", spec giữ nguyên phần giữ session tới khi chốt); host mới gắn lại bằng token + cổng WS trong **`<data>/pty-session.json`** (Y2: do `orrery-core` ghi, `0600`, ghi nguyên tử, chỉ nó ghi / xoá; `instance.json` của `core-instance` không chứa mục PTY); hết hạn không ai gắn thì thoát như cũ và chỉ xoá `pty-session.json`. Phần lõi thuộc SPEC-01 / SPEC-03, spike S8 ở P0 chạy cả mac.
- Mac: khi app chết, `orrery-core` được launchd nhận làm con (reparent), vẫn sống trong thời gian grace. Lần mở sau: `flock` đã được kernel nhả nên `instanceAcquire` thành chủ; `corePrepare` thấy `pty-session.json` còn hạn, `proto` khớp + pid `orrery-core` còn sống thì gắn lại, SwiftTerm nhận replay (ring 256 KB) theo luật reattach của SPEC-03 mục 1.3. Không tự mở lại app.
- **Không gắn chéo kênh** (chủ nhân chốt C23): Preview crash rồi mở bản chính (hoặc ngược lại) trong thời gian giữ session thì bản mở sau không gắn vào `orrery-core` của kênh kia dù `proto` khớp; nó `stop` để đóng hết terminal cũ, xoá `pty-session.json`, rồi khôi phục pane theo `restoreMode` + `--resume` (SPEC-10 mục 3.2). Không cần giao thức PTY chung giữa Preview và bản chính. Test thuần `cross_channel_never_attaches` (chung với SPEC-05).
- Force Quit (Cmd+Option+Esc, `kill -9`) hoặc tắt máy khi app đang mở: C22 chọn coi như crash **[chờ chủ nhân: C10/C22 mâu thuẫn, đã hỏi]**; app không kịp gửi `stop`, `orrery-core` vào `detached`. Nếu chủ nhân chọn "đóng mọi pane ngay": `NSWorkspace.willPowerOffNotification` gọi `pty.stop()` trước khi máy tắt; Force Quit không bắt được, ghi giới hạn.
- Không giữ được: serve nhúng, remote (điện thoại), MCP, bot Telegram chết cùng process; mở lại thì chạy lại.
- Test: E2E `shell-crash-recover` (SPEC-09, `app {op:"crash", where:"ui"|"host-thread"|"ffi"}`, R1B-15): mở lại ngay, prefs có op cuối, file `.ips` mới nhất có trong bug report, pane gắn lại đúng nội dung; chạy được cả khi `ORRERY_E2E_NO_SINGLE=1` vì `pty-session.json` vẫn ghi trong sandbox (SPEC-10 mục 3.3).

## 4. Cửa sổ và scene

| Cửa sổ | Kích thước | Hành vi | Dẫn chứng hiện tại |
|---|---|---|---|
| Main | mặc định 1360x860, min 420x480 | titlebar hệ thống (C9: bỏ `TitleBarStyle::Overlay` + `hidden_title`, `window.rs:114-117`); nhớ bounds + trạng thái zoom; cho full screen | `window.rs:49`, `:136-155` |
| Compact | 440x720, min 320x360 | 1 instance, mở lại thì `orderFront`; đóng = đóng thật | `window.rs:180-193` |
| Settings | mặc định 1040x760, min 560x420, nhớ cỡ ở pref `ccm.settings.size` | **cửa sổ riêng** (`NSWindow` id `settings`), không dùng scene `Settings` của SwiftUI, không dùng sheet | `apps/web/src/features/settings/components/SettingsMenu.vue:51-53` |
| Dialog | 5 cỡ token (SPEC-04 mục 5) | sheet gắn cửa sổ (`beginSheet`) hoặc `.sheet` + `presentationSizing` | SPEC-04 |

Lý do Settings là cửa sổ riêng (Windows cùng mô hình, SPEC-05 mục 5.1, R1A-33): web có 10 trang (`core/lib/uiTypes.ts:13`, X26) với sidebar và cỡ kéo được; scene `Settings` của SwiftUI hợp với tab trên toolbar, khó đặt cỡ mặc định lớn, và M1 đã bỏ SwiftUI `App`. Menu "Settings…" Cmd+, mở cửa sổ này (`lib/shortcuts.ts:31` id `settings`).

Quy tắc:
- **Bounds**: `NSWindow.setFrameAutosaveName` không dùng vì bounds phải chung với bản Tauri qua `shell-appearance.json` (`appearance::Store`, `apps/shell/src/main.rs:150`; lưu ở `window.rs:165-178`). Swift đọc / ghi qua FFI `appearance_bounds()` / `set_appearance_bounds()`. Toạ độ: Tauri lưu pixel vật lý, gốc trên trái (`window.rs:172-173`); AppKit dùng point, gốc dưới trái màn hình chính. Hàm chuyển đổi đặt ở Rust (`host_core::appearance::to_mac_frame(bounds, screens)`) để test được; kiểm `on_screen` như `window.rs:158-163`.
- **Full screen**: main `collectionBehavior` có `.fullScreenPrimary`; compact `.fullScreenAuxiliary`. Phím Ctrl+Cmd+F qua menu View.
- **Tab hệ thống**: tắt (`NSWindow.allowsAutomaticWindowTabbing = false`), vì app tự có tab workspace và chỉ có 1 main window.
- **Zoom UI** (`ccm.zoom`): mức `level`, hệ số `1.2^level` (`apps/shell/src/appearance.rs:74-76`), bước làm tròn + clamp (`appearance.rs:58-63`). Native không có zoom trang web nên nhân hệ số vào token type + spacing + radius ở `ThemeStore.scale` (`Environment(\.uiScale)`); terminal và editor có zoom riêng (`zoomCode`, `apps/web/src/features/shortcuts/lib/shortcuts.ts:43-44`). Webview fallback vẫn nhận `pageZoom` cùng hệ số.
- **Ẩn / hiện**: theo `NSWindow.occlusionState` gọi `vm.set_visible(_)` (SPEC-02 B3) và dừng mọi display link (C15 CPU ẩn < 1%).
- **Nền cửa sổ**: `backgroundColor` theo token `canvas`, đổi theo theme như `set_background_all` (`window.rs:340-345`) để resize không lộ nền trắng.

## 5. Tích hợp hệ thống

### 5.1 Menu bar đầy đủ (C10)

Dựng `NSMenu` từ `MenuSpecDto` (SPEC-04 mục 6.3), không dùng SwiftUI `Commands`. Mỗi `NSMenuItem` có `representedObject = command_id`, action chung `performCommand(_:)` gửi về `CommandRouter` (Swift) rồi tới view đang focus hoặc `ui-api`.

| Menu | Mục (id registry hoặc lệnh hệ thống) |
|---|---|
| Orrery | About, Check for Updates (updater tự viết, mục 9.4), `settings` Cmd+,, Services, Hide, Hide Others, Show All, Quit Cmd+Q (giữ thứ tự `apps/shell/src/mac_menu.rs:39`) |
| File | `wsNew`, `wsSplitRight`, `wsSplitDown`, `wsReopen`, `wsQuickOpen`, `wsRecent`, `wsProjects`, Save, Save All, `wsClose` |
| Edit | Undo, Redo, Cut, Copy, Paste, Select All (`mac_menu.rs:40`), `wsSearch`, `wsTermSearch`, `palette` |
| View | 7 view (monitor, workspace, usage, history, extensions, devices, disk), `sessions`, `sessionsPin`, `monitorMode`, `wsExplorer`, `wsFocusMode`, `zoomApp` vào / ra / reset, `zoomCode`, đổi theme sáng / tối, Enter Full Screen |
| Workspace | `wsZoom`, `wsAttention`, `wsAsked`, `wsMru`, `wsCycle`, `wsMoveTab`, `wsTab` (1 mục gộp Mod+1..9), `wsFocus`, `wsSwap`, `wsGroupAdd`, `wsDropTerm`, `wsNavBack`, `wsNavForward` |
| Code | `wsOutline` (Cmd+F12), `wsUsages` (Shift+F12), `wsBookmark` (F11), `wsNextChange` (F7 / Shift+F7), `wsJumpSource` (F4) (`apps/web/src/features/shortcuts/defaults.ts:32-48`) |
| Agent | `wsPrompts`, `wsNotes`, `wsShareMode`, `wsAccountNext`, Review with Codex (ngoại lệ 9 core principle: chỉ khi chủ nhân bấm) |
| Window | Minimize, Zoom, Compact window, Bring All to Front, danh sách cửa sổ (`NSApp.windowsMenu`) |
| Help | `help`, `hints`, Report bug, Open logs folder, Diagnostics |

- Danh sách trên là đề xuất xếp nhóm; nguồn thật là `CommandDef.menu` (SPEC-04 mục 6.3), test "mọi command có phím tắt có menu" ở Rust. Id lấy từ `bindings.ts:11-36`, `defaults.ts`, `lib/shortcuts.ts:15-50`. Mục của Office 3D / Agent Map (`tabs`, `fit`, `map*`) bỏ theo C1.
- Phím F: `keyEquivalent = String(UnicodeScalar(NSF4FunctionKey)!)` và `keyEquivalentModifierMask` (SPEC-04 mục 6.3).
- Chord không phím bổ trợ (`S`, `H`, `?`, `` ` ``) **không** gắn `keyEquivalent` (sẽ ăn chữ khi gõ); menu chỉ hiện tiêu đề, phím xử lý ở view có focus như web.
- Chord chỉ Control rơi vào vùng terminal (`reservedReason = terminal`) không đặt trong menu; chord ⌃⌥ đặt trong menu, chấp nhận terminal không nhận (SPEC-04 Q5, chờ chủ nhân).
- Trạng thái: `NSMenuDelegate.menuNeedsUpdate` hỏi `menu_state(command_id)` (enabled, checked) ngay trước khi mở; đổi locale hoặc rebind phím thì dựng lại cả `mainMenu` (`menu_spec(locale)`).
- `CommandRouter` thứ tự: (1) sheet / popover đang mở; (2) view focus (`FocusedValue`); (3) workspace; (4) global. Lệnh Edit chuẩn (copy, paste) gửi qua responder chain (`NSApp.sendAction(#selector(NSText.copy(_:)), to: nil, from: nil)`) để TextField, SwiftTerm, WKWebView tự xử lý.

### 5.2 Status item

Chọn **`NSStatusItem`**, không `MenuBarExtra`: cần trái bấm mở cửa sổ, phải bấm mở menu (`show_menu_on_left_click(false)`, `apps/shell/src/tray.rs:154`, `:179-182`), menu dựng lại mỗi lần đổi, tiêu đề số đếm cạnh icon, đổi icon theo 4 trạng thái. `MenuBarExtra` chỉ cho 1 kiểu bấm và ít kiểm soát (các bài thảo luận diễn đàn Apple, tra 09/12/2026).

| Phần | Hành vi | Hiện tại |
|---|---|---|
| Menu | các dòng chờ (max 8, mỗi dòng max 60 ký tự) + separator, Open, Compact, Open at login (check), Logs, Quit | `tray.rs:37-59`, `apps/shell/src/tray_waiting.rs:10-11` |
| Icon | 4 trạng thái `Idle / Running / Needs / Error` theo `resolve(waiting, running, errors)` | `apps/shell/src/tray_state.rs:30-40` |
| Nhịp đổi icon | max 1 lần / giây (`MIN_GAP`) | `tray_state.rs:3`, `tray.rs:77-97` |
| Tiêu đề | số chờ khi > 0 | `tray.rs:108-109` |
| Tooltip | theo `tooltip(tips, waiting, running, errors)` | `tray.rs:104-107` |

- Icon: mac hôm nay dùng PNG variant `Mid` cố định (`apps/shell/src/tray_theme.rs:32-35`). Native: `Idle`, `Running` là template image (hệ thống tự đổi sáng / tối); `Needs`, `Error` dùng ảnh màu để thấy được khi không nhìn kỹ, kèm tiêu đề số (status không chỉ bằng màu). Ảnh vector PDF trong `App/Resources/StatusIcons/`.
- Click dòng chờ: `tray_waiting::open` (focus pane đúng, hỏi workspace max 1,5 s, `tray_waiting.rs:15`, `:122`).
- Cập nhật: Rust `HostUi::tray_refresh()` (chỉ báo "đã đổi") → Swift gọi `tray_state()` (1 DTO) → dựng lại `NSMenu`. `tray_state()` là hàm của `HostCore` theo SPEC-01 mục 4.1 (nguồn duy nhất), Swift gọi qua `host_core::facade::tray_state` (bảng façade mục 2.1), không phải phương thức của trait `HostUi` (R2A-10, sửa câu R1A-31 cũ). Khi menu đang mở thì hoãn tới `menuDidClose`.
- Popup toast từ status item: hiện tại không có (F6). Không làm ở P3. Nếu sau này cần thì dùng `NSPopover` neo vào `statusItem.button` và ghi thành đổi hành vi.

### 5.3 Dock: badge và nảy

- Badge: `NSApp.dockTile.badgeLabel = label(count)` (rỗng khi 0, "9+" khi > 9; `apps/shell/src/badge.rs:29-35`, `:91-94`).
- Badge tăng mà cửa sổ không focus: `NSApp.requestUserAttention(.informationalRequest)` (`badge.rs:79-81`, `:99-101`).
- Toast mới: `.criticalRequest`; focus thì `cancelUserAttentionRequest`, toast `persistent` giữ trong `shown` (`apps/shell/src/attention.rs:21-50`, `:57-64`).

Logic thuần (`Attention`, `should_flash`, `label`) đã là Rust thuần, dời `host-core`; Swift chỉ gọi API.

### 5.4 Notification

`UNUserNotificationCenter` (cần bundle đã ký; xin quyền lần đầu khi có notification đầu tiên, không xin lúc mở app).

| Loại | Nội dung | Nút |
|---|---|---|
| Menu chờ (`menu_toast`) | tiêu đề + câu hỏi đã che bí mật, max 120 ký tự (ngoại lệ 8) | max 3 nút trả lời (`MAX_ANSWERS`, `apps/shell/src/toast.rs:13`) + bấm thân = mở |
| Thông báo khác (`HostUi::notify`) | `Notice { tag, title, body, actions, link, silent }` (SPEC-01 mục 4.1) | theo `actions` |

- Category: mỗi tổ hợp nhãn nút là 1 `UNNotificationCategory` id `menu-<hash>` như `type_id` (`apps/shell/src/mac_note.rs:14-25`); đăng ký lại tập category khi có tổ hợp mới (giữ max 32 gần nhất).
- `identifier` = `tag` để thay / gỡ (`withdraw(tag)` → `removeDeliveredNotifications`). Bấm nút → URL `agent-monitor://menu?k=&p=&s=&i=` (`apps/shell/src/menu_toast.rs:137-147`, `mac_note.rs:31-37`) → cùng đường `links::handle`. Nút trả lời menu là ngoại lệ 6 core principle (chỉ gõ phím khi chủ nhân bấm), giữ nguyên.
- Grace 2 s và "chỉ khi không focus" ở Rust (`menu_toast.rs:355-373`), Swift không tự quyết.
- **Reply bằng chữ** (`UNTextInputNotificationAction`, C6, ngoại lệ #10 của `docs/core-principle.md`, tính năng mới): notification của pane Claude / Codex đang chờ input (câu hỏi mở, pane idle chờ prompt) có action `reply` kiểu `UNTextInputNotificationAction(identifier: "reply", title:, options: [], textInputButtonTitle: "Send", textInputPlaceholder:)`, nhãn qua `L10n.t`; category riêng `input-<hash>` (menu chọn có thể kèm `reply` sau các nút chọn). `MacUi.notify` nhận `reply: Option<ReplySpec>` (`{ pane_key, menu_sig? }`), bật khi Rust gửi.
  - Nhận: `userNotificationCenter(_:didReceive:withCompletionHandler:)` lấy `UNTextInputNotificationResponse.userText`, gọi `core.notifyReply(tag, text)` (FFI async). App đã thoát: macOS mở app rồi giao response sau `applicationDidFinishLaunching`; Swift giữ response tới khi `corePrepare` + `WorkspaceService` sẵn sàng (bước 6, 7 mục 3.1), không gửi trước.
  - Đường gửi: Rust `WorkspaceService` (SPEC-01), cùng đường nút Send của Inbox: ghi chữ vào đúng pane + Enter (submit ngay). Chỉ chạy sau khi chủ nhân gõ và bấm Send trong notification đó, không bao giờ tự gửi. Từ chối khi pane đã đóng / không còn (notification đơn "Pane đã đóng, chưa gửi"); chữ rỗng bỏ qua. Không che bí mật chữ chủ nhân gõ (C6); chữ gõ **không bao giờ** vào `os.Logger`, `shell.log`, bug report.
  - Ràng buộc ký (C18): app ký ad-hoc. `docs/claude-code-integration.md` (mục native notifications) ghi bản ad-hoc `dev.ccm.monitor` không hiện hộp xin quyền và notification bị từ chối (`UNErrorDomain error 1`), dù bản Tauri hôm nay vẫn gọi notification qua `tauri_plugin_notification` (`mac_note.rs:5`). Chưa kiểm `UNUserNotificationCenter` với app native ký ad-hoc: WP-06.8 đo trước trên macOS 15 sạch. Không được thì notification (cả reply) không có trên mac, giữ Dock nảy + badge như hôm nay, Settings ghi rõ "macOS chặn thông báo của bản không ký"; báo chủ nhân.
  - Test: `xcodebuild test AppShellTests` dựng category có `reply` đúng id / nhãn; test Rust `reply_refused_when_pane_gone`, `reply_empty_ignored`, `reply_text_never_logged` (chung SPEC-05); E2E bridge `notification.respond {tag, action:"reply", text}` gửi vào pane giả, kiểm pane nhận chữ + Enter; QA G3 trên máy thật: app chạy và app đã thoát.
- E2E: `CCM_E2E_MENU_TOAST_LOG` ghi file thay notification thật (`menu_toast.rs:300-308`) giữ nguyên ở Rust.

### 5.5 Login item

- Hôm nay: `tauri_plugin_autostart` kiểu `LaunchAgent` với arg `--hidden` (`apps/shell/src/main.rs:188`); tắt ở debug (`tray.rs:20-22`).
- Native: **giữ LaunchAgent plist** (cùng cơ chế bản Tauri), không dùng `SMAppService.mainApp`. Lý do: SPEC-10 mục 3.5 chốt **một** mục login duy nhất cho mọi kênh, trỏ app của kênh đang bật; `SMAppService.mainApp` gắn theo bundle id nên Preview (`dev.ccm.monitor.preview`) và bản chính sẽ thành 2 mục, và một app không gỡ được mục của app kia; `SMAppService` cũng không truyền được `--hidden`. Plist một tên cố định (tên file plist của plugin hiện tại chưa kiểm; WP-06.9 đọc source `tauri-plugin-autostart` / `auto-launch` để dùng lại đúng tên, nhờ vậy cài đè không sinh mục thứ 2), `ProgramArguments = [<đường dẫn app của kênh>/Contents/MacOS/<exe>, --hidden]`. Settings hiện "Đang trỏ tới Orrery Preview" khi plist trỏ kênh kia (chủ nhân chốt C28: bật ở Preview thì mục trỏ sang Preview, cài 5.0 thì trỏ lại bản chính, SPEC-10 mục 3.5). macOS 13+ hiện thông báo "Background item added" khi ghi plist (giống hôm nay). Logic đọc / ghi plist ở `host-core::autostart` (Rust, SPEC-10 mục 3.5), Swift gọi qua façade.
- `HostUi::login_item(set)` trả `None` ở Debug giống hôm nay.

### 5.6 Deep link

- `CFBundleURLTypes` scheme `agent-monitor` (mục 1.3). Swift nhận URL, gọi `core.handleLink(raw)`; parse + kiểm (preset hợp lệ, cwd tuyệt đối, không ký tự điều khiển, không UNC, resume là session id) ở Rust `links::parse` (`apps/shell/src/links.rs:71-104`), hàng đợi `LinkGate` max 10 (`links.rs:18`, `:173-183`).
- Kênh Preview và bản chính cùng scheme (SPEC-10 mục 3.4): khi cả 2 chưa chạy, LaunchServices chọn 1 app để mở link; app được mở `instanceAcquire` thấy bản kia đang chạy thì `link` qua ctl rồi thoát, nên bản nào được mở cũng đúng. Thêm (R1A-32): mỗi lần chạy, **bản chính** đặt mình làm handler mặc định của `agent-monitor` bằng `NSWorkspace.setDefaultApplication(at:toOpenURLsWithScheme:)` (macOS 12+, có hỏi user hay không với scheme riêng: chưa kiểm, WP-06.5 thử); Preview chỉ đặt khi chưa có handler nào. Rủi ro R6.

### 5.7 Kéo thả file, clipboard ảnh

- Kéo thả: vùng nhận dùng `.dropDestination(for: URL.self)` (SwiftUI) hoặc `registerForDraggedTypes([.fileURL])` (view AppKit), chỉ URL file, max 200 (`MAX_FILES`, `apps/shell/src/drop_paths.rs:5`). Hôm nay Tauri phải đọc lại pasteboard kéo để lấy path vì webview chỉ có tên (`drop_paths.rs:113-133`); native có path trực tiếp nên bỏ bước ghép tên (`match_names`, `drop_paths.rs:92`). Webview fallback vẫn cần cơ chế cũ (phụ thuộc SPEC-07).
- Clipboard ảnh: `HostUi::clipboard_image_png()` cài bằng `NSPasteboard.general.readObjects(forClasses: [NSImage.self])` → PNG (`NSBitmapImageRep.representation(using: .png)`); text dùng `string(forType: .string)`. Hôm nay đi qua `arboard` (`apps/shell/src/ccm.rs:260-267`); SPEC-01 cho phép mac dùng `NSPasteboard`.
- Dán ảnh vào ô prompt (Textarea `NSTextView`, SPEC-04 mục 5): override `paste(_:)`, ảnh lưu tạm qua `ui-api` attachments.

### 5.8 Chuyển vào Applications

Giữ hành vi `apps/shell/src/mac_move.rs:35-73`: chỉ bản đóng gói, ngoài `/Applications` và `~/Applications`, hỏi 1 lần (file đánh dấu `move-to-applications-asked`, `mac_move.rs:5`), bản cũ ở `/Applications` đưa vào Thùng rác, `ditto` sang, bỏ bản gốc nếu không phải dmg / AppTranslocation (`mac_move.rs:24-27`), mở bản mới sau 1 s. Logic dời `host_core::mac_move::offer(&core)` dùng `HostUi::confirm`; Swift chỉ gọi khi cửa sổ đã hiện. Kênh Preview: đích là `Orrery Preview.app` (lấy tên bundle, `target_of` đã theo `file_name`, `mac_move.rs:20-22`).

### 5.9 Power, sleep / resume

- Giữ nguyên: keep-awake theo số agent / job bận và poll pin 30 s (`apps/shell/src/power.rs:30-64`), chạy trong `host-core`, không cần Swift.
- **Không** tự gắn lại terminal và không resync chủ động sau sleep / wake (chủ nhân chốt C7): không đăng ký `NSWorkspace.willSleepNotification` / `didWakeNotification` cho PTY; hành vi kết nối sau wake **giữ nguyên bản Tauri** hôm nay. QA G3: sleep 2 phút rồi wake, app không crash, terminal và Monitor giống bản Tauri 4.1 trên cùng máy.

## 6. Kiến trúc view

### 6.1 Root và router strangler

```swift
struct RootView: View {
    @Environment(Router.self) private var router

    var body: some View {
        ShellFrame {
            if router.isNative(router.route) {
                RouteTable.view(for: router.route)
            } else {
                WebFallbackView(route: router.route)
            }
        }
    }
}
```

- `Route` là enum `Hashable, Sendable` (7 view: monitor, workspace, usage, history, extensions, devices, disk; cộng `settings(page:)`); `Router` là `@MainActor @Observable` giữ `route` và tập `native`.
- `Router.native` đọc từ Rust (`route_table()`), danh sách route đã port; mỗi WP port bật 1 khoá. Webview fallback (`WebFallbackView`) là `NSViewRepresentable` bọc **instance Vue fallback duy nhất** (X5, SPEC-07 mục 4.1): không bao giờ có 2 `WKWebView` chạy app Vue cùng lúc; đổi route web thì đổi view bên trong instance qua bridge, không tạo webview mới.
- Cấu hình màn từng phase theo bảng SPEC-07 mục 4.8: P3 toàn bộ là webview `embed=app` (kể cả rail, chrome web); P4 dựng `ShellFrame` native cùng Monitor, cùng instance chạy `embed=app&chrome=none` (vẫn `App.vue` đầy đủ, chạy mọi dịch vụ nền chưa native, workspace web luôn mount khi đổi route; Y3, Y4); từ P5, khi mọi dịch vụ nhóm A + B của SPEC-01 mục 13 đã native, instance chuyển `embed=root` và chỉ vẽ các vùng pane / view / dialog chưa port (mask theo hợp rect, SPEC-07 S5.13).
- Pane trong workspace cũng theo strangler: `PaneHost` chọn native view hay vùng của instance fallback theo loại pane (terminal native từ P5). Browser pane là webview riêng duy nhất giữ lâu dài, không chạy app Vue (SPEC-07 W12); Layout / Flutter preview và Disk treemap / sunburst vẽ native (C3, C9, SPEC-08b), không còn `widgets.html`.
- Không dùng `NavigationStack` cho view chính (desktop, không có push/pop). Dialog / sheet dùng `item:` binding với enum `Identifiable` (quy ước iOS).

### 6.2 Mapping widget nền (SPEC-04 mục 5) sang SwiftUI / AppKit

| Widget | Cài trên mac | Lý do |
|---|---|---|
| Button, Chip, Badge, Segmented, Tooltip có phím, Banner, Empty, PaneHeader, GroupFrame, Stepper | SwiftUI tự viết (`ButtonStyle`, view) | cần token Mist, không có ở control hệ thống |
| Input, SearchInput | `TextField` + style | IME hệ thống |
| Textarea prompt | `NSTextView` qua `NSViewRepresentable` | dán ảnh, history, IME, tự cao |
| Select đơn giản / Combobox | `Picker(.menu)` / popover + list tự viết | SPEC-04 |
| Switch, Checkbox, Radio, Slider, Accordion | control SwiftUI hệ thống | a11y sẵn |
| Menu, ContextMenu | `.contextMenu` / `NSMenu` (khi cần hiện phím tắt) | SPEC-04 |
| Dialog, Sheet | `beginSheet` / `.sheet` + `presentationSizing` | trap focus của hệ thống |
| Popover | `.popover` | |
| Toast (trong app) | overlay tự viết, max 3 | `AccessibilityNotification.Announcement` |
| ListRow trong list nhỏ (< 2 000 hàng: monitor, rail, inbox) | `LazyVStack` + id ổn định | đủ nhanh, giữ SwiftUI |
| List / table lớn (git log, explorer > 2 000, disk, run log, history) | `NSTableView` (view-based, cell tái dùng) qua `NSViewRepresentable`; `NSOutlineView` cho tree | R0 mục 7: SwiftUI `List` chậm khi > 10k dòng; ngưỡng 2 000 là đề xuất, đo ở WP-06.12 |
| Splitter | `NSSplitView` cho split cố định; canvas workspace tự viết (layout từ `core-vm::workspace`) | min / max từng pane, kéo thả pane |
| Chart, QR, ImageCompare, sao Galaxy | `Canvas` với hình học từ `core-vm` | không dùng Swift Charts (SPEC-04) |
| Markdown | `AttributedString` + block view từ AST `core-vm::markdown` | |
| Terminal | SwiftTerm `TerminalView` (SPEC-03 mục 4) | C7 |
| Code editor | kết quả S7 (mục 7.3) | C8 |
| Webview | `WKWebView` (SPEC-07) | |

Mọi widget nhận chuỗi đã dịch từ `L10n.t` (Rust) và token từ `Environment(\.tokens)`; không literal chuỗi UI trong Swift (`scripts/lint-ui-strings.mjs` quét `apps/mac/Sources`, SPEC-04 mục 4.4).

### 6.3 Focus, phím tắt, Full Keyboard Access

- Phím toàn cục: `NSEvent.addLocalMonitorForEvents(matching: .keyDown)` gọi `shortcut_match(KeyEventDto { key_code, modifiers, chars })` (Rust map `kVK_*` sang `Code` vật lý, SPEC-04 mục 6.2). Trả command id thì chạy `CommandRouter`, nuốt event; không thì trả event cho responder chain. Menu `performKeyEquivalent` chạy trước monitor nên chord có trong menu luôn qua menu (1 đường).
- Terminal có focus: chord `terminal`-reserved không bao giờ bị chặn (SPEC-03 mục 4.2, policy `term-core::keys`).
- KeyCapture đang ghi: monitor trả event cho widget, không match (SPEC-04 mục 6.4).
- Focus: `@FocusState` + `.focusSection()` cho vùng (rail, canvas, pane); roving trong list / tab / toolbar theo `core-vm::focus::wrap_index`. Sheet hệ thống tự trap Tab.
- Full Keyboard Access: control tự vẽ dùng `.focusable(true, interactions: .activate)` để vào vòng Tab ngay cả khi "Keyboard navigation" của hệ thống tắt (SPEC-04 R-focus, chưa kiểm). Kiểm ở WP-06.13: tắt cài đặt hệ thống, Tab phải đi qua mọi control của 1 dialog mẫu.
- Focus ring: token `focus` 2 px, chỉ khi focus bằng bàn phím.

### 6.4 VoiceOver (C11: đủ dùng)

| Phần | Yêu cầu |
|---|---|
| Control SwiftUI hệ thống | nhãn từ `L10n`; icon-only bắt buộc `.accessibilityLabel` |
| Card / row monitor | `.accessibilityElement(children: .combine)`, nhãn = tên session + trạng thái bằng chữ + số chờ; action phụ qua `.accessibilityActions` |
| `Canvas` (chart, QR, sao) | chart có bảng chữ thay thế; QR có chuỗi ghép nối; sao `.accessibilityHidden(true)` |
| NSTableView / NSOutlineView | `accessibilityLabel` mỗi cell, role row / outline có sẵn |
| Terminal | mức của SwiftTerm (chưa kiểm); pane header đọc được tên + trạng thái |
| Toast, kết quả copy, đổi trạng thái chờ | `AccessibilityNotification.Announcement(text).post()` |
| `accessibilityIdentifier` | = test id E2E theo SPEC-09 mục 4.3 (`<feature>.<phần-tử>[.<khoá>]`, ví dụ `monitor.card.<sessionId>`) để E2E bridge + XCUITest dùng chung |

Kiểm: `XCUIApplication.performAccessibilityAudit()` (Xcode 15+) chạy trên mỗi màn đã port; QA tay VoiceOver theo checklist G4 đến G11.

## 7. Spike P0 phần mac

Mỗi spike là project riêng, tự đủ (X8), dùng XcodeGen + `mac-core.mjs` bản rút gọn; tên thư mục theo bảng chuẩn (R3-10): `spikes/native/s2-term-mac/` (chủ SPEC-03 WP-03.S2), `s5-webview/mac/` (chủ SPEC-07 WP-07.0), `s6-uniffi-mac/`, `s7-editor-mac/`, `s8-pty-keep/` (chủ SPEC-01 WP-01.S8). Kết quả ghi `REPORT.md` trong đúng thư mục đó, kèm số đo + bản thư viện.

### 7.1 S2 Terminal macOS (SwiftTerm + FFI)

Chủ spike S2 là SPEC-03 WP-03.S2 (Z3); spike tự đủ, không phụ thuộc WP nào của P2 / P3 (X8). Kịch bản và số đạt theo SPEC-03 mục 6 S2 (6 mục). Thêm 3 mục phần mac, WP-03.S2 chạy trong `spikes/native/s2-term-mac/`: (7) gõ phím đo từ `keyDown` tới frame có chữ (Instruments, `os_signpost`) khi 5 pane khác stream, p95 < 16 ms; (8) 6 pane, 8 giờ, scrollback đầy: RAM mỗi pane ≤ 20 MiB (X7; SPEC-03 mục 4.6 hạ theo), không rò `PaneHub`; (9) pane ẩn 10 phút: CPU process < 1% một nhân.

### 7.2 S6 UniFFI stream 2 000 event/s

| # | Kịch bản | Đạt |
|---|---|---|
| 1 | Rust giả lập `core-vm` phát delta cho 300 hàng terminal + 50 agent, 200 event/s, Rust gộp frame 16 ms | CPU cả process < 5% một nhân (máy chủ nhân); không frame > 33 ms |
| 2 | Như 1 ở 2 000 event/s (vào chế độ tải nặng, flush 300 ms) | không treo, không frame > 50 ms; RAM ổn định sau 10 phút |
| 3 | Cửa sổ ẩn | 1 frame / giây; CPU < 1% |
| 4 | Đo chi phí 1 `FrameDto` 100 hàng qua UniFFI (lift + Swift apply) | < 1 ms p95; ghi byte / giây qua FFI |
| 5 | Callback từ thread Rust → `AsyncStream` → MainActor | thứ tự giữ nguyên 100%; huỷ `Task` không rò |
| 6 | Huỷ async UniFFI giữa chừng (hàm Rust ngủ 2 s) | future Rust bị drop trong < 50 ms |
| 7 | Build Swift 6 strict với bindings 0.33 theo mục 2.6 | 0 cảnh báo ở target ngoài `OrreryFFI` |

Hỏng mục 1: đổi sang Swift kéo (`vm.read_rows(since_rev)`) theo display link thay vì Rust đẩy, đo lại.

### 7.3 S7 Editor macOS (C8)

Chủ nhân chốt **tự viết editor trên TextKit 2** (ANSWERS-R3 C9: "làm native hết, macOS dùng Swift để code"): bỏ STTextView (không mua license, không dùng GPLv3), không dùng CodeEditTextView. S7 chỉ đo **TextKit 2 tự viết** (`NSTextView` + `NSTextLayoutManager`, highlight theo viewport, code Swift trong `Sources/FeatureEditor`); CodeEditTextView / CodeEditSourceEditor (MIT, chưa kiểm lại) chỉ đọc để học cách làm.

| # | Kịch bản (TextKit 2) | Đạt |
|---|---|---|
| 1 | Mở file TS 20 000 dòng | < 300 ms tới chữ hiện, highlight tree-sitter vùng nhìn thấy < 100 ms sau đó |
| 2 | Gõ giữa file, highlight lại tăng dần | p95 < 16 ms |
| 3 | Cuộn nhanh cả file | không frame > 33 ms |
| 4 | Gõ Telex / VNI (S3 mục 3) | không mất / lặp ký tự |
| 5 | Undo / redo 500 bước, tìm / thay regex, nhiều con trỏ (nếu web đang có, chưa kiểm) | đúng |
| 6 | Gutter: số dòng, marker diff, bookmark (F11) | vẽ đúng sau gõ / cuộn |
| 7 | RAM khi mở 10 file 5 000 dòng | ghi số; so ngân sách mục 7.5 |

Kết quả: bảng số + danh sách phần TextKit 2 thiếu phải tự làm (gutter, nhiều con trỏ, tìm / thay) và ước lượng công cho SPEC-08a P6; kịch bản không đạt thì ghi cách sửa trong TextKit 2, không đổi sang thư viện ngoài. Highlight dùng crate mới `core-syntax` (tree-sitter trong Rust, X19, SPEC-00) trả span màu để Windows và mac dùng chung grammar; buffer / undo / tìm-thay / outline dùng chung càng nhiều càng tốt ở Rust để 2 editor không lệch hành vi như 2 terminal (R1A-17, phần chi tiết ở SPEC-08a P6).

### 7.4 S5 phần mac (WKWebView trong SwiftUI)

Chủ spike S5 là SPEC-07 WP-07.0 (Z3), chạy trong `spikes/native/s5-webview/mac/`, kết quả ở `spikes/native/s5-webview/REPORT.md`. Đạt khi: (1) `WKWebView` trong `NSViewRepresentable` trong canvas workspace, kéo splitter liên tục không nháy trắng, 60 fps; (2) overlay SwiftUI (menu, dialog, toast) vẽ đè đúng lên vùng webview (AppKit ghép layer, khác HWND trên Windows; chưa kiểm); (3) ẩn / hiện pane webview 100 lần không rò process WebContent, RAM về lại ±10 MB; (4) focus bàn phím chuyển qua lại native và webview đúng (Tab, Cmd+K); (5) webview embed toàn trang (P3) mở < 1 s sau khi core sẵn sàng; (6) 1 instance fallback vẽ nhiều vùng pane (SPEC-07 S5.13): mask layer theo hợp các rect pane web, chuột ngoài vùng rơi xuống view native bên dưới.

### 7.5 Ngân sách RAM / CPU UI mac (C15)

Định nghĩa đo (A, A1, B) **và bảng chia ngân sách theo nhóm** đều ở SPEC-09 mục 6.1, 6.6, nguồn duy nhất (X7, R2A-17); mục này không giữ bảng chia riêng. Tóm tắt phần mac: **A** = `phys_footprint` của process app (Rust host + Swift UI chung process); **B** = tổng footprint mọi process WebContent / Networking do app tạo, đo riêng khi có webview đang mở (1 instance fallback ≤ 150 MB theo SPEC-07 S5.10); không tính `orrery-core` và CLI agent. Ngưỡng đã chốt (C11): A (host + UI) ≤ 350 MB; A1 (phần UI) đề xuất ≤ 250 MB theo SPEC-09. Ràng buộc kỹ thuật riêng mac: terminal ≤ 20 MiB / pane khi đầy scrollback (X7, SPEC-03 mục 4.6), cộng vào bảng SPEC-09 6.6. Số "host nhàn": đo P0 trên 4.1.x, đo lại G1 trên 4.2. `phys_footprint` (mac) và private bytes (Windows) khác bản chất (bộ nhớ nén, file-backed): báo cáo ghi rõ, G5 thêm 1 phép đo tham chiếu `vmmap --summary` (R1B-29). Soak G5 / G12 chạy 2 lượt theo SPEC-09 (Y9): cấu hình `QA` (bridge) chấm độ trễ gõ, nội dung pane, A1; bản release đã ký chấm A.

CPU khi ẩn < 1% một nhân: 0 display link, frame VM 1 / giây, status item ≤ 1 / giây, không timer Swift.

## 8. E2E bridge mac và test UI

### 8.1 E2E bridge

SPEC-09 mục 4 là nguồn duy nhất cho giao thức, lệnh, mã lỗi, test id, bảo mật (R1A-10, R1B-26). Mục này chỉ ghi phần mac.

- Chỉ biên dịch trong cấu hình `QA` và `Debug` (cờ `ORRERY_E2E`; SPEC-09 gọi là cấu hình E2E, cùng nghĩa), bật khi có `ORRERY_E2E_PORT` + `ORRERY_E2E_TOKEN` (SPEC-00 mục 8). Truyền tải: WebSocket `ws://127.0.0.1:<port>/e2e`, subprotocol `orrery.e2e.<token>`, mỗi frame text 1 JSON `{id, cmd, args}`, type ở crate `e2e-proto`.
- Server: crate Rust dùng chung `apps/core/crates/e2e-host` (cargo feature `e2e`, **không** nằm trong `host-core`, không viết lại bằng `Network.framework`): bind loopback, kiểm token, sandbox, một client. Swift chỉ là adapter `Sources/E2EBridge/`: cài protocol `E2eUiCallback` (FFI) để thao tác UI trên `@MainActor`. `ffi-swift` chỉ export cầu `e2e-host` khi feature `e2e`; `compile_error!` nếu `e2e` bật cùng `ORRERY_CHANNEL` preview / stable; `check-no-bridge.mjs` quét `orrery.e2e` trong bundle release.
- Không lấy focus của chủ nhân (X16): cấu hình QA không gọi `NSApp.activate`; `key {os:true}` (CGEvent thật) chỉ khi runner có `--os-input` trong phiên riêng, chạy theo lịch đêm khi máy bật mà không ai dùng (ANSWERS-R3 C20, SPEC-09).
- CDP giả hiện tại (`apps/shell/src/e2e_cdp.rs`, khởi động ở `apps/shell/src/main.rs:226`) **dời** sang app native cho G3 (chạy lại bộ CDP cũ trên WKWebView embed, WP-06.14), rồi bỏ khi bộ E2E bridge thay hết (R2A-26). Runner Node chung `apps/e2e-native` thay `apps/shell/e2e/*.cjs` (131 file).

Cách cài các lệnh chung trên mac:

| Lệnh (SPEC-09) | Cài trên mac |
|---|---|
| `tree` / `find` | duyệt cây accessibility của cửa sổ mình (`NSAccessibilityElement`, `accessibilityChildren()`, `accessibilityIdentifier()`), trả `NodeInfo` (`id, role, label, value, bounds, enabled, focused, visible`) |
| `click` | `accessibilityPerformPress()`; không có thì tạo `NSEvent` chuột tại tâm frame rồi `NSApp.sendEvent` |
| `type` / `key` | `type` chèn như IME commit (`insertText`); `key` tạo `NSEvent.keyEvent(with:...)` gửi `window.sendEvent` |
| `ime.replay` | gọi `setMarkedText` / `insertText` theo kịch bản Telex trên `NSTextInputClient` của node (R1B-16) |
| `text` | `accessibilityValue` / nhãn; terminal dùng `terminal.text` (model `term-core`) |
| `screenshot` | ghi PNG vào `ORRERY_E2E_OUT`, trả `{path, w, h}`: `contentView.bitmapImageRepForCachingDisplay` + `cacheDisplay`; vùng `WKWebView` chụp bằng `takeSnapshot` rồi ghép (chưa kiểm cache display có chụp layer Metal của SwiftTerm không; nếu không thì `TerminalView` tự render ảnh) |
| `metrics` | `rssPrivate` = `phys_footprint` theo SPEC-09 mục 6.1, CPU, frames, threads |
| `app {op:"crash", where}` | `ui` (Swift `fatalError` trên main), `host-thread` (panic Rust trên host-rt), `ffi` (panic trong lời gọi FFI) |

Lệnh R1A-10 đề nghị thêm vào bảng chung SPEC-09 (Windows trả `unsupported` khi không có): `menu {path}` (duyệt `NSApp.mainMenu`, `performActionForItem`), `status-item` (đọc tiêu đề, menu, bấm mục), `notify-log` (đọc log `CCM_E2E_MENU_TOAST_LOG` của Rust), `answer` (trả lời trước dialog `confirm` như `CCM_E2E_*` hiện có, SPEC-01 mục 4.2), `vm {slice}`.

### 8.2 XCUITest và swift-snapshot-testing

| Công cụ | Dùng ở | Không dùng ở |
|---|---|---|
| XCTest (L3) | `OrreryBridgeTests`: `MonitorStore.apply` với frame giả (lệch rev, full, xoá), `ApiGateway` gom request + map lỗi, `PaneHub` đa thread; `Feature<X>Tests` cho ViewModel | logic đã có ở Rust (không viết lại test reducer) |
| swift-snapshot-testing (L4) | `OrreryUITests`: mỗi widget Kit × mọi id trong danh sách theme SPEC-04 (22 thực + 4 alias, X26) × sáng / tối × 2 mức zoom; mỗi màn port xong 3 trạng thái (rỗng, bình thường, lỗi), render `NSHostingView` cỡ cố định; ngưỡng lệch 0,5% (SPEC-03 mục 5.2). Ảnh gốc là snapshot native chủ nhân duyệt lần đầu, không so pixel với web (X13) | terminal grid parity (dùng dump buffer, SPEC-03) |
| XCUITest | smoke ít: mở app, menu đủ mục, Settings mở đúng cỡ, `performAccessibilityAudit()` mỗi màn | luồng nghiệp vụ (đi qua E2E bridge để chung script với Windows) |
| E2E bridge (L5) | mọi luồng user, đo hiệu năng (L6) | |

Theo C16 tất cả chạy trên máy (`npm run qa` gọi `xcodebuild test` khi file Swift đổi); CI chỉ build.

## 9. Đóng gói và phát hành

Chủ nhân chốt **không đăng ký Apple Developer** (ANSWERS-R3 C18): giữ ký ad-hoc, không notarize, không hardened runtime, **không dùng Sparkle 2** (Sparkle cần Developer ID); giữ updater tự viết hiện tại (`apps/shell/src/update_host.rs`, `ditto` + xoá quarantine) port sang native.

### 9.1 Nội dung bundle

- `Contents/MacOS/`: `Orrery`, `orrery-core`, `orrery-bridge` (theo arch của dmg; gộp universal chỉ sau khi hết bản 4.x, SPEC-10 mục 5.3; ký ad-hoc).
- Không có `Sparkle.framework`.
- `Contents/Resources/`: `Fonts/*.ttf` (~20 họ OFL, C5, SPEC-04 mục 2); `web/` cho fallback tới P12 (`tauri.release.json:14`); `layout-daemon/ccm-project-model.gradle` (`:15`); `apk/orrery-remote.apk` + `version.txt` (`:16-17`, `stageApk` ở `dist-tauri.mjs:105-126`); `StatusIcons/*.pdf`.

`HostUi::resource(rel)` trả `Bundle.main.resourceURL` + `rel`; `CCM_CORE_BIN` mặc định `Bundle.main.executableURL` cùng thư mục.

### 9.2 Script `scripts/dist-native.mjs` nhánh mac (tên theo SPEC-10 WP-10.7; thay phần mac của `dist-tauri.mjs`)

| Bước | Việc |
|---|---|
| 1 | Giữ `daemonKit()` + `stageApk()` của `dist-tauri.mjs` (export sẵn, `:56-63`, `:105`); build web dist khi còn fallback |
| 2 | `node scripts/mac-core.mjs --release --arch <arm64\|x86_64>` (mỗi arch 1 lượt) |
| 3 | `xcodegen generate` trong `apps/mac`; `xcodebuild -scheme Orrery\|OrreryPreview -configuration Release -arch <arch> archive -archivePath ...` |
| 4 | Ký ad-hoc như bản Tauri (`signingIdentity: "-"`): `codesign --force --sign -` từ trong ra ngoài: `orrery-core`, `orrery-bridge`, rồi app. Không `--options runtime`, không `--deep`, không notarize (C18) |
| 5 | `hdiutil create` dmg (cửa sổ 540x380 như `tauri.release.json:38-40`, có link `/Applications`); kèm file `Mở lần đầu.txt` (hướng dẫn mục 9.3) |
| 6 | Ký gói update: chữ ký Ed25519 của dmg bằng khoá updater của kênh (cùng định dạng khoá cargo-packager-updater của Windows, SPEC-10 mục 5.2), cộng SHA-256 |
| 7 | Ghi mục `darwin-aarch64` / `darwin-x86_64` (`url`, `signature`, `sha256`, `minOs`) vào `latest.json` của kênh; `feed.yml` đẩy lên release `feed-*` sau bước kiểm băm (SPEC-10 mục 5.4) |
| 8 | Đầu ra `apps/mac/release/Orrery_<ver>_<arch>.dmg` và `Orrery_Preview_<ver>_<arch>.dmg` (mẫu SPEC-10 bảng 2.1), giữ 2 file theo arch như `artifactName` (`dist-tauri.mjs:25-27`) vì updater 4.2 chọn theo arch (`pick.rs:15`, R1B-12). Tên `_` cố ý không khớp regex lỏng của 4.0 / 4.1; release `v5.x` đính kèm asset cầu `Orrery-4.2.N-<arch>.dmg` để 4.0 / 4.1 đi qua 4.2 trước (SPEC-10 mục 5.6, X11). `release-assets-check.mjs` chạy `pick_asset` của tag `v4.0.0` và HEAD trên danh sách asset trước khi publish, không bao giờ ra tên có `Preview` |

Bí mật (khoá updater Ed25519 theo kênh + mật khẩu) chỉ ở Keychain máy build / GitHub secret, không vào repo / log. Tên file dmg phải qua `update_host::update_name_ok` (`apps/shell/src/update_host.rs:74-81`, mac cần tiền tố `orrery-` và đuôi `.dmg`) của bản 4.x; đường nhảy 4.x lên native bắt buộc đi qua 4.2 (SPEC-10 mục 5.6, X11).

### 9.3 Ký ad-hoc, Gatekeeper, Keychain, sandbox

- **Không sandbox**: app spawn `orrery-core` (PTY, shell của user), chạy `adb`, `git`, đọc / ghi file dự án tuỳ ý, đọc `~/.claude`, `~/.codex`, ghi `~/Library/Application Support/ccm`, mở cổng loopback và LAN. Sandbox chặn gần hết. Hôm nay bản Tauri cũng không sandbox (không có entitlements, `tauri.release.json:34-41`).
- **Không hardened runtime** (giữ như `tauri.release.json`, `hardenedRuntime: false`): không notarize nên không bắt buộc, tránh lỗi library validation với binary ký ad-hoc.
- **Gatekeeper lần mở đầu** (dmg tải bằng trình duyệt mang quarantine): macOS báo không kiểm được nhà phát triển. Hướng dẫn trong `Mở lần đầu.txt`, README, release notes: (1) kéo app vào Applications; (2) chuột phải vào app, chọn Open, rồi Open; (3) trên macOS 15 trở lên nếu không có nút Open: System Settings > Privacy & Security > "Open Anyway" ở dòng Orrery; (4) báo "bị hỏng" thì chạy `xattr -dr com.apple.quarantine "/Applications/Orrery.app"`. Chỉ cần ở lần cài tay đầu; updater tự xoá quarantine (mục 9.4). Test G3 / G5: VM macOS 15 sạch, tải dmg bằng Safari, làm theo hướng dẫn, chụp ảnh từng hộp thoại cho tài liệu.
- **Keychain hỏi lại** (rủi ro R5): chữ ký ad-hoc gắn designated requirement với cdhash, nên mỗi bản build mới (update, Preview khác bundle id) là "app khác" với ACL của mục Keychain `Orrery` (`safe-storage-key`). Lần đầu mỗi bản mới, macOS hỏi mật khẩu đăng nhập để cho đọc; chủ nhân chọn "Always Allow". Yêu cầu: vault đã sửa (SPEC-01 WP-01.V, X12) để từ chối / lỗi đọc **không** sinh khoá mới; app hiện "Chưa đọc được kho bí mật, bấm Thử lại" thay vì mất secret. Hướng dẫn trong release notes mỗi bản: hộp hỏi Keychain sau update là bình thường, chọn "Always Allow". Test máy thật (SPEC-10 WP-10.4): cài bản N, lưu secret, update sang bản N+1 (cdhash khác), kiểm (a) có hộp hỏi, "Always Allow" thì đọc đúng; (b) "Deny" thì báo lỗi, không tạo khoá mới, mở lại + "Always Allow" thì secret còn nguyên; (c) Preview ↔ bản chính cùng kết quả.

### 9.4 Updater tự viết, 2 kênh

- Port `apps/shell/src/update_host.rs:52-69` + `core-desk/src/update/*` sang native: logic (kiểm feed, chọn asset theo arch, kiểm SHA-256 và chữ ký Ed25519, so version có `-preview.N` theo WP-10.3) ở Rust `host-core::update` dùng chung Windows; Swift chỉ vẽ UI và gọi FFI. Cài đặt mac giữ đúng cách hôm nay: tải dmg vào thư mục tạm, `hdiutil attach -nobrowse`, `ditto` app sang `<Applications>/.ccm-new`, `xattr -dr com.apple.quarantine` trên bản mới, `hdiutil detach`, gọi `core.confirmQuit()`, thay `Orrery.app` (hoặc `Orrery Preview.app`) bằng bản mới, `open` bản mới.
- Bản chính: tên Orrery, feed `feed-stable/latest.json` trên GitHub Releases, kiểm tự động mỗi 24 giờ (user tắt được ở Settings, Update). Preview: tên Orrery Preview, feed `feed-preview/latest.json`, mỗi 6 giờ, chỉ tới G5 (C13; SPEC-10 mục 5.4, 5.7).
- Bundle id `dev.ccm.monitor` (bản chính) và `dev.ccm.monitor.preview` (Preview, chủ nhân chốt C14); **2 cặp khoá updater** riêng theo kênh (SPEC-10 mục 5.2), lộ khoá Preview không ảnh hưởng bản chính. Preview không tự `ditto` đè bản chính; đường chuyển theo SPEC-10 mục 5.7.
- Đồng bộ với UI hiện có (`update.*` trong shim, `update_host.rs:269` `update.env`): `ui-api::update` giữ hợp đồng `kind` / `assetKind` / `canDownload`; `CCM_UPDATE_FEED` vẫn ép endpoint cho test.
- Test: Rust `update_verify_rejects_bad_signature`, `update_verify_rejects_sha_mismatch`, `pick_asset_mac_arch` (đường thuần); E2E `CCM_UPDATE_FEED` trỏ feed giả cục bộ, cài bản N+1 trên máy thật ở G3, app mở lại đúng bản, quarantine đã xoá (`xattr -l` không còn `com.apple.quarantine`).
- Thay bản chính bằng native ở G5: user 4.x lên 5.0 qua updater cũ và điểm dừng 4.2 (SPEC-10 mục 5.6); updater native nhận từ 5.0 trở đi.

## 10. Gói việc, rủi ro, câu hỏi mở

### 10.1 Gói việc WP-06.x

Cỡ: S ≤ 2 ngày, M 3 đến 6 ngày, L > 6 ngày. Mọi WP: không comment trong code (rule chủ nhân; giao subagent phải ghi rule này trong prompt), file Swift ≤ 400 dòng, model / store ≤ 300 dòng (mục 1.2), cập nhật `.code_index/`, không build bản phát hành (Preview / stable, ký) để verify. Đường dẫn trong cột file chạm tính từ `apps/mac/` (cây mục 1.2).

Cột chuẩn (RESOLUTIONS-R3 Z4): `phase` theo PLAN mục 4; `máy`: `win` = máy Windows, `mac` = máy Mac, `any` = máy nào cũng được; toàn bộ WP-06.x chạy trên máy Mac. Cột `xong khi` tách 2 dòng (Z2): **Agent tự kiểm** là lệnh agent tự chạy và đọc kết quả, chỉ chạy đúng lệnh ghi trong ô; **Cổng kiểm** là E2E, app mở được, QA tay, đo, chạy khi đóng cổng theo SPEC-09. Ký hiệu trong ô: `xcodebuild test <Target>` = trong `apps/mac` chạy `xcodegen generate` rồi `xcodebuild test -scheme Orrery -configuration Debug -destination 'platform=macOS' -only-testing:<Target>`; `arch` = `node scripts/mac-arch-check.mjs`. Agent được tự chạy `xcodebuild` (build Debug / QA, test) và E2E nhóm của WP mình trong giới hạn 90% CPU / RAM (ANSWERS-R3 C31, riêng dự án này); không build phát hành. Ô `phụ thuộc` chỉ chứa id WP hoặc cổng `G<n>`. Câu `editor`, `bundle`, `apple`, `sleep`, `loginItem` đã chốt (C9, C14, C18, C7, C28); chỉ phần giữ session mục 3.5 còn chờ C10 / C22.

| id | phase | máy | tên | file chạm | bước | test | xong khi (agent / cổng) | phụ thuộc | size |
|---|---|---|---|---|---|---|---|---|---|
| 06.S6 | P0 | mac | Spike UniFFI stream | `spikes/native/s6-uniffi-mac/*` | 1. Viết `core-vm` giả trong thư mục spike (tự đủ, X8, R2A-23). 2. Chạy 7 kịch bản mục 7.2. 3. Hỏng mục 1 thì thử phương án Swift kéo (`read_rows(since_rev)`) và đo lại. 4. Ghi `REPORT.md` | `os_signpost` + Instruments (Time Profiler), lưu `spikes/native/s6-uniffi-mac/s6.trace`; số frame / CPU ghi `s6-frames.csv`; log build Swift 6 strict ghi `s6-build.log` | **Agent tự kiểm:** `cargo test -j 4` crate giả xanh; `xcodebuild test` của project spike xanh; `s6-build.log` 0 cảnh báo ngoài `OrreryFFI` (mục 7); REPORT đủ 7 dòng có số, trỏ `s6.trace`, `s6-frames.csv`.<br>**Cổng kiểm (G0):** chủ nhân đọc REPORT, 7 mục đạt hoặc ghi "duyệt" phương án Swift kéo | không | M |
| 06.S7 | P0 | mac | Spike editor | `spikes/native/s7-editor-mac/*` | 1. Dựng editor TextKit 2 tự viết (`NSTextView` + `NSTextLayoutManager`) trong spike, ô nhập IME tự dựng (không chờ 03.S3, R2A-23); không dựng STTextView (C9). 2. Chạy 7 kịch bản mục 7.3. 3. Ghi bảng số + phần TextKit 2 thiếu phải tự làm vào `REPORT.md` | đo theo bảng mục 7.3 (`os_signpost`, ghi `s7-bench.csv`); QA tay IME Telex / VNI (kịch bản 4) | **Agent tự kiểm:** `xcodebuild test` của project spike xanh; REPORT có bảng 7 dòng kèm số cho TextKit 2.<br>**Cổng kiểm (G0):** QA tay IME Telex / VNI đạt trên editor TextKit 2; kịch bản chưa đạt có cách sửa ghi trong REPORT | không | L |
| 06.S5 | P0 | mac | (thuộc SPEC-07 WP-07.0) | xem WP-07.0 | Xem SPEC-07 WP-07.0 (S5, chủ duy nhất, Z3); 6 mục mục 7.4 chạy trong `spikes/native/s5-webview/mac/` | xem WP-07.0 | xem WP-07.0 | xem WP-07.0 | - |
| 06.S2 | P0 | mac | (thuộc SPEC-03 WP-03.S2) | xem WP-03.S2 | Xem SPEC-03 WP-03.S2 (chủ duy nhất); dòng 7 đến 9 mục 7.1 làm trong `spikes/native/s2-term-mac/`, spike tự đủ, không phụ thuộc WP nào (X8, Z5) | xem WP-03.S2 | xem WP-03.S2 | không | - |
| 06.0 | P3 | mac | Toolchain | `project.yml`, `Package.swift`, `scripts/mac-core.mjs`, `apps/core/crates/ffi-swift/uniffi.toml`, `.gitignore` | 1. XcodeGen `project.yml` theo mục 1.3 (scheme `Orrery`, `OrreryPreview`, cấu hình Debug / QA / Release). 2. `Package.swift` với target rỗng theo cây 1.2 và quy tắc phụ thuộc. 3. `mac-core.mjs`: build Rust XCFramework theo mục 1.4, cache theo stamp + xcfilelist. 4. `.gitignore` cho `.xcodeproj`, `Frameworks/` | `node scripts/mac-core.mjs` chạy 2 lần liên tiếp, lần 2 < 300 ms; `arch` | **Agent tự kiểm:** `node scripts/mac-core.mjs` 2 lần (lần 2 < 300 ms); `xcodegen generate` + `xcodebuild build -scheme Orrery -configuration Debug -destination 'platform=macOS'` xanh; `arch` chạy được.<br>**Cổng kiểm (G3):** app rỗng mở được trên máy Mac | WP-02.0f | M |
| 06.1 | P3 | mac | AppKit lifecycle + cửa sổ | `App/*`, `Sources/AppShell/Windows/*`, `Sources/AppShell/Lifecycle/*`, `Tests/AppShellTests/*` | 1. Spike M1: menu không bị SwiftUI ghi đè (R2). 2. Cửa sổ main, compact, Settings (mục 4). 3. Bounds qua FFI. 4. Đóng = ẩn; reopen | `AppShellTests`: đổi toạ độ bounds Swift ↔ Rust (logic chính test ở Rust); E2E `e2e/shell/window-restore` bản native | **Agent tự kiểm:** `xcodebuild test AppShellTests` xanh; `arch` không báo.<br>**Cổng kiểm (G3):** mục 4 đạt; E2E `e2e/shell/window-restore` xanh | WP-06.0, WP-01.2 | M |
| 06.2 | P3 | mac | Bridge lõi | `Sources/OrreryBridge/{CoreHost,MacUi,MacEffects,ErrorMap,Log}.swift`, `Tests/OrreryBridgeTests/*` | `corePrepare`, `attach`, `HostUiCallback` đủ phương thức SPEC-01 4.1 (confirm, pick, save_as, notify, badge, clipboard, open, reveal, resource, quit, `tray_refresh`; `tray_state` là hàm façade, không thuộc callback); `UiEffectsCallback` (focus cửa sổ, reveal pane, mở dialog native; không logic workspace, X4); mọi lời gọi đi qua `host_core::facade` (X2) | `OrreryBridgeTests`: gọi từ thread nền, assert main thread (T4); `cargo test -p ffi-swift --test no_secret` với allowlist `WebBootDto` | **Agent tự kiểm:** `cargo test -p ffi-swift -j 4` xanh (gồm `no_secret`); `xcodebuild test OrreryBridgeTests` xanh; mọi phương thức `HostUiCallback` có cài đặt.<br>**Cổng kiểm (G3):** bộ headless SPEC-01 (WP-01.13) chạy qua `MacUi` thật trong app; confirm / pick / clipboard chạy tay | WP-06.0, WP-01.13, WP-02.0f | M |
| 06.3 | P3 | mac | Frame + store | `Sources/OrreryBridge/FrameBridge.swift`, `Sources/FeatureMonitor/Model/*`, `Tests/OrreryBridgeTests/FrameBridgeTests.swift` | mục 2.2, 2.3; resync khi lệch rev; slice terminals + header (slice dẫn xuất khác thêm khi WP-02.16 xong, không chặn P3) | `FrameBridgeTests`: frame giả lệch rev, full, xoá; đo lại kịch bản S6 mục 1 đến 3 trên `core-vm` thật | **Agent tự kiểm:** `xcodebuild test OrreryBridgeTests` xanh.<br>**Cổng kiểm (G3):** số đo S6 mục 1 đến 3 lặp lại trên `core-vm` thật đạt (ghi `docs/perf/native/s6-replay-mac.csv`) | WP-06.2, WP-02.0f, WP-02.7 | M |
| 06.4 | P3 | mac | ApiGateway | `Sources/OrreryBridge/ApiGateway*.swift`, `Tests/OrreryBridgeTests/ApiGatewayTests.swift` | 1. Một actor mỗi domain `ui-api` đã type hoá (P3 từ WP-02.3, P4 từ WP-02.4). 2. Gom request trùng đang chạy. 3. Map `UiError` sang lỗi Swift (mục 2.4). 4. Huỷ `Task` thì huỷ future Rust | `ApiGatewayTests` gọi mọi kênh domain P3 qua `FakeCore` (trả đúng, lỗi, huỷ, 2 request trùng chỉ gọi 1 lần) | **Agent tự kiểm:** `xcodebuild test OrreryBridgeTests` xanh, `ApiGatewayTests` phủ mọi kênh domain P3.<br>**Cổng kiểm (G3):** domain P3 đến P5 dùng được từ app (E2E smoke G3) | WP-06.2, WP-02.3, WP-02.4 | S |
| 06.5 | P3 | mac | Single instance + link | `Sources/AppShell/Links/*`, `Sources/AppShell/Lifecycle/Instance.swift` (gọi `core-instance` qua façade), lớp tương thích socket plugin | mục 3.2, 5.6 | E2E link khi app chạy / chưa chạy; Preview vs bản chính; 4.1 mở sau native thì chuyển link rồi thoát; ma trận `scripts/instance-matrix.mjs` (WP-10.1) | **Agent tự kiểm:** `cargo test -p core-instance -j 4` xanh (lọc đối số, uid socket); `xcodebuild test AppShellTests` xanh.<br>**Cổng kiểm (G3):** E2E link xanh; ma trận WP-10.1 trên VM mac: không 2 instance, link không mất | WP-06.1, WP-10.1 | M |
| 06.6 | P3 | mac | Shutdown + crash | `Sources/AppShell/Lifecycle/{Quit,Crash}.swift` | mục 3.3 đến 3.5; nguồn file chưa lưu qua instance fallback (P3); flush prefs; gắn lại PTY sau crash theo kết quả spike S8 (WP-01.S8) và chế độ giữ session của WP-01.17 | `AppShellTests` thứ tự thoát; E2E trả lời dialog bằng `CCM_E2E_*`; E2E `e2e/shell/shell-crash-recover` | **Agent tự kiểm:** `xcodebuild test AppShellTests` xanh.<br>**Cổng kiểm (G3):** thoát sạch, hỏi đúng như Tauri; E2E `e2e/shell/shell-crash-recover` xanh (crash rồi mở lại gắn đủ pane) | WP-06.2, WP-07.4, WP-01.17, WP-01.S8 | M |
| 06.7 | P3 | mac | Menu bar | `Sources/AppShell/Menu/*` | dựng `NSMenu` từ `MenuSpecDto` (registry WP-04.11), F-key, trạng thái, rebind dựng lại, `CommandRouter` (mục 5.1) | `AppShellTests` dựng `NSMenu` từ `MenuSpecDto` giả; test Rust "command có phím thì có menu" (WP-04.11); E2E `menu` | **Agent tự kiểm:** `xcodebuild test AppShellTests` xanh; `cargo test -p core-vm -j 4 shortcuts` xanh.<br>**Cổng kiểm (G3):** E2E `menu` xanh; mọi command có phím có trong menu | WP-06.1, WP-04.11 | M |
| 06.8 | P3 | mac | Status item + Dock | `Sources/AppShell/StatusItem/*`, `Sources/AppShell/Dock/*`, `App/Icons/StatusIcons/*.pdf` | 1. Status item: icon 4 trạng thái, menu động từ `tray_state` (mục 5.2). 2. Dock: badge, nảy (mục 5.3) | `AppShellTests` chọn icon theo trạng thái; E2E `status-item`; ảnh icon 4 trạng thái | **Agent tự kiểm:** `xcodebuild test AppShellTests` xanh.<br>**Cổng kiểm (G3):** E2E `status-item` xanh; QA tay badge + nảy Dock | WP-06.2 | M |
| 06.9 | P3 | mac | Notification + login item | `Sources/AppShell/Notify/*`, `Sources/AppShell/Lifecycle/LoginItem.swift` | mục 5.4 (gồm reply `UNTextInputNotificationAction`, C6, ngoại lệ #10; đo trước notification với ký ad-hoc trên macOS 15 sạch), 5.5 (1 LaunchAgent plist chung kênh, cùng tên plist của plugin, qua `host-core::autostart`) | QA tay + E2E log `notify-log`; E2E `notification.respond` reply vào pane giả; test Rust `reply_refused_when_pane_gone`, `reply_text_never_logged`; Preview bật rồi 5.0 cài thì plist trỏ đúng | **Agent tự kiểm:** `xcodebuild test AppShellTests` xanh (dựng category / action notification, có `reply`); `cargo test -p host-core -j 4 reply` xanh.<br>**Cổng kiểm (G3):** nút trả lời menu chạy; reply gõ chữ tới đúng pane + Enter khi app chạy và khi app đã thoát (hoặc REPORT ghi macOS chặn notification ad-hoc, chủ nhân duyệt); login item mở `--hidden`; không 2 mục login | WP-06.2, WP-06.5 | M |
| 06.10 | P3 | mac | Drop, clipboard, move, power | `Sources/AppShell/Drop/*`, `Sources/OrreryBridge/MacUi.swift` (clipboard), gọi `mac_move` | mục 5.7, 5.8, 5.9 (giữ nguyên, không gắn lại PTY sau wake, C7) | E2E drop giả; QA tay move | **Agent tự kiểm:** `xcodebuild test AppShellTests` xanh.<br>**Cổng kiểm (G3):** E2E drop giả xanh; QA tay move; hành vi như bản Tauri | WP-06.2 | S |
| 06.11 | P3 | mac | Theme, font, i18n, zoom | `Sources/OrreryUI/{Theme,Fonts,L10n}/*` | `ThemeStore`, `L10n` cache bảng, `uiScale`, đăng ký font (token sinh ở WP-04.3, font WP-04.4, chuỗi WP-04.7) | snapshot mọi id theme SPEC-04 (22 thực + 4 alias); XCTest đổi locale | **Agent tự kiểm:** `xcodebuild test OrreryUITests` xanh (snapshot theme).<br>**Cổng kiểm (G3):** đổi theme < 100 ms; đổi locale dựng lại menu | WP-04.3, WP-04.4, WP-04.7 | M |
| 06.12 | P3 | mac | List AppKit + nối Kit | `Sources/OrreryUI/Lists/*` (widget Kit ở `Sources/OrreryUI/Kit/*` do SPEC-04 WP-04.10) | 1. `NSTableView` / `NSOutlineView` bọc cho list lớn (mục 6.2). 2. Đo ngưỡng chuyển `LazyVStack` sang `NSTableView` (Q7, đề xuất 2 000 hàng). 3. Nối Kit WP-04.10 vào khung app | snapshot list 3 trạng thái; XCTest cuộn 10 000 hàng giả đo frame | **Agent tự kiểm:** `xcodebuild test OrreryUITests` xanh; số đo ngưỡng ghi vào mục 6.2.<br>**Cổng kiểm (G3):** Kit + list đủ cho P4 (checklist SPEC-04 mục 5) | WP-06.11, WP-04.10 | L |
| 06.13 | P3 | mac | Focus, phím, a11y | `Sources/OrreryUI/Focus/*`, `Sources/AppShell/Menu/KeyMonitor.swift` | mục 6.3, 6.4 | XCUITest `performAccessibilityAudit()` mỗi màn khung P3; QA VoiceOver | **Agent tự kiểm:** `xcodebuild test OrreryUITests` xanh.<br>**Cổng kiểm (G3):** audit không lỗi; Tab chạy khi tắt Full Keyboard Access (hoặc ghi giới hạn); QA VoiceOver | WP-06.12, WP-04.11 | M |
| 06.14 | P3 | mac | Router strangler + webview embed | `Sources/Router/*`, `Sources/WebHost/*` (phần nối, `WebHost` do WP-07.3) | mục 6.1; 1 instance Vue fallback; nối SPEC-07 | E2E smoke qua fallback (P3 `embed=app`, P4 `embed=app&chrome=none`); bộ CDP cũ chạy lại trên WKWebView embed (CDP giả dời từ `e2e_cdp.rs`), chấm **theo tập** (R2B-08): mọi script `pass` ở mốc 4.1 và có `applies_embed=yes` trong CSV của WP-09.0 phải pass (X13) | **Agent tự kiểm:** `xcodebuild test` target `Router` xanh (bảng route).<br>**Cổng kiểm (G3):** E2E smoke qua fallback xanh; bộ CDP cũ chấm theo tập đạt; đủ tính năng qua fallback | WP-06.1, WP-07.3, WP-07.4, WP-07.5, WP-09.0 | M |
| 06.15 | P3 | mac | (thuộc SPEC-10 WP-10.7, WP-10.8) | xem WP-10.7, WP-10.8 | **Xem SPEC-10 WP-10.7, 10.8** (chủ WP, Y11, R2A-11); mục 9 của spec này là phần mac khớp hợp đồng SPEC-10; test vault sau đổi chữ ký thuộc SPEC-01 WP-01.V + SPEC-10 mục 4.3 | xem WP-10.7, WP-10.8 | xem WP-10.7, WP-10.8 | xem WP-10.7, WP-10.8 | - |
| 06.16 | P3 | mac | (thuộc SPEC-09 WP-09.5) | xem WP-09.5 | **Xem SPEC-09 WP-09.5** (chủ WP); mục 8.1 của spec này là phần cài mac | xem WP-09.5 | xem WP-09.5 | xem WP-09.5 | - |
| 06.17 | P3 | mac | (thuộc SPEC-09 WP-09.8b) | xem WP-09.8b | **Xem SPEC-09 WP-09.8b** (chủ WP, Z3); đo A, A1, B theo SPEC-09 mục 6.1 | xem WP-09.8b | xem WP-09.8b | xem WP-09.8b | - |

Thứ tự: 06.S6, 06.S7 song song WP-03.S2, WP-07.0 (P0, mỗi spike tự đủ) → G0 → 06.0 (sau SPEC-02 WP-02.0f ở P2, không chờ trọn G2) → 06.1, 06.2 → 06.3, 06.4, 06.5, 06.11 → 06.6 đến 06.10, 06.12 → 06.13, 06.14 → WP-10.7, 10.8, WP-09.5 → WP-09.8b (G3). Port view P4 đến P11 do SPEC-08 chia, dùng khung này.

### 10.2 Rủi ro

| # | Rủi ro | Mức | Giảm |
|---|---|---|---|
| R1 | Không có Developer ID (C18): không notarize, Gatekeeper chặn lần mở đầu, có thể chặn notification | Cao | Ký ad-hoc như hôm nay; hướng dẫn mở lần đầu (chuột phải > Open, System Settings > Open Anyway, `xattr`) mục 9.3; updater tự viết xoá quarantine (mục 9.4); notification đo ở WP-06.9 |
| R2 | SwiftUI ghi đè `NSApp.mainMenu` dù dùng AppKit lifecycle (khi có `NSHostingView` dùng `.commands`?) | TB | M1 không dùng `App` / `.commands`; spike WP-06.1 |
| R3 | RAM 6 pane terminal mac (2 model mỗi pane) vượt 20 MiB / pane | TB | đo S2 mục 8; giảm scrollback headless (SPEC-03 mục 4.6); định nghĩa C15 chung SPEC-09 mục 6.1 tách dòng host |
| R3a | Crash app làm mất PTY, remote, MCP, Telegram | Cao | chế độ giữ session + gắn lại (mục 3.5, X1, spike S8 WP-01.S8) |
| R4 | UniFFI 0.33 async + Swift 6: cảnh báo / race trong mã sinh | TB | M3 cô lập target; S6 mục 7 |
| R5 | Chữ ký ad-hoc đổi mỗi bản (C18): Keychain hỏi lại sau mỗi update, từ chối có thể làm mất truy cập vault | Cao | sửa `vault.rs` trong 4.2.0 (X12): lỗi đọc không tạo khoá mới; hướng dẫn "Always Allow" trong release notes; test máy thật update N lên N+1 ở SPEC-10 WP-10.4 (mục 9.3) |
| R6 | Preview và bản chính cùng scheme: LaunchServices chọn app để mở link khi chưa bản nào chạy | Thấp | Preview id riêng `dev.ccm.monitor.preview` (F4); `core-instance` chuyển link sang bản đang chạy; bản chính tự đặt handler (mục 5.6) |
| R7 | `NSStatusItem` đổi hành vi ở macOS 26 / 27 (báo lỗi beta trên diễn đàn Apple) | Thấp | chỉ dùng API cơ bản (button image, title, menu) |
| R8 | Phím ⌃ trong menu nuốt phím của terminal | TB | quy tắc mục 5.1; Q5 SPEC-04 |
| R9 | `keyAELaunchedAsLogInItem` không còn trên macOS 15 | Thấp | fallback mục 5.5 |
| R10 | Editor TextKit 2 tự viết (C9) tốn hơn dự tính (gutter, nhiều con trỏ, tìm / thay) | Cao | S7 trước P6 đo và liệt kê phần thiếu; buffer / undo / tìm-thay dùng chung Rust với Windows |

### 10.3 Câu hỏi mở

1. **Q1** Đã chốt C18: không đăng ký Apple Developer; ký ad-hoc, không notarize, không Sparkle, giữ updater tự viết (mục 9).
2. **Q2** Đã chốt C9: tự viết editor trên TextKit 2, bỏ STTextView (mục 7.3).
3. **Q3** Đã chốt C14: Preview dùng bundle id riêng `dev.ccm.monitor.preview`, vẫn chung data dir `ccm` và keyring service `Orrery`.
4. **Q4** Đã chốt C7: không tự gắn lại terminal / resync sau sleep / wake (mục 5.9).
5. **Q5** Đã chốt định nghĩa (X7, SPEC-09 mục 6.1): số A gồm host; ngưỡng C11: process app (host + UI) ≤ 350 MB; A1 theo SPEC-09.
6. **Q6** Đã chốt: feed GitHub Releases (`feed-stable` / `feed-preview`, SPEC-10 mục 5.4; C19).
8. **Q8** **[chờ chủ nhân: C10/C22 mâu thuẫn, đã hỏi]** `CCM_PTY_GRACE` giữ session bao lâu sau crash (X1)? C10 chọn "không giữ", C22 chọn "giữ terminal"; spec giữ nguyên phần giữ session 10 phút tới khi chốt.
10. **Q10** **[chờ chủ nhân: C10/C22 mâu thuẫn, đã hỏi]** Force Quit / tắt máy coi như crash (giữ session)? C22 chọn có (mục 3.5).
11. **Q11** Đã chốt C23: không gắn chéo kênh; đóng hết terminal cũ, khôi phục bằng `--resume` (mục 3.5).
12. **Q12** Đã chốt C28: bật login item ở Preview thì mục chung trỏ sang Preview, Settings ghi rõ (mục 5.5).
9. **Q9** Chấp nhận ngoại lệ FFI `WebBootDto` mang app key + bridge token sang Swift (mục 2.1), hay dùng cookie qua `WKHTTPCookieStore`?
7. **Q7** Ngưỡng chuyển `LazyVStack` sang `NSTableView`: 2 000 hàng (đề xuất), đo ở WP-06.12.

### 10.4 Nguồn ngoài (tra 09/12/2026)

- UniFFI CHANGELOG (github.com/mozilla/uniffi-rs/blob/main/CHANGELOG.md): 0.33.0 (20/11/2026) "Swift: Fixed more strict concurrency errors", `&mut [u8]` thành `inout Data`; 0.32.0 truyền `Data` không copy (không áp async); 0.31.2 sửa cảnh báo strict concurrency của bảng callback interface. UniFFI Swift Bindings (mozilla.github.io/uniffi-rs/latest/swift/overview.html): mã sinh phần lớn `Sendable`, async chưa (issue #2448); Swift cài trait Rust phải `Sendable`.
- STTextView LICENSE.md (github.com/krzyzanowskim/STTextView): GPLv3 hoặc thương mại (krzyzanowskim.gumroad.com/l/sttextview).
- Sparkle (sparkle-project.org/documentation): cần Developer ID, nên không dùng (C18).
- MenuBarExtra vs NSStatusItem: developer.apple.com/forums/thread/771535, multi.app/blog/pushing-the-limits-nsstatusitem, github.com/orchetect/MenuBarExtraAccess, developer.apple.com/forums/thread/836113.
- Chưa tra lại đợt này (kiểm khi làm WP): `SMAppService`, `UNTextInputNotificationAction`, `NSView.displayLink`, `Synchronization.Mutex`, `performAccessibilityAudit`, `MXCrashDiagnostic`, swift-snapshot-testing trên macOS.

## Lịch sử sửa

| Vòng | Ngày | Đã áp |
|---|---|---|
| R1 | 09/12/2026 | X1 (mục 3.1, 3.5, R3a, Q8), X2 (mục 2.1, 3.1), X4 (mục 1.2, 2.1, 3.1, WP-06.2), X5, X6 (mục 6.1, 3.3), X7 (mục 7.1, 7.5, Q5), X10 (mục 3.2, WP-06.5), X11 (mục 9.2), X12 (F5, R5, WP-06.15), X13 (mục 8.2, WP-06.14), X15 (mục 3.3, 3.4), X16 (mục 8.1), X17 (F8, mục 1.2), X19 (mục 7.3), X26 (mục 4, 8.2); R1A-10, R1A-11, R1A-12, R1A-14, R1A-16, R1A-17, R1A-26, R1A-30, R1A-31, R1A-32, R1A-33, R1A-34, R1A-35; R1B-01, R1B-03, R1B-06, R1B-12, R1B-15, R1B-16, R1B-26, R1B-29. Thống nhất với SPEC-05 / SPEC-10: `core-instance`, Preview `dev.ccm.monitor.preview` [chờ chủ nhân], feed GitHub Releases, 2 khoá EdDSA, 2 dmg theo arch, `dist-native.mjs`, 1 LaunchAgent plist chung kênh, id debug `dev.ccm.orrery.shell`, server E2E `e2e-host` + adapter `Sources/E2EBridge/` |
| R2 | 09/12/2026 | Y2 (mục 3.1 bước 6, 3.5: `pty-session.json` do `orrery-core` ghi, `instance.json` không có mục PTY), Y3 + Y4 (mục 3.1 bước 9, 6.1, WP-06.14: P4 `embed=app&chrome=none`, workspace luôn mount, `embed=root` từ P5), Y6 (WP-06.0, 06.3 phụ thuộc SPEC-02 WP-02.0f (khung `ffi-swift` làm sớm ở P2) + 02.7, không chờ 02.16 / trọn G2; thứ tự), Y7 (mục 2.1: `attach` theo chữ ký SPEC-00 mục 5.2, bảng hàm façade đủ cho SPEC-00 A13), Y9 (mục 7.5 soak 2 lượt), Y11 (mục 3.2 siết socket `/tmp`: `0600`, `getpeereid` cùng uid, chỉ nhận URL `agent-monitor://` / `--hidden`, `LinkRate`; mục 5.5 LaunchAgent qua `host-core::autostart`; WP-06.15, 06.16, 06.17 thành tham chiếu WP-10.7 + 10.8, 09.5, 09.8), Y12 (mục 3.4 panic hook `try_lock` 200 ms); R2A-08, R2A-09, R2A-10 (mục 5.2 `tray_state` là hàm `HostCore` qua façade, WP-06.2), R2A-11, R2A-17 (mục 7.5 bỏ bảng chia riêng), R2A-22, R2A-23 (06.S6, 06.S7 tự đủ), R2A-26 (mục 1.3 cấu hình `QA` id `dev.ccm.orrery.shell`; mục 8.1 "dời" CDP giả); R2B-02, R2B-05, R2B-08 (WP-06.14 chấm theo tập), R2B-13 (ma trận G3 không có 5.0). Câu [chờ chủ nhân] trỏ id r3 (`apple`, `editor`, `bundle`, `sleep`, `ram`, `grace`, `forceQuit`, `crossAttach`, `loginItem`, `osinput`) |
| R3 | 09/12/2026 | Z1 (WP-06.6 phụ thuộc WP-01.S8 + WP-01.17; R3a), Z2 (mọi WP tách xong khi Agent tự kiểm / Cổng kiểm; WP-06.0 không còn "chủ nhân build" làm điều kiện duy nhất; câu `agentBuild`), Z3 (06.S5 thành hàng trỏ WP-07.0; 06.S2 trỏ WP-03.S2; mục 7.1, 7.4 ghi chủ spike; 06.17 trỏ WP-09.8b), Z4 (bảng WP đủ cột chuẩn, đường dẫn tính từ `apps/mac/`), Z5 / X8 (06.S2 không phụ thuộc WP-06.0, spike tự đủ trong `s2-term-mac`), Z6 (F8: 03.10M thành WP-03.10M-a, 03.10M-b), Z9 (06.S6 tên file kết quả `s6.trace`, `s6-frames.csv`; 06.S7 xong khi theo câu `editor`; 06.4 phụ thuộc WP-02.3, 02.4, test `ApiGatewayTests`; 06.3 đường dẫn đủ), R3-08 (ô phụ thuộc chỉ còn id WP: 06.2, 06.7, 06.11, 06.14), R3-10 (mục 7 bảng tên thư mục spike); 06.12 thu về list AppKit, Kit thuộc SPEC-04 WP-04.10 |
| Đồng bộ cuối | 09/12/2026 | Tham chiếu WP-01.14 / WP-01.18 cho `WorkspaceService`; WP-06.17 trỏ WP-09.8b |
| Áp trả lời R3, 09/12/2026 | 09/12/2026 | ANSWERS-R3 C6 (mục 5.4 reply `UNTextInputNotificationAction`, đường `WorkspaceService` như Send Inbox, ngoại lệ #10, ràng buộc notification với ký ad-hoc, test; WP-06.9), C7 (F7, mục 5.9 bỏ reattach / resync sau wake; WP-06.10; Q4), C9 (F9, mục 6.1, 7.3 S7 chỉ đo TextKit 2, bỏ STTextView; WP-06.S7; R10; Q2), C11 (mục 7.5, Q5), C14 (F4, mục 9.4, Q3), C18 (F1, F2, F3, F5, M5, mục 1.3 bỏ Sparkle + ký ad-hoc, 1.2, 3.1 bước 11, 3.3, 5.1, mục 9 viết lại: ký ad-hoc, không notarize, không hardened runtime, hướng dẫn Gatekeeper lần đầu, rủi ro Keychain hỏi lại + test, updater tự viết port `update_host.rs`; R1, R5; Q1), C20 (mục 8.1 `--os-input` chạy đêm), C23 (mục 3.5 không gắn chéo kênh, đóng terminal cũ + `--resume`; Q11), C28 (mục 5.5, Q12), C31 (mục 1.4, 10.1 agent tự build debug / QA + E2E nhóm WP), C3 (mục 6.1 bỏ `widgets.html`); C10 / C22 mâu thuẫn: giữ phần giữ session, nhãn `[chờ chủ nhân: C10/C22 mâu thuẫn, đã hỏi]` (mục 3.5, Q8, Q10) |
