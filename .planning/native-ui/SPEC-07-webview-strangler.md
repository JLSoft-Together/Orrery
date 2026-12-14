# SPEC-07: `WebHost`, web embed mode, bridge, router strangler, overlay

Bản 2 (sau R1), 09/12/2026. Phase: P0 (spike S5), P3 (khung), P4 đến P11 (gỡ dần route web), P12 (gỡ fallback). Nguồn: `PLAN-native-ui.md` mục 2, 3, 5; `DECISIONS.md` (V1-2, V1-3, C9, C12, C13); `research/R0-digest.md`; `SPEC-00` mục 2.5, 8, 9; `SPEC-01` mục 4, 7 (`WorkspaceService`, P4.0 dịch vụ nền); `SPEC-02` mục C5; `SPEC-06` mục 1.2 (đường dẫn Swift chuẩn); `SPEC-09` mục 6.1 (định nghĩa RAM). Chốt cắt ngang theo `reviews/RESOLUTIONS-R1.md` (X1 đến X26) và `reviews/RESOLUTIONS-R2.md` (Y1 đến Y18). Danh sách dịch vụ nền P4.0 và id cờ: **SPEC-01 mục 13 là nguồn duy nhất** (Y1). Dẫn chứng `file:line` theo nhánh `feat/new_engine_ui` ngày viết, đường dẫn tương đối gốc repo. "Chưa kiểm" = chưa đọc code / chưa chạy thử để xác nhận.

## 0. Tóm tắt quyết định

| # | Quyết định | Lý do ngắn |
|---|---|---|
| W1 | Windows: `wry` 0.58.x `WebViewBuilder::build_as_child` trên HWND của cửa sổ GPUI; chỗ wry thiếu thì gọi `webview2-com` qua `WebViewExtWindows::controller()` | Shell hôm nay đã chạy WebView2 qua wry (Tauri), `native.rs` đã dùng `webview2-com` cho capture; viết thẳng `webview2-com` tốn ~1 500 dòng COM mà không thêm gì cần |
| W2 | macOS: `WKWebView` viết bằng Swift trong `apps/mac`, bọc `NSViewRepresentable`; không dùng wry trên mac | App mac là SwiftUI, Rust chỉ qua `ffi-swift` (SPEC-00 A3); WK API trực tiếp cho `WKScriptMessageHandlerWithReply`, `WKContentWorld`, `takeSnapshot` |
| W3 | 1 bộ lệnh chung: Rust trait `WebHost` (Win) và Swift protocol `WebHost` (mac) cùng tên lệnh, cùng enum event | Router strangler, Browser pane, E2E bridge viết 1 lần theo cùng hợp đồng |
| W4 | Giữ đúng profile hiện tại: data dir `<data>/shell-webview` (Win), data store mặc định của bundle (mac: bản chính `dev.ccm.monitor` thấy store cũ; Preview `dev.ccm.monitor.preview` có store riêng, SPEC-10 mục 2.1), app origin `http://127.0.0.1:4317` | localStorage gắn với origin + profile; prefs đã về Rust (SPEC-02) nhưng giữ để rollback được về bản Tauri |
| W5 | Overlay chồng webview fallback = (a) ẩn webview + ảnh chụp thay thế; ngoại lệ: toast đặt tránh vùng (b), menu chuột phải dùng menu OS (c). **Browser pane trên Windows**: overlay vẽ trong popup HWND riêng (c) nếu S5 chứng minh được (X9), không đạt thì (a) | (a) đúng quy tắc web đang chạy (`webview.js:32`, `:43`); với Browser pane giữ lâu dài, (a) là thuế UX vĩnh viễn (trễ 30 đến 150 ms, trang đứng hình) nên ưu tiên (c) |
| W6 | mac thử trước overlay SwiftUI vẽ thẳng lên `WKWebView` ở S5; đạt thì mac bỏ (a), chỉ giữ cho trường hợp lỗi | WKWebView là NSView có layer, SwiftUI có thể xếp trên; chưa kiểm |
| W7 | Embed mode bằng query lúc tạo: `embed=app` (P3), `embed=app&chrome=none` (suốt P4 và đầu P5: vẫn mount `App.vue` đầy đủ, chạy mọi dịch vụ nền, chỉ ẩn chrome web), `embed=root` (`EmbedRoot`, chỉ từ P5 khi mọi dịch vụ nhóm A + B đã native; Y3) + đổi route bên trong qua bridge `ccm:embed-route`; props đi qua bridge, không qua URL | URL ngắn, không lộ path / dữ liệu user; login hiện tại giữ query khác `k` (`core-http/src/cookie.rs:35-42`); dịch vụ nền nằm trong `App.vue:70-117` nên không được tắt bằng cách đổi root component trước khi native nhận đủ (R2A-04) |
| W8 | Bridge: shim sinh từ cùng `apps/shell/shim/preload.ts`, `gen-desk-shim.mjs` thêm target `native`; transport `window.ipc.postMessage` + `evaluate_script` (Win), `WKScriptMessageHandlerWithReply` + `callAsyncJavaScript` (mac) | Giữ nguyên ~390 method + 35 push event `subscribe` (X26) của `window.ccmDesktop` (`R0-digest.md` mục 2.1), web không đổi dòng nào ở tầng gọi |
| W9 | Mọi kênh `ccm:*` từ webview đi vào `host_core::ipc::dispatch` (SPEC-01 mục 7); kênh có handler native thì `ipc::dispatch` gọi cùng hàm `ui-api` | 1 bản cài mỗi kênh, không lệch hành vi giữa native và fallback |
| W10 | Router strangler: bảng route tĩnh theo build + override theo prefs `ccm.native.forceWeb` (chỉ bản Preview) | Chủ nhân bật lại bản web khi bản native lỗi mà không cần cài lại |
| W11 | **Chỉ 1 instance Vue fallback** tại một thời điểm (X5): 1 webview chạy app Vue, có router nội bộ, đổi view / pane / dialog bên trong; localStorage chỉ ghi qua prefs store Rust (1 bên ghi). Không huỷ instance khi còn editor dirty, còn ask đang chờ, hoặc còn dịch vụ nền phụ thuộc. Browser pane là webview riêng, không chạy app Vue | Nhiều instance cùng localStorage ghi chồng key, mỗi Pinia đọc 1 lần lúc tạo; pool huỷ webview làm mất buffer chưa lưu (R1A-05). Mỗi WebView2 renderer tốn 60 đến 150 MB (`R0-digest.md` mục 8); RAM tính theo SPEC-09 mục 6.1 (X7) |
| W12 | Chỉ **Browser pane** là webview giữ lâu dài (webview riêng, không chạy app Vue). Disk treemap / sunburst, Layout preview, Flutter preview **port native** ở SPEC-08b (Layout / Flutter preview P9 phương án B, treemap / sunburst P11); bỏ entry `apps/web/widgets.html` vì không còn ai dùng (ANSWERS-R3 C3, C9). Instance Vue fallback của strangler vẫn giữ tạm tới P12 (V1-2) | Chủ nhân chốt "làm native hết, macOS dùng Swift để code" (C9); cả 3 màn không cần engine web (ảnh PNG + cây, danh sách + điều khiển device, canvas), port native tiết kiệm 60 đến 150 MB mỗi webview |

## 1. Hiện trạng (đã kiểm trong code)

| Chủ đề | Hôm nay | Dẫn chứng |
|---|---|---|
| Trang chính | Cửa sổ Tauri tải `{origin}/?k={key}`; origin `http://127.0.0.1:{port}`, port mặc định 4317 (bản release), 4419 (debug) | `apps/shell/src/window.rs:135`, `apps/shell/src/config.rs:181-183`, `apps/core/crates/core-serve/src/config.rs:6`, `:48-50`, `apps/shell/src/config.rs:6`, `:138-142` |
| Login | `GET /?k=` đặt cookie `ccm_app` HttpOnly SameSite=Strict rồi 302 về `/` giữ query khác `k` | `apps/core/crates/core-http/src/cookie.rs:35-53`, `apps/core/crates/core-http/src/server.rs:291-295` |
| Auth request | Header `x-ccm-app` hoặc cookie + `sec-fetch-site` same-origin / none; Host + Origin phải loopback | `cookie.rs:16-29`, `server.rs:257-267`, `apps/core/crates/core-http/src/origin.rs:31-62` |
| Init script | `__ccmShell = {platform, origin, sync}`, chỉ chạy khi `location.origin` khớp; nối `shim.js` + `header.js` + `webview.js` | `window.rs:23-28` |
| Shim | `preload.ts` bundle bằng esbuild, module `electron` thay bằng chuỗi `ELECTRON` gọi `__TAURI_INTERNALS__.invoke('ccm', {channel, args})`; event qua `plugin:event|listen` | `scripts/gen-desk-shim.mjs:11-35`, `:84-99` |
| Binary | Chỉ `ccm:capture-rect` trả base64, shim đổi sang `Uint8Array` | `gen-desk-shim.mjs:14-17`, `apps/shell/src/ccm.rs:256-259` |
| sendSync | Đọc bảng `__ccmShell.sync` (`ccm:core-serve`, `ccm:deepseek-enabled`) | `gen-desk-shim.mjs:21`, `window.rs:26`, `apps/shell/shim/preload.ts:10-11`, `:29` |
| Kiểm caller | Lệnh `ccm` chỉ nhận webview có URL cùng app origin, sai trả `"denied"` | `ccm.rs:326-333`, `apps/shell/src/state.rs:45-47` |
| Điều hướng trang chính | Chỉ app origin hoặc `about:`; còn lại mở trình duyệt ngoài; `window.open` cùng origin mở cửa sổ main / compact | `window.rs:55-80` |
| Quyền | Chỉ cho `ClipboardRead` với app page | `window.rs:81-88` |
| Profile | `data_directory(<data>/shell-webview)` hoặc `CCM_SHELL_WEBVIEW_DIR`; mac chỉ đặt `data_store_identifier` khi có biến này | `config.rs:169`, `window.rs:50`, `:125-128`, `config.rs:83-92` |
| Zoom | Zoom app áp lên mọi webview, phím `Ctrl/Cmd +/-/0` bắt trong `header.js` | `window.rs:110-111`, `apps/shell/src/header.js:13-21` |
| Titlebar | Win `decorations(false)` + caption vẽ bằng web, mac `TitleBarStyle::Overlay` | `window.rs:114-121`, `header.js:3-11` |
| Browser pane | Child webview `guest-<id>` gắn vào cửa sổ, đặt theo rect DOM của thẻ `<webview>` giả, ẩn khi DOM overlay che | `apps/shell/src/guest.rs:183-203`, `apps/shell/src/webview.js:8`, `:23-46`, `:114-136` |
| Guest điều hướng | Chỉ http(s) có host, khác app origin; `window.open` loopback thì mở trong chính pane, còn lại ra trình duyệt ngoài | `guest.rs:58-66`, `:145-157` |
| Guest script | `guest.js` gửi `reply`, `nav`, `console` (giới hạn 50/s), `favicon`, `key` (chord), `devtools`; Rust lọc độ dài | `apps/shell/src/guest.js:20-131`, `apps/shell/src/guest_ipc.rs:15-92` |
| Guest exec | Bọc biểu thức, chờ `__ccmGuestReply` qua nonce, deadline chờ bắt đầu 5 s, chờ kết quả max 600 s | `guest.rs:20-21`, `:234-252` |
| Capture | WebView2 `CapturePreview` PNG; WK `takeSnapshotWithConfiguration`; deadline chờ 20 s | `apps/shell/src/native.rs:39-59`, `:95-104`, `:141-147` |
| Crop | `capture_rect` cắt ảnh webview chính theo rect CSS + zoom | `apps/shell/src/shot.rs:12-24` |
| Kéo thả file | Win: `chrome.webview.postMessageWithAdditionalObjects` + `ICoreWebView2File`; mac: đọc pasteboard kéo theo tên file | `gen-desk-shim.mjs:41-77`, `apps/shell/src/drop_paths.rs:24-79`, `:114-155` |
| Người dùng capture | Chỉ web: `BrowserPane.vue` (chụp gửi agent), `features/workspace/lib/dust.ts`, `core/lib/preview.ts`; chưa thấy MCP / Telegram chụp webview (rg 09/12) | `apps/web/src/features/workspace/components/BrowserPane.vue:294-310` |
| Layout preview | Không phải webview: `<img>` PNG lấy từ preview server qua host `layout.urlFor` | `apps/web/src/features/run/components/LayoutPreview.vue:803-836`, `apps/core/crates/core-desk/src/layout/ipc_render.rs:51-53` |
| Flutter preview | Không phải webview: danh sách entry + điều khiển app chạy trên device qua `fwp*` | `apps/web/src/features/run/components/FlutterPreviewPanel.vue:101-145` |
| Disk treemap | Canvas thuần, props `{items, total, selected}`, emit `open` / `pick`; sunburst thêm `need` | `apps/web/src/features/disk/components/DiskTreemap.vue:11-12`, `:101`, `DiskSunburst.vue:12-13`, `:82` |
| View | 7 view, chọn trong `App.vue` theo `ui.view`; workspace giữ mount | `apps/web/src/core/stores/ui.ts:11`, `apps/web/src/App.vue:237-252` |
| Compact | Theo query `?mode=compact` | `ui.ts:73-76` |

Hệ quả cho spec: Layout / Flutter preview và Disk treemap / sunburst không cần engine web, port native ở SPEC-08b (C3, C9); spec này không còn widget webview nào (mục 7).

## 2. `WebHost`

### 2.1 Windows: wry hay webview2-com trực tiếp

| Tiêu chí | wry 0.58 `build_as_child` | `webview2-com` trực tiếp |
|---|---|---|
| Khối lượng | Có sẵn: tạo env, controller, ipc, init script, nav, new window, title, page load, devtools, zoom, bounds, visible, focus | Tự viết env / controller / mọi handler COM, ~1 500 dòng (ước) |
| Chỗ thiếu | `CapturePreview`, `CanGoBack`, `AcceleratorKeyPressed`, `MoveFocusRequested`, `ProcessFailed`, `GetProcessInfos`, `TrySuspend` | Có đủ |
| Lối thoát | `WebViewExtWindows::controller()` / `webview()` trả đối tượng COM gốc, gọi tiếp bằng `webview2-com` (shell đang làm vậy: `native.rs:39-52`) | Không cần |
| Kiểu cửa sổ con | Windowed hosting (child HWND) | Chọn được Windowed / Visual hosting |
| Rủi ro | wry phải dùng chung bản `windows` crate với GPUI; lệch bản thì 2 bản `windows` trong build | Như trên, ít hơn 1 lớp |

Chọn wry. Visual hosting (DirectComposition) về lý thuyết cho GPUI vẽ đè webview, nhưng host phải tự chuyển mọi input chuột / bút sang WebView2 và tự lo rasterization scale (Microsoft Learn, cập nhật 27/05/2026). Khối lượng và rủi ro IME quá lớn cho P3; với Browser pane, phương án chính là popup HWND (c) (X9, mục 3.3); Visual hosting chỉ xem lại ở G5 nếu cả (c) lẫn (a) không đạt ngưỡng S5.5.

Lưu ý wry: `with_drag_drop_handler` trên Windows tắt HTML drag and drop (docs.rs wry 0.58.2); **không** đặt handler này, giữ kéo thả HTML như hôm nay (`guest.rs:140`, `window.rs:129` đang tắt handler của Tauri).

### 2.2 macOS: WKWebView trong SwiftUI

- `WebSlotView: NSViewRepresentable` không tạo `WKWebView` trong `makeNSView`; nó lấy instance từ `WebPool` (model `@Observable` sống ngoài view) để SwiftUI dựng lại view không làm mất trang.
- `WKWebViewConfiguration` dùng chung 1 `WKProcessPool` mặc định và `WKWebsiteDataStore.default()` (W4). `CCM_SHELL_WEBVIEW_DIR` có giá trị thì dùng `WKWebsiteDataStore(forIdentifier:)` với cùng id 16 byte `config::webview_store_id` (`config.rs:70-92`), tính trong Rust, đưa sang qua `ffi-swift`.
- Devtools: `isInspectable = true` khi `devtools_allowed()` (`config.rs:66-68`).

### 2.3 API chung

Rust (Win, `apps/win/src/app/web/host.rs`):

```rust
pub type WebId = u64;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WebKind { App, Guest }

#[derive(Clone, Debug)]
pub struct WebSpec {
    pub kind: WebKind,
    pub url: String,
    pub rect: Rect,
    pub zoom: f64,
    pub visible: bool,
    pub devtools: bool,
}

#[derive(Clone, Debug)]
pub enum WebEvent {
    NavStart { url: String },
    NavDone { url: String, can_back: bool, can_forward: bool },
    InPage { url: String, can_back: bool, can_forward: bool },
    Title(String),
    Favicon(Vec<String>),
    Console { level: ConsoleLevel, message: String, line: Option<u32>, source: Option<String> },
    Chord(KeyChord),
    Message(String),
    Crashed { reason: String },
    Devtools(bool),
}

pub trait WebHost {
    fn create(&mut self, spec: WebSpec) -> Result<WebId, WebError>;
    fn place(&mut self, id: WebId, rect: Rect);
    fn show(&mut self, id: WebId);
    fn hide(&mut self, id: WebId);
    fn navigate(&mut self, id: WebId, url: &str) -> Result<(), WebError>;
    fn history(&mut self, id: WebId, step: HistoryStep);
    fn reload(&mut self, id: WebId);
    fn stop(&mut self, id: WebId);
    fn zoom(&mut self, id: WebId, factor: f64);
    fn devtools(&mut self, id: WebId, open: Option<bool>) -> bool;
    fn focus(&mut self, id: WebId);
    fn exec_js(&mut self, id: WebId, code: &str, done: Box<dyn FnOnce(Result<serde_json::Value, String>)>);
    fn post(&mut self, id: WebId, script: &str);
    fn capture(&mut self, id: WebId, done: Box<dyn FnOnce(Result<Vec<u8>, String>)>);
    fn suspend(&mut self, id: WebId, on: bool);
    fn destroy(&mut self, id: WebId);
    fn set_events(&mut self, sink: Box<dyn FnMut(WebId, WebEvent)>);
}
```

Swift (mac, `apps/mac/Sources/WebHost/WebHost.swift`): cùng tên lệnh, `async` thay callback.

```swift
protocol WebHost: AnyObject {
    func create(_ spec: WebSpec) throws -> WebID
    func place(_ id: WebID, _ rect: CGRect)
    func show(_ id: WebID)
    func hide(_ id: WebID)
    func navigate(_ id: WebID, _ url: URL) throws
    func history(_ id: WebID, _ step: HistoryStep)
    func reload(_ id: WebID)
    func stop(_ id: WebID)
    func zoom(_ id: WebID, _ factor: Double)
    func devtools(_ id: WebID, _ open: Bool?) -> Bool
    func focus(_ id: WebID)
    func execJS(_ id: WebID, _ code: String) async throws -> Data
    func post(_ id: WebID, _ script: String)
    func capture(_ id: WebID) async throws -> Data
    func suspend(_ id: WebID, _ on: Bool)
    func destroy(_ id: WebID)
    var events: AsyncStream<(WebID, WebEvent)> { get }
}
```

Quy tắc:
- Mọi lệnh chạy trên UI thread (wry `WebView` không `Send`; WK chỉ dùng trên MainActor). Gọi từ host-rt thì hop qua `UiJob` (SPEC-00 T5, T6).
- `exec_js` giữ đúng hợp đồng `guest.rs:234-252`: bọc biểu thức, nonce, deadline chờ bắt đầu 5 s, chờ kết quả max 600 s, trang đổi URL thì trả lỗi `"navigated"`, huỷ thì `"closed"` (`guest.rs:87-95`, `:160`, `:221`). Mac dùng `callAsyncJavaScript(_:arguments:in:in:)` như `native.rs:117-138`.
- `capture` deadline chờ 20 s (`native.rs:8`). Win `CapturePreview` (`native.rs:39-52`), mac `takeSnapshot(with:)` (`native.rs:95-104`).
- `history`: Win đọc `CanGoBack/CanGoForward` qua controller (`native.rs:61-69`), mac `canGoBack/canGoForward`.
- `Crashed`: Win `ProcessFailed` (gọi qua `webview2-com`, chưa kiểm số hiệu interface), mac `webViewWebContentProcessDidTerminate`. Hành vi: Guest hiện lớp "Trang bị dừng, tải lại", App fallback tự tải lại 1 lần trong 30 s, lần 2 thì hiện lớp lỗi + nút "Dùng bản native" nếu route đã có bản native.
- `WebError`: `BadUrl`, `NoParent`, `Platform(String)`; chuỗi lỗi ra web giữ như cũ (`"url"`, `"no guest"`, `"script failed"`, `"no reply"`; `guest.rs:185`, `:290`, `:247`, `:251`).

### 2.4 Profile, data dir

| | Windows | macOS |
|---|---|---|
| Data dir | `WebContext::new(Some(<data>/shell-webview))`, 1 context chung mọi webview (1 browser process) | `WKWebsiteDataStore.default()` của bundle `dev.ccm.monitor`; có `CCM_SHELL_WEBVIEW_DIR` thì `forIdentifier` |
| Origin app | `http://127.0.0.1:4317` (release), `CCM_PORT` nếu đặt | như Win |
| Guest | Cùng context với app (hôm nay cùng `data_directory`, `guest.rs:141`). Trang web ngoài không đọc được localStorage của app vì khác origin | như Win |
| Preview app | C13: cùng data dir. Bản Preview cài song song nhưng không chạy cùng lúc (`core-instance`, SPEC-10 mục 3) nên không tranh khoá profile WebView2 | Preview bundle id `dev.ccm.monitor.preview` (C14, SPEC-10 mục 2.1) nên không thấy data store cũ: localStorage cũ không đọc được, prefs đến từ Rust (SPEC-02, có từ 4.2.0); cookie Browser pane mất ở Preview, giữ ở bản chính (ghi release notes) |

Rủi ro đã biết: WebView2 khoá user data folder theo browser process; bản Tauri còn chạy mà Preview mở cùng folder thì tạo env lỗi. Khoá single-instance chung (SPEC-10) chặn trước; `create` vẫn bắt lỗi env và hiện thông báo "Orrery khác đang chạy". Trường hợp khoá app đã nhả nhưng process WebView2 của bản vừa thoát còn sống vài giây (thoát bản chính rồi mở Preview ngay, hoặc "Thoát và mở" khi đổi kênh; dữ liệu D8 của R1B, Y16): `create` thử lại env theo backoff 250 ms, 500 ms, 1 s, 2 s (max 5 s tổng) trước khi báo lỗi; mọi kênh dùng **cùng** env option (`additional_browser_args`, ngôn ngữ, cờ `COREWEBVIEW2_FORCED_HOSTING_MODE` nếu bật) để WebView2 không từ chối vì lệch option. Test SPEC-10 mục 4.6 dòng 16.

### 2.5 Quyền

- App: cho `ClipboardRead` (giữ `window.rs:81-88`); clipboard ghi đã mặc định. Win: `with_clipboard(true)`; mac luôn bật (docs.rs wry 0.58.2). Quyền khác (camera, mic, geolocation, notification) từ chối.
- Guest: quyền theo mặc định của engine (hôm nay `PermissionResponse::Default` cho mọi trang khác app, `window.rs:86`); không cấp clipboard đọc.
- Win: chặn menu chuột phải mặc định cho App (`with_default_context_menus(false)`), giữ cho Guest. Tắt phím trình duyệt cho App (`with_browser_accelerator_keys(false)`), giữ cho Guest trừ `Ctrl+P` (in) nếu S5 thấy cần.

### 2.6 Chặn điều hướng

```rust
pub fn allow_nav(kind: WebKind, url: &str, app_origin: &str) -> NavDecision {
    match kind {
        WebKind::App => match origin_of(url) {
            Some(o) if o == app_origin => NavDecision::Allow,
            _ if url.starts_with("about:") => NavDecision::Allow,
            _ if is_web(url) => NavDecision::External,
            _ => NavDecision::Deny,
        },
        WebKind::Guest => match guest::web_url(url, app_origin) {
            Some(_) => NavDecision::Allow,
            None => NavDecision::Deny,
        },
    }
}
```

- App giữ đúng `window.rs:55-62`. `window.open` cùng origin: `?mode=compact` mở cửa sổ compact native, `/` gốc thì đưa main lên (`window.rs:63-80`).
- Guest giữ `guest.rs:58-62`, `:145-157`: chỉ http(s) có host, không bao giờ là app origin, popup loopback mở trong pane, popup khác ra trình duyệt ngoài.
- Hàm thuần nằm ở `host-core` (`host_core::web::nav`) để test Rust và để mac gọi qua `ffi-swift`, không viết lại bằng Swift.

### 2.7 DPI và zoom

- Win: wry `set_bounds` nhận `Rect` logic hoặc vật lý; dùng vật lý = rect GPUI nhân `window.scale_factor()`, làm tròn ra pixel nguyên để không lệch 1 px với viền pane. Đổi màn hình khác DPI: GPUI báo `scale_factor` mới, gọi lại `place`. WebView2 windowed tự đổi DPI theo cửa sổ cha (Microsoft Learn); nếu thấy lỗi DPI khi dùng chung data folder thì đặt `COREWEBVIEW2_FORCED_HOSTING_MODE=COREWEBVIEW2_HOSTING_MODE_WINDOW_TO_VISUAL` (cùng nguồn), đo ở S5.
- mac: Auto Layout không dùng; frame do SwiftUI đặt qua representable; Retina tự lo.
- Zoom app: native giữ `zoom` trong prefs (`appearance::Store`, `ccm.rs:77-92`); `ccm:zoom` từ webview đổi zoom app, native áp lên UI native và gọi `WebHost::zoom` cho mọi App. Guest = `zoom_guest * scale * zoom_app` như `guest.rs:173-176`, `:314-323`.

### 2.8 Focus giữa native và webview

| Việc | Windows | macOS |
|---|---|---|
| Click vào webview | Child HWND nhận focus OS; GPUI mất focus cửa sổ con, `WebSlot` ghi `focused_web = Some(id)` | WK thành first responder |
| Tab ra khỏi trang | WebView2 `MoveFocusRequested` (qua controller) chuyển focus về phần tử GPUI kế tiếp | `WKUIDelegate` `_webView:takeFocus:` là private; dùng `NSWindow.selectNextKeyView` khi trang báo qua bridge `ccm:embed-intent {focus:"next"}` |
| Native lấy lại focus | `SetFocus(gpui_hwnd)` khi user click vùng GPUI (GPUI tự làm khi nhận `WM_LBUTTONDOWN`, chưa kiểm) | `window.makeFirstResponder(hostingView)` |
| Đưa focus vào trang | `WebView::focus()` | `makeFirstResponder(webView)` |
| IME | Thuộc WebView2 khi focus trong trang, không qua GPUI | Thuộc WK |

### 2.9 Phím tắt toàn cục khi focus trong webview

- Win App: dùng `AcceleratorKeyPressed` của controller (gọi `webview2-com`), sự kiện tới trước trang. Bảng phím app (palette `Ctrl+K`, chuyển pane, zoom...) lấy từ keymap native; trùng thì `Handled = true` và chạy action native. Không cần `header.js` bắt zoom nữa.
- Win Guest: giữ bộ chord `guest.js:83-109` nhưng đổi chỗ bắt sang `AcceleratorKeyPressed` (không phụ thuộc trang có chạy JS hay không); bỏ phần chord trong `guest.js`, giữ `F5`, `Ctrl+R`, `F12` (`guest.js:120-128`).
- `ccm:forward-key` (X25): hôm nay guest gửi chord qua `guest_ipc.rs:85` (`emit_to(owner, "ccm:forward-key", ...)`), page nhận ở `App.vue:96` (`onForwardKey`) để chạy phím tắt app khi focus đang trong Browser pane (Ctrl+K, Ctrl+Tab...). Trước P5 (Browser pane còn trong instance fallback chạy `App.vue`, `embed=app` hoặc `embed=app&chrome=none`): giữ nguyên event này, native chuyển chord bắt được ở Guest thành `ccm:forward-key` gửi vào instance fallback. Từ P5 (Browser pane native, mục 7.1): chord đi thẳng vào keymap native, không phát `ccm:forward-key` nữa; instance fallback không còn subscriber. Dòng parity `BRW-015` ở SPEC-08a P5.
- mac: menu bar đầy đủ (C10) nhận `performKeyEquivalent` trước WK cho phím có `Cmd`; phím không có trong menu (vd `Ctrl+Tab`, `Ctrl+\``) thì `NSEvent.addLocalMonitorForEvents(.keyDown)` lọc theo keymap khi first responder là WK.
- Phím đi vào trang App fallback rồi trang tự xử lý (vd palette web khi route còn web): trang không gọi lại native. Phím cần native (đóng pane, chuyển view): keymap native thắng.

## 3. Overlay native chồng vùng webview

### 3.1 Vấn đề

Win: child HWND của WebView2 luôn nằm trên surface DX11 của GPUI (`R0-digest.md` mục 7); overlay GPUI vẽ trong cùng surface nên bị webview che. GPUI Windows có nhánh DirectComposition (fork `rgpui-windows` có biến `GPUI_DISABLE_DIRECT_COMPOSITION`), nhưng child HWND windowed vẫn nằm trên visual tree của cửa sổ cha; chưa kiểm trên cặp pin WP-05.0.

mac: `WKWebView` là subview của `NSHostingView`. SwiftUI vẽ nội dung khai báo sau trong `ZStack` / `.overlay` vào layer riêng xếp trên platform view; dự đoán che được, nhưng chuột có thể vẫn rơi vào WK nếu overlay không có `contentShape`. Chưa kiểm, S5 đo.

### 3.2 So sánh

| Phương án | Cách làm | Lợi | Hại |
|---|---|---|---|
| (a) Ẩn + ảnh chụp | Trước khi overlay hiện: `capture` từng webview bị che, vẽ PNG vào đúng `WebSlot`, rồi `hide`; overlay đóng thì `show` rồi bỏ ảnh | Đúng mọi trường hợp, không phụ thuộc z-order; đã có tiền lệ (`webview.js:32`, `:43` ẩn guest khi bị che, chưa có ảnh) | Trễ 30 đến 150 ms để chụp (ước, S5 đo); trang động (video, terminal web) đứng hình trong lúc overlay mở |
| (b) Đặt tránh vùng | Overlay chọn vị trí không giao rect webview | Không trễ, không đứng hình | Chỉ dùng cho overlay nhỏ, đặt linh hoạt (toast, tooltip); palette / dialog giữa màn không tránh được |
| (c) Cửa sổ riêng | Overlay vẽ trong popup HWND (GPUI window kiểu popup, owner = main) / `NSPanel` | Không trễ, trang vẫn chạy | GPUI chưa rõ hỗ trợ popup owned + trong suốt + bóng (chưa kiểm); focus / IME giữa 2 cửa sổ; dim nền toàn cửa sổ không làm được |

### 3.3 Chọn

| Overlay | Win, chồng webview fallback | Win, chồng Browser pane (X9) | mac (nếu S5 đạt W6) | mac (nếu S5 không đạt) |
|---|---|---|---|---|
| Palette `Ctrl+K`, dialog, sheet, onboarding, tour | (a) | (c) popup HWND nếu S5.5 đạt, không thì (a) | vẽ thẳng | (a) |
| Menu ngữ cảnh, menu pane header | (c) bằng menu OS (`muda` popup, đã là cửa sổ riêng của OS) | như bên trái | `NSMenu` | `NSMenu` |
| Popover (prompt picker, queue chip, context meter) | (a) nếu giao rect webview, ngược lại vẽ thường | (c) nếu S5.5 đạt, không thì (a) | vẽ thẳng | (a) |
| Toast | (b): stack toast đặt góc không có webview; mọi góc đều có webview thì (a) chỉ cho webview ở góc đó | (b), không chỗ thì (c) | vẽ thẳng | (b) |
| Tooltip | (b): lật lên / xuống / trái / phải; không chỗ thì bỏ tooltip | (b) | vẽ thẳng | (b) |
| Kéo thả tab / pane qua vùng webview | Ẩn instance fallback trong lúc kéo (ảnh chụp có sẵn từ lần (a) gần nhất hoặc khung trống màu `surface`) | Ẩn mọi Guest trong lúc kéo, như bên trái | vẽ thẳng | như Win |

Popup HWND (c) cho Browser pane: cửa sổ GPUI owned bởi main (`WS_EX_TOOLWINDOW`, không viền, không vào taskbar), đặt trên child HWND webview, nhận focus + IME khi mở, trả focus khi đóng; dim nền toàn cửa sổ không làm được nên dialog cần dim thì vẫn (a). Ngưỡng cứng (R1A-09): Ctrl+K mở < 50 ms khi Browser pane đang hiện; đo ở S5.5 cả (a) và (c), quyết ở G0. Không đạt cả 2: ghi hạn chế cho chủ nhân duyệt trước P3.

Quy tắc cài đặt (cả 2 nền tảng, logic thuần ở `core-vm::overlay`):
1. Mỗi frame, UI có danh sách `overlay_rects` (overlay đang mở) và `web_rects` (WebSlot đang hiện). Hàm `covered(web, overlays) -> bool` giống `webview.js:21`, `:32`.
2. Webview chuyển sang bị che: nếu có ảnh < 2 s tuổi thì dùng luôn, ngược lại `capture` rồi `hide` khi có ảnh (max chờ 150 ms, quá thì `hide` luôn và vẽ màu `surface`).
3. Hết bị che: `show`, giữ ảnh thêm 1 frame để tránh nháy.
4. Webview đang có focus bị che: focus chuyển sang overlay; overlay đóng thì trả focus lại webview.

## 4. Web embed mode (thay đổi trong `apps/web`)

### 4.1 Tham số

Một instance Vue fallback duy nhất (W11, X5). Query chỉ chọn chế độ **lúc tạo**; sau đó native đổi nội dung bằng `ccm:embed-route [route]` (router nội bộ của instance), không tạo webview mới.

| Chế độ / route nội bộ | Nghĩa | Phase |
|---|---|---|
| `embed=app` | Cả app Vue như hôm nay nhưng bỏ titlebar tự vẽ, bỏ caption, bỏ chrome cửa sổ (native đã có titlebar hệ thống, C9) | P3 |
| `embed=app&chrome=none&view=workspace` (X6, Y3) | Vẫn mount **`App.vue` đầy đủ** (mọi composable dịch vụ nền `App.vue:70-117` và `useWorkspaceView.ts:48-49` chạy như hôm nay, trừ dịch vụ native đã nhận theo cờ mục 4.3). `chrome=none` chỉ ẩn chrome web: `AppHeader`, `NextShell` (rail, header), `WorkspaceFooter`, `ShareBar`, `ZoomHud`. View đầu là `workspace` (tab, pane, terminal xterm, Browser pane cũ) dưới khung native P4 | P4, đầu P5 (tới khi chuyển `embed=root`) |
| `embed=root` | Mount `app/embed/EmbedRoot.vue`: không chạy dịch vụ nền, chỉ vẽ route nội bộ. Chỉ dùng khi **mọi** dịch vụ nhóm A + B của SPEC-01 mục 13 đã có bản Rust bật (sớm nhất sau WP-08.P5.5, khi `WorkspaceService` thành bên thực thi) | P5 đến P11 |
| route `view:<id>` | Đổi `ui.view` sang 1 view chưa port (`usage`, `history`, `extensions`, `devices`, `disk`) bên trong cùng instance. Workspace web **không unmount** (giữ mount kiểu `v-show` như `App.vue:237-252` hôm nay) tới khi workspace native xong ở P5 (Y4) | P4 đến P11 |
| route `panes` | Từ P5: instance vẽ **mọi** pane web đang hiện (`file`, `changes`, `log`, `run`) cùng lúc, mỗi pane là 1 vùng đặt tuyệt đối theo rect native đưa qua props; `term` / `browser` không bao giờ đi đường này | P5 đến P9 |
| route `dialog:<id>` | Vẽ 1 dialog / sheet chưa port (modal, mỗi lúc 1 cái), chồng trên route hiện tại trong cùng instance (P4: bật cờ `ui.*Open` của `App.vue`; từ `embed=root`: `EmbedRoot` tự vẽ) | P4 đến P11 |

Một webview vẽ nhiều vùng (route `panes`, route + dialog): native tính hợp các rect vùng web đang hiện và cắt webview theo hợp đó, phần còn lại thấy view native bên dưới. Windows: `SetWindowRgn` trên child HWND của WebView2 theo hợp rect (vật lý); mac: `CALayer.mask` của container + `hitTest` chỉ nhận chuột trong vùng. Webview đặt theo bounding box các vùng. Spike S5.13. Không đạt: webview chỉ theo pane web đang focus, pane web khác hiện ảnh chụp gần nhất (cùng cơ chế (a)) tới khi được focus; state vẫn nằm trong 1 Pinia nên không mất buffer.

Luật giữ mount (Y4, R2A-05): từ P3 tới khi workspace native nhận ở P5 (WP-08.P5.5), workspace web trong instance là bên thực thi của xterm, `menu.queue`, `workspace.snapshot` và mọi action Rd (`session.*`, `ws.*`, `open_session`). Đổi route (`view:<id>`, `dialog:<id>`) hay native vẽ Monitor đè lên đều **không** unmount `WorkspaceView`: chỉ ẩn bằng CSS (`v-show`) và native cắt vùng webview theo route đang hiện; instance không còn vùng nào hiện thì cả webview `hide`, nhưng vẫn sống. Test: vitest `embedRoute.test.ts` (đổi qua 5 view, `WorkspaceView` mount đúng 1 lần, không `onUnmounted`); E2E `e2e/shell/route-keeps-workspace`: có menu Claude đang chờ, mở Usage rồi Disk, kiểm `menu.queue` vẫn tới native, MCP `open_session` vẫn trả lời, viewer PTY của xterm không đóng.

URL native tạo (Win): `{origin}/?k={key}&embed=app&chrome=none&view=workspace` (P4), `{origin}/?k={key}&embed=root` (từ P5 sau khi chuyển). Server 302 về URL không `k` + cookie (`cookie.rs:35-53`). Mac lấy URL + init script qua `ffi::web_boot(slot) -> WebBootDto` (ngoại lệ FFI có tên, SPEC-06 mục 2.1, R1A-14). Không có `slot` cho từng pane vì chỉ có 1 instance; không còn widget webview (W12) nên không có `slot` nào khác.

### 4.2 Props qua bridge

- Trang gọi `ccmDesktop.embed.props()` = kênh mới `ccm:embed-props` → `{route, view?, panes?, dialog?, args}`. `panes` là mảng `{paneKey, kind, dir, path?, rect, visible, focused}` lấy từ workspace model của `WorkspaceService` (host-core, X4).
- Đổi props / route: event `ccm:embed-props-changed {props}` và `ccm:embed-route {route}`.
- Bridge cho P4 (X6): `workspace.snapshot` (kênh `ccm:workspace-snapshot`: instance đẩy snapshot tab / pane / focus / pane đang chờ cho native vẽ chip rail, footer, inbox, tray waiting khi workspace còn ở web) và `menu.queue` (kênh `ccm:menu-queue`: hàng đợi menu Claude / Codex mà xterm trong instance nhận diện, để native vẽ queue chip, toast có nút, push choice). Mỗi lần đổi gửi delta có `rev`; native giữ bản cuối, instance chết thì đánh dấu stale. Từ G5 workspace native nên 2 kênh này bỏ.
- Không đặt dữ liệu vào URL (path user, tên project) vì URL vào lịch sử WebView2 và log.

### 4.3 Mount

- `apps/web/src/main.ts:23-26`: đọc `embedMode()` từ `core/lib/embed.ts`; `embed=app` (có hoặc không `chrome=none`) thì mount `App.vue` như cũ, `chrome=none` chỉ đặt cờ ẩn chrome; `embed=root` thì mount `app/embed/EmbedRoot.vue`.
- Chốt chặn chuyển root (Y3): `embedMode()` chỉ trả `root` khi `__ccmShell.native` có đủ khoá của **mọi** dòng nhóm A + B ở SPEC-01 mục 13; thiếu 1 khoá thì mount `App.vue` + `chrome=none` và ghi `log_line("warn", "embed", "root-blocked:<id>")`. Native cũng chỉ gửi `embed=root` khi bảng dịch vụ của nó đủ (test Rust `embed_root_requires_all_services`). Như vậy không có lúc nào dịch vụ nền tắt im lặng.
- `EmbedRoot.vue` (từ P5) dùng chung store Pinia + i18n (1 instance nên 1 Pinia, X5), gọi `connection.start()` như `App.vue:216` (view cần monitor stream qua WS `/ws`), render theo route nội bộ (bảng 4.6), nền `bg-canvas`, không `AppHeader`, `NextShell`, `WorkspaceFooter`, `CommandPalette`, `ToastHost`, `OnboardingTour`, `WhatsNewDialog`, `NextInvite`, `ShareBar`, `ZoomHud` (danh sách chrome ở `App.vue:233-272`), không cài composable dịch vụ nền nào.
- Dịch vụ nền (X3, X6, X23): `App.vue:70-117` chạy các dịch vụ always-on không gắn view (danh sách đủ ở SPEC-01 mục 13; hàng parity SVC-001 đến SVC-025 ở SPEC-08a, mỗi hàng trỏ 1 id D) (notification, badge, tray waiting, summary điện thoại + push, `ws.*` điện thoại, `session.*` Telegram, 12 tool MCP workspace, `run_*`, toast MCP, menu toast sync, push choice, Inbox, nhắc nghỉ 45 phút, nhắc báo lỗi, check update, away, resources, CI events, turn checkpoints). Không dịch vụ nào là "chưa cần". Danh sách, chủ module, nhóm A / B, WP: **SPEC-01 mục 13** (D1 đến D22, WP-01.14 đến 01.16), nguồn duy nhất (Y1); SPEC-07 không tự kê. Chúng chuyển sang Rust (`host-core` / `core-vm`) ở nhóm **P4.0**; không dùng webview ẩn `embed=services`. Suốt P4 instance chạy `App.vue` đầy đủ nên mọi dịch vụ chưa có bản Rust vẫn chạy trong page; từng dịch vụ tắt riêng bằng cờ khi native nhận.
- Cờ tắt toàn cục (X6, Y1), **tên chốt**: `__ccmShell.native.<service> = true`; bỏ mọi tên khác (`hostGlobals`...). Init script đặt object đóng băng `__ccmShell.native` với 1 khoá cho mỗi dịch vụ native đã nhận; `<service>` là giá trị cột id (camelCase) của dòng D<n> tương ứng ở SPEC-01 mục 13, không đặt id ở spec này. Helper web `nativeOwns(service)` trong `core/lib/nativeServices.ts` đọc `__ccmShell.native?.[service] === true`; mỗi composable toàn cục gọi nó lúc cài và bỏ qua nếu native đã nhận. Danh sách cố định theo build (không đổi lúc chạy). Test vitest: mỗi khoá tắt đúng 1 composable, mỗi id trong cột id của SPEC-01 mục 13 có đúng 1 composable đọc nó (danh sách đọc từ `apps/web-host/native-services.json`, WP-07.5 tạo bằng cách chép cột id của SPEC-01 mục 13; test Rust ở `host-core` so file này với bảng dịch vụ thật để không lệch); test Rust: mỗi dịch vụ P4.0 bật bản Rust thì khoá của nó có trong init script (tránh 2 nguồn badge, hoặc 0 nguồn).
- `embed=app`: shim đặt `titleBar: null` nên `App.vue:178-180` dùng nhánh không titlebar; không nối `header.js`.
- Quy tắc import: `app/embed/*` thuộc tầng `app`, được import `features/*/index.ts`; thêm luật vào `apps/web/src/importRules.test.ts`.

### 4.4 Đồng bộ theme, locale, prefs

- Lúc tạo: init script có `__ccmShell.prefs` (SPEC-02 C5) nên script theme trong `apps/web/index.html:11-110` chạy đúng từ frame đầu, không nháy.
- Lúc chạy: native đổi theme / locale / pref khác thì phát `ccm:prefs-changed {keys}` (SPEC-02 C4). `core/lib/embedSync.ts` (mới): cập nhật localStorage, phát `storage` giả, rồi với key theme (`ccm.theme`, `ccm.nextTheme`, `ccm.next.*`, `ccm.stars*`) gọi lại hàm áp attribute trên `<html>` (tách từ `index.html` sang `core/lib/themeBoot.ts` để dùng lại), với `ccm.locale` đặt `i18n.global.locale`. Store Pinia nào đọc localStorage 1 lần lúc tạo thì chưa tự cập nhật: liệt kê ở WP-07.6, mỗi store thêm `onPrefsChanged`.
- Chiều ngược: web ghi pref thì shim gửi `ccm:prefs-apply` (SPEC-02), native nhận event và vẽ lại.

### 4.5 Sự kiện điều hướng ra native

Kênh mới `ccm:embed-intent [slot, intent]`, trả `{ok}`:

| `intent.type` | Dùng khi | Native làm |
|---|---|---|
| `open-view` | Link sang view khác (`ui.setView`) | Router mở view; view đó native hay web theo bảng |
| `open-pane` | Mở file / diff / log / run / browser | `WorkspaceService` mở pane (native hoặc vùng pane web trong instance) |
| `open-dialog` | Mở dialog (vd từ Run view mở `RunConfigsDialog`) | Router dialog (native, hoặc route `dialog:<id>` trong cùng instance) |
| `close` | Dialog / sheet xong | Bỏ vùng dialog khỏi hợp rect, instance quay về route trước |
| `title` | Tiêu đề pane / dialog | Vẽ ở chrome native |
| `focus` | `next` / `prev` khi Tab ra biên | Chuyển focus native (2.8) |
| `toast` | Web muốn hiện toast | Toast native (thay `ToastHost`) |
| `size` | Dialog web đổi chiều cao nội dung | Native đổi khung |

Web: `ui.setView` và các hàm mở dialog (`ui.recapOpen = true`...) trong embed không đổi state cục bộ mà gọi intent. Cách làm ít đụng nhất: trong `EmbedRoot` watch các cờ `ui.*Open`, `ui.view`, `ui.buildClean`, `ui.sessionTools`; cờ bật thì gửi intent rồi tắt cờ. Không sửa từng chỗ gọi.

### 4.6 Bảng route embed (inventory)

View (7, `ui.ts:11`):

| View | Native ở | Embed tới khi |
|---|---|---|
| `monitor` (+ compact) | P4 | G4 |
| `workspace` | P5 (canvas native; pane con theo bảng pane) | G5 |
| `devices` | P9 | G9 |
| `extensions` | P10 | G10 |
| `usage`, `history` | P11 | G11 |
| `disk` | P11, cả treemap / sunburst port native (SPEC-08b, C9) | G11 |

Pane kind (6, `apps/web/src/features/workspace/stores/workspace.ts:72`):

| Kind | Đường |
|---|---|
| `term` | Native từ P5 (SPEC-03); trước P5 nằm trong instance fallback (`embed=app` P3, `embed=app&chrome=none` P4) |
| `browser` | Guest `WebHost` + toolbar native từ P5 (mục 7.1); trước P5 nằm trong instance fallback |
| `file` | Vùng pane trong route `panes` từ P5, native P6; Layout / Flutter preview port native ở P9 (SPEC-08b phương án B, C3) |
| `changes` | Vùng pane P5, native P7 |
| `log` | Vùng pane P5, native **P7** (X18, theo SPEC-08a) |
| `run` | Vùng pane P5, native P9 |

Dialog: 44 file `*Dialog.vue` (rg 09/12) cộng 4 component dạng dialog không mang hậu tố `Dialog` mà SPEC-08a liệt kê (`workspace/components/ProjectSwitcher.vue`, `git/components/WorktreeCleanup.vue`, `git/components/WorktreeCompare.vue`, `git/components/DiscardConfirm.vue`). Phase theo SPEC-08a mục 0.1 (X18):

| Phase native | Dialog |
|---|---|
| P5 | `CloseConfirm`, `Layouts`, `ProjectPicker`, `ProjectSwitcher`, `AgentChoice` |
| P6 | `CreateEntry` |
| P7 | `TextCompare`, `IssueOpen`, `LocalHistory`, `NewBranch`, `PrCreate`, `PrMerge`, `Push`, `Stash`, `WorktreeSweep`, `WorktreeCleanup`, `WorktreeCompare`, `DiscardConfirm` |
| P8 | `Chat`, `ContextSources`, `PermAdvisor`, `SecretGuard` |
| P9 | `ApkSize`, `EnvCheck`, `I18nScan`, `LibUpdates`, `ReleaseCheck`, `RunClose`, `RunConfigs`, `RunHistory`, `RunShots`, `RunToolchain`, `Scripts`, `Strings`, `DeviceAppData`, `DeviceCapture`, `DeviceFiles`, `DevicePerf`, `DeviceUiTest` |
| P10 | `TelegramLink`, `Update`, `WhatsNew`, `Shortcuts` |
| P11 | `BuildClean`, `Recap`, `Resources`, `Diagnostics`, `DevTools` |

Cộng 5 + 1 + 12 + 4 + 17 + 4 + 5 = 48 (44 `*Dialog.vue` + 4). Sheet / popover (~5 sheet, ~10 popover, `R0-digest.md` mục 6) và Settings 10 trang (`core/lib/uiTypes.ts:13`, X26) dùng route `dialog:<id>` cùng cơ chế; danh sách id ở `apps/web/src/app/embed/routes.ts`, test kiểm mọi `*Dialog.vue` và 4 component trên có id hoặc nằm trong danh sách "đã native". SPEC-08a là nguồn phase; lệch thì theo SPEC-08a.

### 4.7 Gỡ dần

1. Mỗi WP port xong: thêm id vào `NATIVE_ROUTES` (mục 5.1); route web vẫn còn trong bundle để override `forceWeb` dùng được.
2. Sau cổng G kế tiếp + 2 bản phát hành không có lỗi mở bằng `forceWeb` cho route đó (trước G5: 2 bản Preview; từ G5 kênh Preview dừng, C13, nên đếm 2 bản chính P6 đến P11, `forceWeb` chỉ còn ở build debug): xoá route khỏi `routes.ts`, xoá component nếu không còn ai import (`importRules.test.ts` + `vue-tsc` báo).
3. P12: xoá `embed=app`, `chrome=none`, `embed=root`, route nội bộ `view:` / `panes` / `dialog:`, `EmbedRoot.vue`; không còn bundle web nào trong app (bỏ `widgets.html`, C3, C9); chỉ Browser pane còn là webview.

### 4.8 Cấu hình màn từng phase (R1A-06)

| Phase | Native | Instance Vue fallback (1 cái) | Webview riêng | Ai trả lời ask (`WorkspaceService` thực thi) | Dịch vụ nền |
|---|---|---|---|---|---|
| P3 | titlebar, tray, menu (mac), cửa sổ | `embed=app`, cả app có chrome web | không | page (như hôm nay) | page |
| P4 | `ShellFrame` (rail, header, footer), Monitor, compact | `embed=app&chrome=none`: `App.vue` đầy đủ, view `workspace` luôn mount, route `view:<id>` / `dialog:<id>` cho phần chưa port | không | page cho action workspace; native cho action đã có nguồn Rust (bảng định tuyến mục 5.3) | Nhóm A của SPEC-01 mục 13 bật Rust trong P4.0, cờ `__ccmShell.native.<id>` tắt bản web tương ứng; nhóm B code ở P4.0 nhưng page vẫn chạy |
| P5 trước WP-08.P5.5 | + canvas workspace, terminal, Browser pane | vẫn `embed=app&chrome=none` (workspace web còn mount tới khi workspace native nhận) | Browser pane (Guest) | page cho action workspace chưa native | A: Rust; B: page |
| P5 sau WP-08.P5.5 | + 38 action do `WorkspaceService` thực thi (bật ở WP-01.18, code ở WP-01.14) | chuyển `embed=root`: route `panes` (file, changes, log, run) + view / dialog chưa port | Browser pane (Guest) | native | Rust (A + B đủ là điều kiện chuyển `embed=root`, mục 4.3) |
| P6 đến P11 | + từng nhóm theo SPEC-08a / 08b | `embed=root`, còn lại các vùng chưa port | Browser pane | native | Rust |
| P12 | toàn bộ | không | Browser pane | native | Rust |

## 5. Bridge `window.ccmDesktop` không có Tauri

### 5.1 `gen-desk-shim.mjs` target mới

- Thêm cờ `--target=tauri|native` (mặc định `tauri`, `--check` kiểm cả 2). Target `native` ghi `apps/shell/src/shim-native.js`; P3 dời file sinh ra sang `apps/web-host/shim-native.js` (crate / thư mục dùng chung cho `apps/win` qua `include_str!` và `apps/mac` qua resource).
- Chuỗi `ELECTRON` (`gen-desk-shim.mjs:11-78`) tách thành `TRANSPORT_TAURI` và `TRANSPORT_NATIVE`; `contextBridge`, `webUtils`, `ipcRenderer` giữ cùng giao diện nên `preload.ts` không đổi.
- Giữ kiểm "không còn comment trong shim" (`gen-desk-shim.mjs:103`).

Transport native (rút gọn, không comment):

```js
const B = window.__ccmBridge
const call = (channel, args) => B.call(channel, args)
const BINARY = new Set(['ccm:capture-rect'])
const bytes = (v) => (typeof v === 'string' ? Uint8Array.from(atob(v), (c) => c.charCodeAt(0)) : v)
export const ipcRenderer = {
  invoke: (channel, ...args) => (BINARY.has(channel) ? call(channel, args).then(bytes) : call(channel, args)),
  send: (channel, ...args) => void call(channel, args).catch(() => undefined),
  sendSync: (channel) => (Object.hasOwn(__ccmShell.sync, channel) ? __ccmShell.sync[channel] : null),
  on: (channel, listener) => B.on(channel, listener),
  removeListener: (channel, listener) => B.off(channel, listener),
}
```

`__ccmBridge` (nằm trong init script, trước shim):

```js
const pending = new Map()
const subs = new Map()
let seq = 0
const tok = __ccmShell.bridge
const post = __ccmShell.platform === 'darwin'
  ? (m) => window.webkit.messageHandlers.ccm.postMessage(m)
  : (m) => Promise.resolve(window.ipc.postMessage(JSON.stringify(m)))
window.__ccmBridge = Object.freeze({
  call(ch, args) {
    if (__ccmShell.platform === 'darwin') return post({ t: tok, ch, args }).then((r) => (r && r.ok ? r.v : Promise.reject(new Error(r ? r.e : 'denied'))))
    const id = ++seq
    return new Promise((res, rej) => {
      pending.set(id, [res, rej])
      post({ t: tok, id, ch, args })
    })
  },
  r(id, ok, v) {
    const p = pending.get(id)
    if (!p) return
    pending.delete(id)
    ok ? p[0](v) : p[1](new Error(v))
  },
  e(batch) {
    for (const [ch, payload] of batch) for (const fn of subs.get(ch) ?? []) fn({}, payload)
  },
  on(ch, fn) {
    if (!subs.has(ch)) subs.set(ch, new Set())
    subs.get(ch).add(fn)
  },
  off(ch, fn) {
    subs.get(ch)?.delete(fn)
  },
})
```

### 5.2 Đường đi

| Bước | Windows (wry) | macOS (WK) |
|---|---|---|
| Đăng ký | `with_ipc_handler` | `addScriptMessageHandler(_:contentWorld: .page, name: "ccm")` dạng `WKScriptMessageHandlerWithReply` (macOS 11+) |
| Kiểm nguồn | URL request của ipc = app origin; chỉ main frame (init script chỉ main frame: `with_initialization_script_for_main_only(.., true)`); `t` = bridge token | `message.frameInfo.isMainFrame`, `securityOrigin` = app origin, `t` = token |
| Gọi | Parse JSON trên UI thread, đẩy job sang host-rt `spawn_blocking` → `host_core::ipc::dispatch(core, CallerPage::…, ch, args)` hoặc kênh vỏ (mục 5.4) | Swift gọi `ffi_swift::ipc_dispatch(page, ch, argsJson)` async |
| Trả | Hop về UI thread: `evaluate_script("__ccmBridge.r(id,ok,json)")` | `replyHandler(["ok": true, "v": value], nil)`; lỗi trả `["ok": false, "e": text]` (không dùng `errorMessage` để giữ chuỗi lỗi cũ) |
| Push event | Gom theo T7 (SPEC-00): max 60 lần/s, mỗi lần 1 `evaluate_script("__ccmBridge.e([...])")`; event khẩn (`ccm:orrery`, menu, attention) flush ngay | `callAsyncJavaScript("__ccmBridge.e(b)", arguments: ["b": batch], in: nil, in: .page)`: tham số truyền kiểu có cấu trúc, không ghép chuỗi JS |
| Binary | base64 như hôm nay (`ccm:capture-rect`) | như Win |

JSON ghép vào `evaluate_script` dùng `serde_json::to_string` (đã escape `</script>` không cần vì không vào HTML; U+2028 / U+2029 hợp lệ trong JS từ ES2019).

### 5.3 Ask / reply

- Một `WorkspaceService` Rust duy nhất trong `host-core` nhận mọi ask (38 action `handleOrrery`: MCP, `ws.*` điện thoại, `session.*` Telegram, deep link, tray; X4). Trước P5 page Vue vẫn là bên thực thi như hôm nay: `WorkspaceService` chuyển action sang instance fallback qua `ccm:orrery` / `ccm:focus` / `ccm:editor-save-all` (`R0-digest.md` mục 2.1, `preload.ts:77-121`), trang trả qua `ccm:orrery-reply`. Từ P5 `WorkspaceService` tự thực thi trên workspace model của `core-vm`, UI chỉ cài `UiEffects` (focus, reveal pane, mở dialog native).
- Định tuyến theo **action**, không theo phase cứng (R1B-04): `RoutedWorkspace` của `host-core` (SPEC-01 mục 5.3) cài `WorkspaceHost`, giữ bảng `action -> native | page` sinh từ `NATIVE_ROUTES` + danh sách dịch vụ P4.0 đã xong (ví dụ `run.app/status/log` chuyển sang Desk run manager sớm, `who_is_editing` sang `core-desk` git, chỉ `session.*`, `workspace.show` cần workspace model). Test L0 `workspace_routing_matrix` cho từng phase P3 đến P11: mỗi action có đúng 1 bên thực thi.
- Instance fallback mang `CallerPage::Main` (1 instance nên không có nhập nhằng ai trả lời); Guest không bao giờ trả lời ask (giữ quy tắc `ccm.rs:119-121`). Từ P5, `ccm:orrery-reply` của action đã native bị bỏ.
- `ccm:editor-save-all` / `ccm:editor-dirty`: chỉ hỏi instance fallback (P3 đến P5) và editor native (từ P6); `WorkspaceService` gộp 2 nguồn khi thoát (R1A-05 ý 3).
- Instance fallback đang giữ ask, editor dirty, terminal xterm (P3, P4) hoặc dịch vụ nền chưa chuyển thì **không bao giờ bị huỷ** (mục 6.3).

### 5.4 Kênh vỏ (không vào `ipc::dispatch`)

| Kênh | Native làm |
|---|---|
| `shell:window`, `ccm:window` | Bỏ qua (titlebar hệ thống, C9); `ccm:window "state"` trả `false` |
| `ccm:zoom` | Zoom app (2.7) |
| `ccm:window-bg` | Bỏ qua (nền do theme native) |
| `shell:guest`, `ccm:capture-guest` | Chỉ trong instance fallback trước P5: Guest `WebHost` đặt theo rect gửi từ `webview.js` (giữ cơ chế `webview.js` + `guest.rs` hiện tại, đổi `window.add_child` thành `WebHost::create` với rect cộng offset slot) |
| `ccm:capture-rect` | `WebHost::capture(slot)` + cắt theo `shot.rs:12-24` (rect tính trong webview đó) |
| `ccm:drop-paths` | mac: đọc pasteboard kéo bằng Swift (port `drop_paths.rs:114-136`); Win: giữ đường `postMessageWithAdditionalObjects` vì wry vẫn có `window.chrome.webview`, thêm handler `WebMessageReceived` thứ 2 qua controller (port `drop_paths.rs:24-79`) |
| `ccm:embed-props`, `ccm:embed-intent`, `ccm:embed-route` | Router (mục 4.1, 4.2, 4.5) |
| `ccm:workspace-snapshot`, `ccm:menu-queue` | Bridge P4 (mục 4.2), native giữ bản cuối theo `rev` |

Test: mọi kênh trong `shim-native.js` có người nhận (`ipc::handles`, bảng vỏ, `Desk::channels`), mở rộng test SPEC-01 mục 7.

### 5.5 Auth

- Lớp 1: chỉ app origin (`http://127.0.0.1:<port>`) + main frame.
- Lớp 2: bridge token 32 byte ngẫu nhiên mỗi lần chạy, chỉ nằm trong init script main frame của App; Guest không có token và không có handler `ccm` (Guest dùng handler `guest` riêng, chỉ nhận 6 loại như `guest_ipc.rs:74-90`).
- Lớp 3: HTTP / WS của trang vẫn dùng cookie `ccm_app` như hôm nay; app key không vào init script.
- Mac: URL có `k` và init script có bridge token được Rust dựng, sang Swift qua `WebBootDto` mờ (ngoại lệ FFI có tên, không log, test `no_secret` có allowlist; SPEC-06 mục 2.1, R1A-14). Phương án thay: Rust đặt cookie `ccm_app` vào `WKHTTPCookieStore` để URL không mang key.
- Win: `window.ipc` có trong mọi trang Guest (trang web ngoài). Handler Guest kiểm nhãn webview là Guest và chỉ nhận `{kind, data}` của guest; message có `ch` bị bỏ. mac: handler `guest` gắn ở `WKContentWorld(name: "orrery-guest")` riêng, trang ngoài không gọi được (cải thiện so với hôm nay).

## 6. Router strangler

### 6.1 Bảng route

```rust
pub enum RouteId { View(ViewId), Pane(PaneKind), Dialog(&'static str) }

pub enum Renderer { Native, Web }

pub struct RouteTable {
    pub native: &'static [RouteId],
}

pub fn renderer(route: &RouteId, table: &RouteTable, force_web: &[String], preview: bool) -> Renderer;
```

- `native`: hằng theo build, sinh từ `apps/web-host/routes.json` (1 file chung cho Win, mac, web test). Route chỉ vào `native` khi WP của nó qua cổng.
- Không còn nhóm `keep_web` (C3, C9): mọi route đều có đích native; chỉ Browser pane là webview lâu dài nhưng nó là pane `browser`, không phải route web.
- `force_web`: pref `ccm.native.forceWeb` (mảng id). Chỉ đọc khi `preview == true` (tới G5) hoặc build debug; bản chính bỏ qua để không giữ 2 đường mãi. Từ G5 kênh Preview dừng (C13) nên trên máy chủ nhân `forceWeb` chỉ còn ở build debug.
- Hàm thuần ở `core-vm::router`, test bảng chân trị; mac gọi qua `ffi-swift`.
- UI (chỉ bản Preview tới G5 và build debug): Settings > Preview "Dùng bản web cho" (danh sách route đã native, mỗi dòng 1 switch) + lệnh palette "Mở bản web của màn này". Đổi switch thì route đó dựng lại ngay, không khởi động lại app.

### 6.2 Chèn vùng webview vào layout

- GPUI: element `WebSlot { region, route }` cho mỗi vùng web (view, từng pane web, dialog). `prepaint` lấy `bounds` (logic); cuối frame `WebPool` gom mọi `WebSlot` đã paint của instance fallback, tính bounding box + hợp rect, gọi `WebHost::place` + đặt vùng cắt (mục 4.1) và đẩy `ccm:embed-props-changed {panes}` khi rect pane đổi. Không còn `WebSlot` nào được paint thì `hide`. Nền slot vẽ màu `surface` + ảnh chụp nếu có (mục 3.3).
- SwiftUI: `WebSlotView(region:)` là `NSViewRepresentable`; các region của instance fallback báo frame lên `WebPool`, `WebPool` đặt `WKWebView` duy nhất vào container theo bounding box, mask theo hợp rect. `onDisappear` gọi `pool.release(region)`.
- Thứ tự lớp: slot web nằm dưới mọi overlay theo quy tắc mục 3.

### 6.3 Lifecycle và RAM

| Quy tắc | Giá trị đề xuất | Đo ở |
|---|---|---|
| Tạo instance fallback | lúc khởi động từ P3 tới khi chuyển `embed=root` ở P5 (nó chạy workspace + dịch vụ nền); sau đó khi vùng web đầu tiên được mở | |
| Số instance Vue fallback | **max 1** (X5). Không có pool / LRU cho app Vue | S5, G3 |
| Instance ẩn (không vùng nào hiện) | Win `set_memory_usage_level(Low)` ngay khi ẩn; `TrySuspend` sau 30 s chỉ khi không giữ gì ở dòng dưới (chưa kiểm số hiệu interface) | S5 |
| Huỷ instance | **chỉ áp khi instance không còn là bên thực thi** (sau khi chuyển `embed=root` ở P5, R2A-27); trước đó không bao giờ huỷ. Sau P5: ẩn > 5 phút **và** không còn editor dirty, ask đang chờ, run đang chạy trong pane web (R1A-05, R1B-04). Soak ẩn cửa sổ 8 giờ không được làm tắt dịch vụ nào | G3 |
| Browser pane | Webview riêng, không chạy Vue; tab ẩn > 10 phút thì suspend, không huỷ | G5 |

Test (định nghĩa, lịch chạy và số tool theo SPEC-09 mục 4.9, nguồn duy nhất; spec này không tự ghi số khác, Y10, R2B-04): E2E `mcp-tools-matrix` gọi đủ **25 tool** của `tools.json` sau khi kích điều kiện ẩn bằng lệnh bridge (`app op:"evict"` / đồng hồ giả, R2B-06; chờ thật 10 phút chỉ ở G5, G12), chạy **từ G3 trở đi ở mọi cổng**; `qa-remote` (host thật + điện thoại giả, Y8) cùng lịch. Test E2E 2 nguồn cùng ghi 1 key prefs (instance + native) thì giá trị cuối đúng theo `rev` theo từng key (SPEC-02, Y12).

Đo RAM mỗi webview:
- Win: `ICoreWebView2Environment::GetProcessInfos` (qua `webview2-com`, chưa kiểm phiên bản interface) liệt kê browser / renderer / GPU; renderer gắn webview qua `ICoreWebView2::BrowserProcessId` + frame info (chưa kiểm). Tối thiểu: tổng private bytes mọi process WebView2 của env, ghi theo số webview đang sống.
- mac: WebContent là XPC service, không phải process con; đếm process `com.apple.WebKit.WebContent` có responsible pid = app (API `responsibility_*` private, chưa kiểm). Tối thiểu: `footprint` tổng trước / sau khi tạo webview trong S5.
- Xuất số qua E2E bridge (`web.stats` → `[{slot, route, kind, hidden_ms, rss_mb?}]`) và trang Diagnostics native. Số này là số **B** của định nghĩa RAM chung SPEC-09 mục 6.1 (X7): tính riêng khi có webview mở, không cộng vào ngưỡng process app.

## 7. Webview giữ lâu dài: chỉ Browser pane

Sau C3 + C9 chỉ **Browser pane** còn là webview lâu dài. Instance Vue fallback của strangler giữ tạm tới P12 (V1-2, mục 4.7), không phải webview lâu dài.

### 7.1 Browser pane

- Browser pane là webview riêng, không chạy app Vue (X5). Overlay chồng nó theo cột "Browser pane" mục 3.3 (popup HWND trên Windows nếu S5.5 đạt, X9). Chord khi focus trong trang: mục 2.9 (`ccm:forward-key`, X25).
- Port `guest.rs` + `guest_ipc.rs` + `guest.js` sang `apps/win/src/features/browser/host.rs` và `apps/mac/Sources/WebHost/BrowserHost.swift`; logic thuần (`web_url`, `is_loopback`, `parse_place`, `clean_zoom`, `exec_script`, `console_payload`, `favicons`, `chord`; `guest.rs:50-76`, `:234-238`, `guest_ipc.rs:11-57`) dời vào `host_core::web::guest` cùng test hiện có (`guest.rs:337-390`, `guest_ipc.rs:98-122`).
- Toolbar native (port `BrowserToolbar.vue`, 294 dòng): back / forward / reload / stop, ô URL, zoom, thiết bị giả lập (`device`, `rotated`, `BrowserPane.vue:93-95`), console, chụp gửi agent, chọn phần tử gửi agent, devtools.
- Chọn phần tử: giữ `pickerScript` của web (chuỗi JS) chạy qua `exec_js`; dời chuỗi sang file `.js` dùng chung `apps/web-host/picker.js`.
- Chụp gửi agent: `capture` → clipboard PNG (`shot.rs:35-42`) → pane terminal paste như `BrowserPane.vue:294-310`.
- Nhiều tab: mỗi tab 1 `WebId`; tab ẩn thì `hide` + suspend; đổi tab không tạo lại.
- Trang file local (`PreviewTarget`, `BrowserPane.vue:82`): giữ preview server (`preview_serve.rs`, token theo root, `preview_serve.rs:200-243`) như hôm nay, URL `http://127.0.0.1:<preview port>/<token>/...`.
- Devtools: chỉ khi `devtools_allowed()` như `guest.rs:259-271`.

### 7.2 Layout preview và Flutter preview: port native (C3)

- Không còn webview. Chủ nhân chốt port native (ANSWERS-R3 C3): SPEC-08b P9 chỉ còn phương án B; Layout PNG vẫn lấy từ preview server qua `layout.urlFor` (`ipc_render.rs:51-53`, `:145`), vẽ bằng ảnh + cây native; Flutter preview là danh sách + điều khiển `fwp*` native (`FlutterPreviewPanel.vue:101-145`).
- Trước P9 hai màn này nằm trong instance Vue fallback như mọi pane `file` chưa port (route `panes`), không có webview riêng.
- Ngân sách RAM (SPEC-09 mục 6.1) bỏ phần webview preview.

### 7.3 Disk treemap / sunburst: port native (C9)

- Không còn webview. Chủ nhân chốt "làm native hết" (ANSWERS-R3 C9): treemap / sunburst vẽ native ở SPEC-08b P11 (GPUI canvas trên Windows, SwiftUI `Canvas` trên mac), dùng logic thuần dời từ `features/disk/lib/{treemap,sunburst,diskMap}.ts` sang Rust (`core-vm`) để 2 nền tảng dùng chung.
- Trước P11 view Disk nằm trong instance Vue fallback (route `view:disk`), không có webview riêng.

### 7.4 Chụp ảnh webview

- Giữ 2 kênh web dùng: `ccm:capture-guest` (chụp Guest vào clipboard, `shot.rs:35-42`), `ccm:capture-rect` (chụp vùng trong webview gọi, `shot.rs:12-24`).
- Native thêm `ui_api::web::capture(slot) -> Png` cho E2E bridge và cho tính năng sau này; MCP / Telegram hiện không chụp webview (mục 1) nên không có việc riêng.
- Chụp cả cửa sổ (native + webview) cho E2E snapshot: ghép ảnh native tự vẽ + `capture` từng slot theo rect; không dùng chụp màn hình OS (mac 15 cần quyền Screen Recording).

## 8. Spike S5

Repo `spikes/native/s5-webview/` gồm `win/` (GPUI theo cặp pin WP-05.0 `GPUI_PIN.md` + wry) và `mac/` (SwiftUI app macOS 15). Trang thử: `apps/web/dist` thật chạy qua `orrery-core serve --dev`, cộng 1 trang động (video + `requestAnimationFrame` đếm frame) và 1 trang web ngoài.

| # | Kịch bản | Đạt khi |
|---|---|---|
| S5.1 | Tạo 1 webview App con, kéo resize cửa sổ liên tục 10 s, kéo splitter giữa vùng native và webview | Không thấy khung trắng / đen > 1 frame; webview bám rect lệch ≤ 1 px vật lý; CPU UI < 30% 1 nhân lúc kéo |
| S5.2 | Ẩn / hiện 100 lần (đổi tab) | Không nháy; `show` tới frame đầu có nội dung ≤ 16 ms (đo bằng E2E chụp liên tiếp hoặc `PerformanceObserver` trong trang) |
| S5.3 | Mở overlay giữa màn (palette giả) chồng webview, cách (a) | Ảnh chụp tới lúc ẩn ≤ 150 ms ở 4K, không thấy webview "thủng" qua overlay; đóng overlay trả trang về đúng trạng thái |
| S5.4 | mac: overlay SwiftUI vẽ thẳng lên WKWebView (W6) | Overlay hiện trên trang, click vào overlay không lọt xuống trang, cuộn trên overlay không cuộn trang |
| S5.5 | Win: overlay trên Browser pane đo **cả 2 cách** (X9): (a) ẩn + ảnh chụp và (c) popup HWND GPUI owned (palette, popover, dialog không dim) | Có số cho cả 2. (c) đạt khi: Ctrl+K mở < 50 ms lúc Browser pane hiện, trang không đứng hình, IME Telex gõ được trong popup, focus trả đúng chỗ, không lộ viền / nháy. (c) đạt thì Browser pane dùng (c); không đạt cả 2 thì ghi hạn chế cho chủ nhân duyệt trước P3 |
| S5.6 | Focus: Tab từ ô native vào trang, Tab ra khỏi trang; click qua lại 50 lần | Focus luôn đúng 1 chỗ, IME Telex gõ được ở cả 2 bên không mất ký tự |
| S5.7 | Phím tắt: `Ctrl+K` / `Cmd+K`, `Ctrl+Tab`, zoom khi focus trong trang App và trong Guest | Action native chạy, trang không nhận phím đó |
| S5.8 | Bridge: 10 000 `invoke` nối tiếp + 2 000 event/s trong 10 s | p50 round trip ≤ 1 ms, p99 ≤ 5 ms; event không mất, đúng thứ tự; CPU < 10% 1 nhân lúc 200 event/s |
| S5.9 | DPI: kéo cửa sổ giữa màn 100% và 150% (Win), Retina và màn ngoài 1x (mac) | Trang nét, rect đúng, không phải tải lại |
| S5.10 | RAM: 1 webview App (max 1 theo W11) + 1, 3 Guest; ẩn 5 phút; huỷ | Ghi số; 1 webview App ≤ 150 MB tổng tăng; sau `destroy` trả lại ≥ 80% |
| S5.11 | Crash: kill renderer (Win: Task Manager; mac: `kill` WebContent) | Event `Crashed` tới, lớp lỗi hiện, tải lại được |
| S5.12 | Profile: mở profile `shell-webview` của bản 4.1.x thật (bản sao) | Đọc được `localStorage['ccm.theme']` của origin `127.0.0.1:4317` |
| S5.13 | 1 instance vẽ nhiều vùng (mục 4.1): 3 vùng pane web + 1 dialog web, xen giữa là pane native; kéo splitter, đổi tab | Win `SetWindowRgn` / mac mask + `hitTest`: vùng native giữa các pane không bị webview che, chuột ngoài vùng tới native, không nháy khi đổi vùng, đổi vùng ≤ 1 frame. Không đạt thì dùng phương án "webview theo pane đang focus + ảnh chụp" |
| S5.14 | Cờ `__ccmShell.native.<id của D2>` (badge, id theo SPEC-01 mục 13): bật badge native, instance fallback chạy `App.vue` + `chrome=none` không cập nhật badge | Đúng 1 nguồn badge / tray waiting / notification |

Chủ spike S5 là WP-07.0 (Z3, cả Win và mac); kết quả, số đo và dòng chủ nhân duyệt ghi ở `spikes/native/s5-webview/REPORT.md`. G0 cho S5: S5.1 đến S5.3, S5.5, S5.6 đến S5.8, S5.12, S5.13 đạt (hoặc có phương án được duyệt) trên cả 2 nền tảng. S5.4 không đạt thì mac dùng (a). S5.3 không đạt trên Win thì dừng, đưa chủ nhân chọn giữa Visual hosting (mục 2.1) và (b) cho mọi overlay.

## 9. Gói việc

Ký hiệu cỡ: S ≤ 300 dòng đổi, M ≤ 1 000, L > 1 000. Mọi WP: không comment trong code (rule chủ nhân; giao subagent phải ghi rule này trong prompt), cập nhật `.code_index/`, không build bản phát hành để verify.

Cột chuẩn (RESOLUTIONS-R3 Z4): `phase` theo PLAN mục 4; `máy`: `win` = máy Windows, `mac` = máy Mac, `any` = máy nào cũng được (Rust chung, web), `win, mac` = 2 nửa, mỗi nửa làm trên máy của nó, 2 nửa được lệch nhau max 1 phase (ANSWERS-R3 C34), WP đóng khi cả 2 nửa xong. Cột `xong khi` tách 2 dòng (Z2): **Agent tự kiểm** là lệnh agent tự chạy và đọc kết quả (Vitest, typecheck, `cargo test -p`, `#[gpui::test]`, `xcodebuild test`), chỉ chạy đúng lệnh ghi trong ô; **Cổng kiểm** là E2E, app mở được, QA tay, đo, chạy khi đóng cổng theo SPEC-09. Ký hiệu: `xcodebuild test <Target>` như SPEC-06 mục 10.1; `cargo test apps/win` = `cargo test --locked -j 4` trong `apps/win` (chỉ chạy trên máy Windows). Agent được tự build debug / QA và chạy E2E nhóm của WP mình trong giới hạn 90% CPU / RAM (ANSWERS-R3 C31, riêng dự án này); không build phát hành, không ký. Ô `phụ thuộc` chỉ chứa id WP hoặc cổng `G<n>`.

| id | phase | máy | tên | file chạm | bước | test | xong khi (agent / cổng) | phụ thuộc | size |
|---|---|---|---|---|---|---|---|---|---|
| 07.0 | P0 | win, mac | Spike S5 (chủ duy nhất S5, Z3) | `spikes/native/s5-webview/{win,mac}/**`, `spikes/native/s5-webview/REPORT.md` | 1. Dựng `win/` (GPUI theo cặp pin WP-05.0 `GPUI_PIN.md` + wry) và `mac/` (SwiftUI macOS 15). 2. Chạy 14 kịch bản mục 8 trên cả 2 nền tảng, cộng phần Windows SPEC-05 mục 9.4 và phần mac SPEC-06 mục 7.4. 3. Ghi số, ảnh, kết luận từng kịch bản vào `REPORT.md` (bỏ `research/S5-result.md`, R3-10) | script đo trong spike ghi `s5-win.csv`, `s5-mac.csv` (round trip bridge, thời gian `show`, RAM, CPU lúc kéo); ảnh chụp liên tiếp cho S5.1 đến S5.3; QA tay S5.6 (IME Telex) | **Agent tự kiểm:** nửa Win `cargo test --locked -j 4` trong `s5-webview/win` xanh (máy Windows); nửa mac `xcodebuild test` project `s5-webview/mac` xanh; REPORT đủ 14 dòng x 2 nền tảng có số.<br>**Cổng kiểm (G0):** S5.1 đến S5.3, S5.5 đến S5.8, S5.12, S5.13 đạt trên cả 2 nền tảng, hoặc chủ nhân ghi "duyệt" phương án thay trong REPORT | WP-05.0 | M |
| 07.1 | P3 | any | Logic thuần dùng chung | `apps/core/crates/host-core/src/web/{nav,guest}.rs`, `apps/core/crates/core-vm/src/{overlay,router}.rs` | Dời hàm thuần của `guest.rs`, `guest_ipc.rs` + test; viết `allow_nav`, `covered`, `renderer` | test dời + bảng chân trị mới cho `allow_nav`, `covered`, `renderer` | **Agent tự kiểm:** `cargo test -p host-core -j 4` và `cargo test -p core-vm -j 4` xanh; `cargo test --locked -j 4` trong `apps/shell` xanh (shell gọi bản dời, không đổi hành vi).<br>**Cổng kiểm:** không có riêng; đi cùng smoke G3 | WP-01.11 | S |
| 07.2 | P3 | win | `WebHost` Windows | `apps/win/src/app/web/{host,pool,slot,region}.rs` | Trait + cài wry `build_as_child`; capture / history / accelerator / process failed qua controller; `WebSlot` element; 1 instance fallback + vùng cắt `SetWindowRgn`; luật không huỷ mục 6.3 | `#[gpui::test]` cho pool + slot + hợp rect; S5 kịch bản 1, 2, 9, 13 trong app thật | **Agent tự kiểm:** `cargo test apps/win` xanh (pool, slot, hợp rect).<br>**Cổng kiểm (G3):** tạo / đặt / ẩn chạy trong app thật; không leak HWND sau 100 vòng; không bao giờ có 2 instance Vue; S5 kịch bản 1, 2, 9, 13 đạt | WP-07.0, WP-07.1, WP-05.3 | L |
| 07.3 | P3 | mac | `WebHost` macOS | `apps/mac/Sources/WebHost/{WebHost,WebPool,WebSlotView}.swift`, `apps/core/crates/ffi-swift` (nav, router, token), `apps/mac/Tests/WebHostTests/*` | Protocol + cài WKWebView; pool; representable | `WebHostTests` cho pool; XCUITest mở / đóng 50 lần | **Agent tự kiểm:** `cargo test -p ffi-swift -j 4` xanh; `xcodebuild test WebHostTests` xanh.<br>**Cổng kiểm (G3):** XCUITest mở / đóng 50 lần không rò process WebContent; không bao giờ có 2 instance Vue | WP-07.0, WP-07.1, WP-06.1, WP-06.2 | L |
| 07.4 | P3 | win, mac | Shim native + bridge | `scripts/gen-desk-shim.mjs`, `apps/web-host/{bridge.js,shim-native.js}`, `apps/win/src/app/web/bridge.rs`, `apps/mac/Sources/WebHost/Bridge.swift`, `apps/core/crates/ffi-swift/src/ipc.rs` | Tách transport; init script có `bridge` token + prefs (SPEC-02 C5); handler ipc / WK reply; gom event 60/s; kênh vỏ mục 5.4 | `node scripts/gen-desk-shim.mjs --check`; test Rust: token sai / origin sai / subframe bị từ chối; test mọi kênh có người nhận | **Agent tự kiểm:** `node scripts/gen-desk-shim.mjs --check` xanh; `cargo test -p host-core -j 4` và `cargo test -p ffi-swift -j 4` xanh (token, origin, subframe, mọi kênh có người nhận); nửa Win thêm `cargo test apps/win`.<br>**Cổng kiểm (G3):** `embed=app` chạy đủ tính năng trong app native thật; smoke E2E qua E2E bridge xanh trên cả 2 nền tảng | WP-07.2, WP-07.3, WP-01.11, WP-02.5 | M |
| 07.5 | P3 | any | Embed mode + router nội bộ + cờ dịch vụ | `apps/web/src/main.ts`, `apps/web/src/core/lib/{embed,nativeServices}.ts`, `apps/web/src/app/embed/{EmbedRoot.vue,routes.ts}`, `apps/web-host/native-services.json`, composable toàn cục ở `App.vue:70-117`, `apps/web/src/importRules.test.ts` | Parse query; `embed=app` bỏ titlebar; `embed=app&chrome=none&view=workspace` (P4: `App.vue` đầy đủ, chỉ ẩn chrome); `embed=root` có chốt chặn đủ khoá (mục 4.3); route nội bộ `view:` / `dialog:` (P4, workspace luôn mount) và `panes` (từ `embed=root`) qua `ccm:embed-route`; bridge `workspace.snapshot`, `menu.queue`; `nativeOwns(id)` trong mọi composable toàn cục, id theo cột id SPEC-01 mục 13; intent watcher | Vitest `embed.test.ts` (chốt chặn `root`), `embedRoute.test.ts` (đổi view không unmount workspace), `routes.test.ts` (mọi `*Dialog.vue` + 4 component mục 4.6 có id), `nativeServices.test.ts` (mỗi id tắt đúng 1 composable, mỗi id D có composable); E2E `e2e/shell/route-keeps-workspace`, `e2e/shell/services-always-on` | **Agent tự kiểm:** `npm test -w @ccm/web -- embed embedRoute routes nativeServices importRules` xanh; `npm run typecheck` xanh.<br>**Cổng kiểm (G3, G4):** E2E `e2e/shell/route-keeps-workspace`, `e2e/shell/services-always-on` xanh ở G3 (`embed=app`) và G4 (`embed=app&chrome=none`); mở được từng route bằng URL trong trình duyệt dev | WP-07.4 | M |
| 07.6 | P3 | any | Đồng bộ theme / locale / prefs | `apps/web/src/core/lib/{embedSync,themeBoot}.ts`, `apps/web/index.html`, store đọc pref 1 lần | Tách script theme khỏi `index.html`; nghe `ccm:prefs-changed`; liệt kê + vá store | Vitest `embedSync.test.ts` đổi theme / locale nhận đúng attribute + i18n | **Agent tự kiểm:** `npm test -w @ccm/web -- embedSync themeBoot` xanh; `npm run typecheck` xanh.<br>**Cổng kiểm (G3):** đổi theme ở native thì mọi webview đổi trong 1 frame, không tải lại (E2E đổi theme + chụp) | WP-07.5, WP-02.5 | M |
| 07.7 | P3 | win, mac | Router strangler | `apps/web-host/routes.json`, `apps/core/crates/core-vm/src/router.rs`, `apps/win/src/app/router.rs`, `apps/mac/Sources/Router/*.swift`, Settings Preview | Bảng route; override `ccm.native.forceWeb`; UI switch + lệnh palette | bảng chân trị Rust `core-vm::router`; E2E bật / tắt 1 route | **Agent tự kiểm:** `cargo test -p core-vm -j 4` xanh (bảng chân trị router); nửa Win `cargo test apps/win`, nửa mac `xcodebuild test` target `Router`.<br>**Cổng kiểm (G3):** bật `forceWeb` 1 route thì màn đó đổi sang web không khởi động lại (E2E) | WP-07.2, WP-07.3, WP-07.5 | M |
| 07.8 | P3 | win, mac | Overlay (a)(b)(c) | `apps/win/src/app/overlay/*.rs`, `apps/mac/Sources/WebHost/Overlay/*.swift` | `covered` mỗi frame; chụp + ẩn; toast tránh vùng; menu OS; popup HWND cho Browser pane theo kết quả S5.5 trong REPORT WP-07.0 | test `covered` (WP-07.1) với rect giả; E2E mở palette trên Browser pane, đo Ctrl+K < 50 ms, chụp ảnh so baseline | **Agent tự kiểm:** `cargo test -p core-vm -j 4` xanh; nửa Win `cargo test apps/win`, nửa mac `xcodebuild test WebHostTests`.<br>**Cổng kiểm (G3):** S5.3 lặp lại trong app thật đạt; Ctrl+K < 50 ms trên Browser pane; không thấy webview thủng qua overlay ở 20 overlay thường dùng | WP-07.2, WP-07.3 | M |
| 07.9 | P3 | win, mac | Focus + phím tắt | `apps/win/src/app/web/keys.rs`, `apps/mac/Sources/WebHost/KeyMonitor.swift` | `AcceleratorKeyPressed`, `MoveFocusRequested`; mac local monitor; bỏ chord trong `guest.js`; ánh xạ qua keymap WP-05.11 / WP-06.13 | test thuần ánh xạ phím sang action; E2E phím (S5.6, S5.7) | **Agent tự kiểm:** nửa Win `cargo test apps/win`, nửa mac `xcodebuild test WebHostTests` xanh.<br>**Cổng kiểm (G3):** E2E phím S5.6, S5.7 xanh; mọi phím trong `ShortcutsDialog` chạy khi focus trong webview | WP-07.2, WP-07.3, WP-05.11, WP-06.13 | M |
| 07.10 | P5 | win, mac | Browser pane native (phần WebHost) | `apps/win/src/features/browser/*.rs`, `apps/mac/Sources/WebHost/Browser/*.swift`, `apps/web-host/picker.js` | Port guest + console + chụp + chọn phần tử + nhiều tab; chord từ Guest vào keymap native thay `ccm:forward-key` (X25). Chủ duy nhất phần `WebHost` (Win + mac); toolbar, tab, nút devtools, handoff là phần UI pane của SPEC-08a WP-08.P5.15, WP đó phụ thuộc WP-07.10 | test Rust dời (`host-core::web::guest`); E2E mở URL, back, chụp gửi agent, chọn phần tử, Ctrl+K khi focus trong trang | **Agent tự kiểm:** `cargo test -p host-core -j 4` xanh; nửa Win `cargo test apps/win`, nửa mac `xcodebuild test WebHostTests`.<br>**Cổng kiểm (G5):** 5 E2E ở cột test xanh; parity checklist Browser pane (SPEC-08a) 100% | WP-07.8, WP-07.9, WP-08.P5.7, WP-08.P5.12 | L |
| 07.12 | P3 | win, mac | Đo RAM + Diagnostics | `apps/win/src/app/web/stats.rs`, `apps/mac/Sources/WebHost/Stats.swift`, lệnh E2E bridge `web.stats` | Đếm process, tổng private / footprint, hiện ở Diagnostics | test thuần cộng số từ danh sách process giả; E2E đọc `web.stats` | **Agent tự kiểm:** nửa Win `cargo test apps/win`, nửa mac `xcodebuild test WebHostTests` xanh.<br>**Cổng kiểm (G3):** E2E đọc `web.stats`; số khớp Task Manager / Activity Monitor ± 10% | WP-07.2, WP-07.3 | S |
| 07.13 | P4 | any | Gỡ route theo phase (lặp mỗi cổng G4 đến G11) | `apps/web/src/app/embed/routes.ts`, `apps/web-host/routes.json`, component web hết dùng | Lần đầu ở P4 sau WP-08.P4.15 (cổng G4); lặp lại sau WP cổng của mỗi nhóm P5 đến P11: chuyển route của nhóm sang native, sau 2 bản phát hành (Preview trước G5, bản chính từ G5 vì C13 dừng Preview) thì xoá route web và component hết dùng | `routes.test.ts`, `vue-tsc`, `importRules.test.ts` | **Agent tự kiểm:** `npm test -w @ccm/web -- routes importRules` xanh; `npm run typecheck` xanh.<br>**Cổng kiểm (G4 đến G11):** không còn route web của nhóm đã qua cổng; E2E nhóm của cổng chạy trên native | WP-08.P4.15 | S mỗi lần |
| 07.14 | P12 | any | Gỡ fallback | `apps/web/src/app/embed/EmbedRoot.vue`, đường `embed=app` / `embed=root` / `chrome=none`, `shim.js` (Tauri), `webview.js`, `header.js`, `guest.js` cũ | Xoá đường fallback; chỉ còn Browser pane (không còn `widgets.html`, C3, C9) | `npm run qa`; build native không còn `apps/web/dist` đầy đủ | **Agent tự kiểm:** `npm run typecheck`, `npm test` xanh; `node scripts/gen-desk-shim.mjs --check` xanh.<br>**Cổng kiểm (G12):** build native không còn `apps/web/dist` đầy đủ; không còn bundle web Vue nào trong app | WP-07.13, G11 | M |

## 10. Rủi ro

| Rủi ro | Mức | Giảm |
|---|---|---|
| Child HWND không che được bởi overlay GPUI, ảnh chụp (a) chậm ở 4K | Cao | S5.3 đo; dùng ảnh < 2 s tuổi; cuối cùng là Visual hosting |
| `windows` crate của wry và GPUI lệch bản | TB | Pin wry theo bản `windows` của cặp pin WP-05.0 (`gpui-pre`, X21); `cargo tree -d` trong `layer-rules` báo trùng |
| Bridge chậm khi 2 000 event/s (mỗi event 1 `evaluate_script`) | TB | Gom lô 60/s (T7); S5.8 đo |
| Init script vài MB (prefs) làm chậm mỗi webview | TB | SPEC-02 Q3: > 2 MB thì nạp lazy |
| Store web đọc pref 1 lần, không cập nhật theo native | TB | WP-07.6 liệt kê + test; trước khi vá xong, đổi theme thì tải lại slot |
| 2 nguồn (hoặc 0 nguồn) badge / notification / MCP khi native và instance fallback cùng chạy | Cao | Cờ `__ccmShell.native.<service>` (mục 4.3, X6); P4.0 chuyển dịch vụ sang Rust trước P5; test S5.14 + `mcp-tools-matrix` mọi cổng |
| Instance fallback bị huỷ làm mất buffer, MCP, toast có nút | Cao | Luật không huỷ mục 6.3; chỉ 1 instance (X5) |
| Dịch vụ nền tắt im lặng vì đổi root component trước khi native nhận đủ (R2A-04) | Cao | Suốt P4 giữ `App.vue` (`embed=app&chrome=none`, Y3); chốt chặn `embed=root` cần đủ khoá nhóm A + B (mục 4.3); E2E `services-always-on` ở G3 và G4 |
| Đổi route làm unmount workspace web, mất xterm / `menu.queue` / bên trả lời ask (R2A-05) | Cao | Luật giữ mount mục 4.1 (Y4); E2E `route-keeps-workspace` |
| Vùng cắt 1 webview nhiều pane không chạy (S5.13) | TB | Phương án webview theo pane focus + ảnh chụp |
| Bundle id Preview khác → mất localStorage mac | TB | SPEC-10 chốt; prefs Rust là nguồn chính |
| RAM khi mở nhiều route web | TB | 1 instance nên tối đa 1 renderer app; số B đo riêng theo SPEC-09 mục 6.1, hiện ở Diagnostics; route tiêu RAM nhiều port trước |
| `window.ipc` lộ cho trang Guest (Win) | TB | Handler Guest chỉ nhận envelope guest, không có token; test trang ngoài gọi `ccm:*` bị từ chối |
| Mất tính năng kéo thả HTML trên Win nếu ai đặt `with_drag_drop_handler` | Thấp | Test E2E kéo file vào Browser pane và FilePane web |

## 11. Câu hỏi mở

1. (Đã chốt C3 + C9: Layout preview, Flutter preview, Disk treemap / sunburst port native ở SPEC-08b; chỉ Browser pane giữ webview.)
2. `ccm.native.forceWeb` sau G5: chỉ build debug (C13 dừng kênh Preview sau G5; bản chính không đọc).
3. (Đã chốt C14: bundle id Orrery Preview trên mac là `dev.ccm.monitor.preview`, SPEC-10 mục 2.1; ảnh hưởng mục 2.4.)
4. (Đã bỏ: pool 3 webview thay bằng 1 instance, X5.)
5. GPUI có popup window owned đủ tốt để dùng (c) không? S5.5 trả lời; đạt thì Browser pane dùng (c) (X9), có thể mở rộng sang popover chồng instance fallback sau G5.
6. Có cần `Ctrl+P` (in trang) trong Browser pane không? Hiện `browser_accelerator_keys` của Guest giữ mặc định.

## Nguồn ngoài (tra 09/12/2026)

- wry 0.58.2 `WebViewBuilder` (`build_as_child`, `with_ipc_handler`, `with_initialization_script_for_main_only`, `with_clipboard`, `with_drag_drop_handler`): https://docs.rs/wry/latest/wry/struct.WebViewBuilder.html
- wry `WebView` (`set_bounds`, `set_visible`, `focus`, `focus_parent`, `zoom`, `evaluate_script_with_callback`, devtools): https://docs.rs/wry/latest/wry/struct.WebView.html
- wry `WebViewBuilderExtWindows` / `WebViewExtWindows` (`with_browser_accelerator_keys`, `with_default_context_menus`, `with_environment`, `with_profile_name`, `controller`, `set_memory_usage_level`, `reparent`, `hwnd`) và `WebViewBuilderExtDarwin` (`with_data_store_identifier` macOS 14+, `with_on_web_content_process_terminate_handler`): https://github.com/tauri-apps/wry/blob/dev/src/lib.rs
- WebView2 Windowed / Window to Visual / Visual hosting (cập nhật 27/05/2026): https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/windowed-vs-visual-hosting
- `WKScriptMessageHandlerWithReply` (macOS 11+, `addScriptMessageHandlerWithReply:contentWorld:name:`): https://developer.apple.com/documentation/webkit/wkscriptmessagehandlerwithreply và header WebKit https://opensource.apple.com/source/WebKit2/WebKit2-7610.3.7.0.3/UIProcess/API/Cocoa/WKScriptMessageHandlerWithReply.h.auto.html
- GPUI Windows DirectComposition (fork `rgpui-windows`, biến `GPUI_DISABLE_DIRECT_COMPOSITION`): https://docs.rs/crate/rgpui-windows/0.1.0/source/src/directx_renderer.rs

## Lịch sử sửa

| Vòng | Ngày | Đã áp |
|---|---|---|
| R1 | 09/12/2026 | X3 + X23 (mục 4.3: bảng dịch vụ nền chuyển P4.0, bỏ câu "chưa cần", không dùng `embed=services`), X4 (mục 4.5, 5.3: `WorkspaceService`), X5 (W11, mục 4.1, 6.2, 6.3: 1 instance Vue fallback, luật không huỷ), X6 (mục 4.1, 4.2, 4.3: `embed=view&view=workspace&chrome=none`, bridge `workspace.snapshot` / `menu.queue`, cờ `__ccmShell.native.<service>`), X7 (W11, mục 6.3: số B), X9 (W5, mục 2.1, 3.3, 7.1, S5.5), X17 (đường dẫn Swift theo SPEC-06 mục 1.2), X18 (mục 4.6: `AgentChoice` P5, `TextCompare` P7, pane `log` P7, thêm `ProjectSwitcher`, `WorktreeCleanup`, `WorktreeCompare`, `DiscardConfirm`), X25 (mục 2.9, 7.1: `ccm:forward-key`), X26 (W8, mục 4.6); R1A-05, R1A-06 (mục 4.8 bảng cấu hình màn từng phase), R1A-09, R1A-14 (mục 4.1, 5.5); R1B-04 (mục 5.3 định tuyến theo action, mục 6.3 test `mcp-tools-matrix`, `qa-remote` G3 đến G5). Thêm S5.13 (1 webview nhiều vùng), S5.14 (cờ dịch vụ) |
| R2 | 09/12/2026 | Y1 (đầu file, mục 4.3: SPEC-01 mục 13 nguồn duy nhất, `<service>` = cột id của dòng D, bỏ tên cờ khác, `native-services.json` + test đối chiếu; S5.14), Y3 (W7, mục 4.1, 4.3, 4.8, 6.3, WP-07.5: suốt P4 `embed=app&chrome=none` chạy `App.vue` đầy đủ, `EmbedRoot` qua `embed=root` chỉ từ P5 khi nhóm A + B đã native, chốt chặn đủ khoá), Y4 (mục 4.1 luật giữ mount workspace kiểu `v-show` tới P5, E2E `route-keeps-workspace`; nhiều vùng pane từ 1 instance giữ S5.13), Y10 (mục 6.3: 25 tool, từ G3 trở đi mọi cổng, trỏ SPEC-09 4.9), Y12 (mục 6.3 `rev` theo key), Y16 D8 (mục 2.4 backoff tạo env WebView2, cùng env option mọi kênh); R2A-04, R2A-05, R2A-12, R2A-27 (đổi chỗ 4.7 lên trước 4.8 giữ số mục, S5.10 "1 App + 1, 3 Guest", 6.3 luật huỷ chỉ sau P5); R2B-03, R2B-04, R2B-06 (thay chờ 10 phút bằng lệnh bridge). Câu [chờ chủ nhân] trỏ id r3 (`preview`, `bundle`) |
| R3 | 09/12/2026 | Z2 (mọi WP tách xong khi Agent tự kiểm / Cổng kiểm, câu `agentBuild`), Z3 (WP-07.0 chủ duy nhất S5 cả Win và mac, kết quả `spikes/native/s5-webview/REPORT.md`, bỏ `research/S5-result.md`), Z4 (bảng WP đủ cột chuẩn, cột Nửa gộp vào `máy`; WP-07.13 phase P4 lặp tới P11), Z5 / X21 (bỏ "rev GPUI" / "rev pin": mục 2.3 dòng 235, mục 8, rủi ro, WP-07.0 phụ thuộc WP-05.0), Z9 (07.0), R3-08 (ô phụ thuộc chỉ còn id WP: 07.2, 07.3, 07.9, 07.10, 07.13, 07.14); đường dẫn Windows theo SPEC-05 mục 1.2 (`app/web/`, `app/router.rs`, `app/overlay/`, `features/browser/`); 07.10 ghi trùng phạm vi với SPEC-08a WP-08.P5.15 chờ main chốt |
| Đồng bộ cuối | 09/12/2026 | WP-07.10 giữ phần `WebHost` (Win + mac), WP-08.P5.15 chỉ UI pane và phụ thuộc WP-07.10; tham chiếu WP-01.14 / WP-01.18 |
| Áp trả lời R3, 09/12/2026 | 09/12/2026 | ANSWERS-R3 C3 + C9 (W7, W12, mục 1 hệ quả, 2.3 đến 2.9 bỏ `WebKind::Widget`, 4.1 bỏ route `widgets.html`, 4.2, 4.6 `disk` / `file`, 4.7, 4.8, 6.1 bỏ `keep_web`, 6.3 bỏ dòng Widget, mục 7 chỉ còn Browser pane là webview lâu dài, 7.2 / 7.3 port native ở SPEC-08b, xoá gói "Entry widget" (id cũ 07.11), WP-07.14, rủi ro init script, câu hỏi mở 1); C13 (mục 4.7, 6.1, WP-07.13, câu hỏi mở 2: sau G5 không còn Preview, `forceWeb` chỉ build debug); C14 (mục 2.4, câu hỏi mở 3 bỏ nhãn chờ); C31 (mục 9: agent tự build debug / QA + E2E nhóm WP); C34 (mục 9: 2 nửa win, mac lệch max 1 phase) |
