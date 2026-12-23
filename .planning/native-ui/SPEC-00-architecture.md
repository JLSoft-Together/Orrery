# SPEC-00: Kiến trúc Orrery native (GPUI Windows, SwiftUI macOS, Rust dùng chung)

Bản 2 (sau R1), 09/12/2026. Nguồn: `PLAN-native-ui.md` (mục 2, 3, 7), `DECISIONS.md`, `reviews/RESOLUTIONS-R1.md`, `research/R0-digest.md`, `docs/core-principle.md`. Mọi dẫn chứng `file:line` tính theo nhánh `feat/new_engine_ui` ngày viết; đường dẫn tương đối gốc repo. "Chưa kiểm" = chưa đọc code để xác nhận. **Mục 3.1 là bảng phụ thuộc chuẩn duy nhất** cho mọi spec; spec khác lệch thì sửa theo đây.

## 0. Tóm tắt quyết định

| # | Quyết định | Lý do ngắn |
|---|---|---|
| A1 | Crate mới trong workspace `apps/core`: `host-core`, `ui-api`, `ui-base`, `core-prefs`, `core-instance`, `core-vm`, `term-proto`, `term-core`, `core-syntax`, `ffi-swift`, `layer-rules` (dev). Crate E2E (giao thức + server bridge) theo SPEC-09, nằm ngoài `host-core` | Cùng workspace với `core-desk`, `core-serve` mà chúng dùng; `cargo test -j 4` một chỗ |
| A2 | `apps/win` là workspace Cargo riêng (giống `apps/shell`, `apps/shell/Cargo.toml:7`) | GPUI pin cặp crate snapshot, cây dependency lớn; không làm bẩn `apps/core/Cargo.lock`, không làm chậm `cargo test` của core |
| A3 | `apps/mac` là project XcodeGen + Swift package, chỉ nhìn thấy `ffi-swift` (XCFramework); cây thư mục theo SPEC-06 mục 1.2 | Một cửa FFI duy nhất, Swift không biết crate nào khác |
| A4 | 1 process app (UI + toàn bộ host Rust) + child `orrery-core` cho PTY và disk như hôm nay. stdin EOF thì `orrery-core` đóng mọi PTY như hôm nay (mục 2.4, chốt C10/C22) | PTY sống qua reload webview / đổi UI; crash hay buộc thoát thì PTY đóng cùng app, mở lại khôi phục bằng `--resume`; điện thoại xem chung |
| A5 | Monitor stream đi trong process qua `StoreTap`; **pump nằm trong `host-core`** (`host-rt`), đẩy `ServerMessage` có type vào reducer thuần của `core-vm` | Bỏ JSON encode/decode + socket cho UI chính; `core-vm` không có thread để golden chạy thuần |
| A11 | Crate lá `ui-base` (thuần, không IO): i18n Catalog + JSON nhúng, token theme sinh tự động + tính màu, `secret_mask`, `fold` tiếng Việt, type nhỏ dùng chung. `host-core`, `term-core`, `core-vm` cùng được phụ thuộc (X2) | Gỡ 5 chỗ phá ranh giới R1A-02: tray / menu cần i18n ở `host-core`, `term-core` cần `secretMask` và token |
| A12 | Một `WorkspaceService` Rust trong `host-core` thực thi 38 action cho cả 2 nền tảng; UI chỉ cài trait nhỏ `UiEffects` (X4) | Không cài `WorkspaceHost` 2 lần (Rust / Swift); MCP không chờ UI thread |
| A13 | `ffi-swift` chỉ được gọi `host-core::facade` (façade hẹp, danh sách đủ ở mục 5.3), không gọi module khác của `host-core` (X2, Y7) | Swift vẫn chỉ thấy API có type, cạnh `ffi-swift -> host-core` được giới hạn và kiểm bằng test |
| A14 | Một chữ ký `HostCore::attach(ui, shell: ShellKind)` cho mọi vỏ (mục 5.2): Tauri và test đưa `ShellKind::Page(workspace)`, app native đưa `ShellKind::Native(effects)` và `HostCore` tự dựng `RoutedWorkspace` từ P3 (R2A-09, Y7) | SPEC-01, 05, 06 cùng trỏ về đây, không tự đặt dạng khác |
| A15 | `instance.json` chỉ do `core-instance` của process app ghi; `orrery-core` không ghi file trạng thái nào (không giữ session, chốt C10/C22) | Hai process không bao giờ ghi chung 1 file; `orrery-core` chết theo app nên không cần file để gắn lại |
| A6 | Desk gọi trong process qua `HostCore` (hàm Rust), kênh `ccm:*` JSON chỉ còn cho webview | Bỏ shim, typed dần qua `ui-api` |
| A7 | Shell Tauri hiện tại thành 1 cài đặt `HostUi` + `WorkspaceHost` cho tới P12 | Strangler: bản Tauri chạy được sau mỗi bước (SPEC-01) |
| A8 | Quy tắc tầng kiểm bằng test Rust đọc `Cargo.toml` + quét source, chạy trong `npm run qa` | Giống `apps/web/src/importRules.test.ts`, vi phạm bị chặn sớm |
| A9 | Không thêm framework log / error mới ở P1; giữ `eprintln!` + `shell.log` | Không đổi hành vi, bug report đang gom file này |
| A10 | Biến môi trường giữ tiền tố `CCM_*`; biến bơm vào agent giữ `ORRERY_*`; biến E2E native `ORRERY_E2E_*` | Khớp CLAUDE.md (tiền tố cũ có chủ ý) và PLAN mục 7 L5 |

## 1. Crate và thư mục

### 1.1 Cây thư mục đích

```
apps/
  core/                         workspace Cargo hiện có (apps/core/Cargo.toml:1-3)
    crates/
      core-*                    giữ nguyên 15 crate
      host-core/                P1: phần không-Tauri của apps/shell; P2 thêm pump monitor; P4.0 thêm WorkspaceService + dịch vụ nền
        src/workspace/          mọi thứ về workspace (Z3): mod.rs (trait, P1), page.rs (P1), routed.rs (cuối P1),
                                service/ (WorkspaceService, P4.0, SPEC-01 WP-01.14; bật bên thực thi P5, WP-01.18)
        src/services/           dịch vụ nền P4.0 (SPEC-01 mục 13)
      ui-api/                   P1-P2: API có type thay kênh ccm:*
      ui-base/                  P1-P2: crate lá thuần (i18n, token theme, secret_mask, fold)
      core-prefs/               P1: prefs store (bản Tauri 4.2.x dùng trước khi có core-vm)
      core-instance/            P1: khoá một bản + kênh điều khiển + instance.json (SPEC-10 mục 3; 4.2.x dùng trước)
      core-vm/                  P2: state UI dùng chung, thuần (reducer + derive)
      term-proto/               P2: type giao thức PTY + OscScanner dùng chung core-pty / term-core
      term-core/                P2: client PTY WS + phân tích stream
      core-syntax/              P6: tree-sitter, span màu cho editor / viewer (cả 2 nền tảng)
      ffi-swift/                P2: façade UniFFI cho macOS
      ffi-remote/               Compose P-0: façade UniFFI cho app Android Kotlin (pair, session, seal / open, push_open), lá FFI, xem PLAN-mobile-compose.md D4
      layer-rules/              P1: test quy tắc tầng (chỉ dev, publish = false)
      perf-probe/               P0: đo RAM / CPU / fd / handle theo pid + CountingAlloc cho QA build (SPEC-09 WP-09.8a, publish = false)
      (crate E2E)               P3: tên và vị trí theo SPEC-09, chỉ bật trong build E2E
  shell/                        Tauri 2, sống tới P12, workspace riêng
  win/                          P3: app GPUI, workspace riêng, binary Orrery.exe (Preview: Orrery Preview.exe)
    Cargo.toml                  [workspace] rỗng, path dep tới apps/core/crates/*
    src/                        cây chi tiết theo SPEC-05 mục 1.2: main.rs, boot/, host/ (HostUi, UiEffects),
                                os/, window/, app/, vm/, ui/ (+ ui/kit), features/<f>/, term/, e2e/
  mac/                          P3: app SwiftUI, cây chi tiết theo SPEC-06 mục 1.2
    project.yml                 XcodeGen
    Package.swift               package OrreryKit
    App/                        main, AppDelegate, plist, icon
    Sources/                    OrreryFFI, OrreryBridge, OrreryUI, AppShell, Router, Feature<X>, E2EBridge
    Tests/                      <Target>Tests
    Frameworks/                 OrreryCore.xcframework (sinh từ ffi-swift)
  web/                          giữ tới P12; sau P12 chỉ còn phần webview giữ lâu dài
  web-host/                     P3: file dùng chung cho webview fallback 2 nền tảng: shim-native.js, routes.json (SPEC-07)
  e2e-native/                   P3: runner Node E2E native, scenarios/<nhóm>/, perf/ (SPEC-09)
spikes/
  native/                       mỗi spike 1 workspace / project riêng, tự đủ, không chạm app; kết quả REPORT.md cùng thư mục
    s0-pin/                     WP-05.0 cặp pin GPUI
    s1-term-win/                WP-03.S1
    s2-term-mac/                WP-03.S2 (gồm SPEC-06 mục 7.1 dòng 7 đến 9)
    s3-ime/                     WP-03.S3
    s4-tray-win/                WP-05.1
    s5-webview/                 WP-07.0 (Windows + mac, một chủ)
    s6-uniffi-mac/              WP-06.S6
    s7-editor-mac/              WP-06.S7
docs/
  qa/native/                    gates.json, gates/G<n>-<os>-<yyyymmdd>.md + .json (kết quả mỗi lần chạy cổng, SPEC-09)
  perf/native/                  baseline-4.1-<os>.csv / .json, số đo soak, báo cáo hiệu năng
.planning/native-ui/qa/         mẫu checklist QA tay theo nhóm (không ghi kết quả vào đây)
```

`apps/web-host`, `apps/e2e-native`, `docs/qa/native/`, `docs/perf/native/` và tên thư mục spike đã có trong cây trên (R3-10, Z8). Thư mục mới khác phải được thêm vào cây này và bảng 3.1 trong cùng PR tạo ra chúng, nếu không `layer-rules` báo "cạnh lạ".

### 1.2 Vai trò từng crate

| Crate | Phase | Nội dung | Không được chứa |
|---|---|---|---|
| `host-core` | P1 | `HostCore` (thay `Shell` ở `apps/shell/src/state.rs:18-34`), PtyHost (crash hay buộc thoát thì PTY đóng cùng app, mở lại khôi phục bằng `--resume`), serve nhúng, Desk wiring, MCP + `WorkspaceBridge`, remote (điện thoại), disk, preview server, update (Windows cargo-packager-updater kiểm chữ ký updater bằng khoá riêng, exe không ký Authenticode, R3 C17; mac updater tự viết `update_host.rs`, ditto + xoá quarantine, ký ad-hoc, không Sparkle, R3 C18), bug report, vault, tray state. P2: `monitor` (pump `StoreTap` -> reducer `core-vm`, xuất snapshot bất biến). Mọi thứ về workspace nằm trong 1 thư mục `apps/core/crates/host-core/src/workspace/` (Z3): `mod.rs` trait `WorkspaceHost` + `WorkspaceAction` (P1), `page.rs` `PageWorkspace` (P1), `routed.rs` `RoutedWorkspace` (khung cuối P1, dùng từ P3 đến P5), `service/` `WorkspaceService` (P4.0, chủ duy nhất SPEC-01 WP-01.14; bên thực thi đủ 38 action ở P5, WP-01.18). P4.0: dịch vụ nền `services/` (SPEC-01 mục 13). `autostart` (Run key / LaunchAgent, SPEC-10 mục 3.5) đặt ở `host-core::autostart`, không trong `core-instance`. Module `facade` là lối vào duy nhất của `ffi-swift`. Trait `HostUi`, `UiEffects`, `WorkspaceHost` | `tauri`, `gpui`, `uniffi`, `wry`, AppKit / Win32 UI |
| `ui-api` | P1-P2 | Hàm có type theo domain gọi `HostCore` / `core_desk::Desk`; enum `UiEvent` giải mã event `ccm:*`; re-export `ui_base::URGENT_EVENTS` cho vỏ | Code vẽ, state dẫn xuất (thuộc `core-vm`), thread riêng, bảng event khẩn riêng |
| `ui-base` | P1-P2 | i18n `Catalog` + JSON `en` / `vi` nhúng (gồm khoá `host.*`), token theme sinh từ `themes.json` + tính màu (contrast, `over`, OKLCH), `secret_mask`, `fold` tiếng Việt, type nhỏ dùng chung (`Status`, `Rgba`), hằng `URGENT_EVENTS` (bảng event khẩn chung, mục 4.2 T7; Y7) | IO, thread, phụ thuộc crate mới khác |
| `core-prefs` | P1 | `Prefs` (file `prefs.json`, ghi nguyên tử, tombstone, `rev` theo từng key), SPEC-02 mục C | UI, thread riêng ngoài timer flush do host cấp |
| `core-instance` | P1 | Khoá một bản theo data dir (`instance.lock` + mutex Windows), kênh điều khiển (named pipe / Unix socket `ctl.sock`), file `instance.json` `{pid, channel, version, ctlToken, startedAt}`, op `hello` / `quit` / `link` / `show`, lớp tương thích plugin Tauri 4.0 / 4.1 (SPEC-10 mục 3) | Mục PTY, autostart, UI, crate mới khác |
| `core-vm` | P2 | Reducer monitor (port `core/lib/patch.ts`...), model dẫn xuất (rail, inbox, usage, remote summary...), workspace model, palette, diff, commit graph; module P4 đến P7 theo SPEC-02 B1; `editor` / `json_tree` / viewer gọi `core-syntax` (hàm thuần) lấy span màu | IO, thread, socket, file, `StoreTap` (thuần để chạy golden vector) |
| `term-proto` | P2 | Type serde giao thức PTY + `OscScanner` (SPEC-03 mục 2.1) | IO |
| `term-core` | P2 | Client PTY WS (port `features/workspace/lib/ptyClient.ts`, mẫu Rust `apps/shell/src/remote/pty_bridge.rs`), phân tích stream (menu, shell marks, problems, link); feature `grid` bọc `alacritty_terminal` cho Windows; `palette` đọc token từ `ui-base` | Renderer, UI |
| `core-syntax` | P6 | tree-sitter + bảng grammar, trả span màu theo dòng cho editor / viewer / diff; ngưỡng highlight (SPEC-08a FPN-011, EDT-006) | UI, thread riêng (caller chạy trên `host-rt`) |
| `ffi-swift` | P2 | `#[uniffi::export]` façade trên `host-core::facade`, `ui-api`, `core-vm`, `core-desk` (chỉ `preview::log`, git log view), `core-store`, `term-core`; callback interface `HostUiCallback`, `UiEffectsCallback`, `EventSink` | Logic nghiệp vụ (chỉ chuyển kiểu) |
| `ffi-remote` | Compose P-0 | `#[uniffi::export]` trên `core-remote-proto` cho `apps/android`: `decode_qr`, `pair_start`, `session_start`, `SecureChannel`, `push_open`; feature `testkit` (vector) chỉ cho debug | Logic giao thức (ở `core-remote-proto`), IO, UI |
| `layer-rules` | P1 | Test đọc `Cargo.toml` mọi crate + quét `use`/`extern` | Code chạy trong app |

### 1.3 Đặt `apps/win` ngoài workspace core

- `apps/shell` đã làm vậy: `[workspace]` rỗng ở `apps/shell/Cargo.toml:7`, path dep `core-*` ở `apps/shell/Cargo.toml:32-37`.
- Lợi: `cargo test --locked` của `apps/core` không phải resolve GPUI; đổi cặp pin GPUI (gpui-kit + `gpui-pre`, SPEC-05 WP-05.0, `GPUI_PIN.md`, X21) không đụng lock file core.
- Hại: 2 `Cargo.lock` có thể lệch bản `tokio`, `serde`. Giảm: `apps/win/Cargo.toml` dùng cùng ràng buộc bản như `apps/core/Cargo.toml:10-13`; test `layer-rules` so bản `tokio` / `serde_json` giữa 3 lock file (`apps/core`, `apps/shell`, `apps/win`) và báo lệch major.
- `host-core` vào workspace core sẽ kéo các dependency đang chỉ có ở shell (keyring, rustls, ureq, mdns-sd, vt100, zip...; `apps/shell/Cargo.toml:24-60`) vào `apps/core/Cargo.lock`. Chấp nhận; `core-bin` (binary `orrery-core`) không phụ thuộc `host-core` nên kích thước binary PTY không đổi.

## 2. Process và luồng dữ liệu

### 2.1 Sơ đồ process (đích, sau P3)

```
┌──────────────── Orrery.exe (Win) / Orrery.app (mac): 1 process ─────────────────────────┐
│ UI main thread                                                                        │
│   Win: GPUI App (foreground executor)     mac: SwiftUI, @MainActor                    │
│        đọc snapshot core-vm (Arc, không khoá)   nhận snapshot/diff qua ffi-swift       │
│ ───────────────────────────────────────────────────────────────────────────────────── │
│ host-rt  (tokio multi-thread, 2 worker, tên "host-rt")                                │
│   ui-api calls (async), term-core WS client, host-core::monitor pump → core-vm,       │
│   WorkspaceService (38 action), dịch vụ nền P4.0                                      │
│ blocking pool của host-rt: Desk dispatch, confirm/picker chờ UI                       │
│ thread "core-serve" (tokio current_thread, có sẵn): Store, HTTP+WS :CCM_PORT, sampler │
│ thread "remote" (tokio multi-thread 2 worker, có sẵn): LAN :4320, relay               │
│ thread MCP server (std TcpListener 127.0.0.1:0, có sẵn)                               │
│ webview con (chỉ khi mở): Browser pane (lâu dài), fallback strangler (tạm tới P12)   │
└─────────┬──────────────────────────────┬──────────────────────────────┬──────────────┘
          │ stdin JSON init + token       │ WS 127.0.0.1:<rand>/pty      │ spawn
          ▼                               │ subprotocol ccm.pty.<token>  ▼
   orrery-core (PTY server) ◄─────────────┘                       orrery-core disk
```

Dẫn chứng phần "có sẵn":
- Serve nhúng chạy thread riêng: `apps/shell/src/serve.rs:71` gọi `core_serve::run_embedded`; runtime current_thread ở `apps/core/crates/core-serve/src/lib.rs:119`.
- Remote tạo runtime 2 worker: `apps/shell/src/remote/mod.rs:306`.
- MCP bind `127.0.0.1:0`: `apps/core/crates/core-desk/src/mcp/server.rs:173`.
- PTY child: `apps/shell/src/pty.rs:289` (`launch`), token 32 byte `pty.rs:310`, gửi `init` qua stdin `pty.rs:311`.
- Disk child: `apps/shell/src/disk_map.rs:821` (`manage(app, core_bin)`).

### 2.2 Bảng luồng dữ liệu

| # | Luồng | Hôm nay (Tauri) | Đích (native) | Ghi chú |
|---|---|---|---|---|
| F1 | Monitor | Store → WS `/ws` JSON → Vue (`R0-digest.md` mục 2.2) | Store → `StoreTap::attach` trong process → pump `host-core::monitor` → reducer `core-vm` → snapshot bất biến → UI | Xem 2.3 |
| F2 | Lệnh UI → Rust | `window.ccmDesktop` → invoke `ccm` (`apps/shell/src/ccm.rs:326-333`) → `ccm::dispatch` (`ccm.rs:123-324`) → `desk::dispatch` (`apps/shell/src/desk.rs:122-133`) | Hàm có type `ui_api::<domain>::<verb>()` → `HostCore` / `Desk::dispatch_with` | Kênh JSON giữ cho webview fallback |
| F3 | Event Rust → UI | `Desk` sink → `desk::emit_app` (`desk.rs:56-68`) → `emit_to(main/compact)` | `HostCore::emit` → `HostUi::emit(Target, &str, Value)` → `ui_api::UiEvent::decode` | Hiệu ứng phụ của `emit_app` (`desk.rs:57-62`, remote) chuyển vào `HostCore::emit` |
| F4 | Rust hỏi UI (ask/reply) | `Shell::ask` emit `ccm:orrery` rồi chờ `ccm:orrery-reply` (`state.rs:56-67`, `ccm.rs:195-200`) | `WorkspaceHost` = `RoutedWorkspace`: mỗi action đi `WorkspaceService` (Rust, chạy trên `host-rt`, không chờ UI thread) hoặc page Vue theo bảng định tuyến theo phase; UI chỉ nhận `UiEffects` (focus, reveal, dialog) | Danh sách action và bảng định tuyến: SPEC-01 mục 5 |
| F5 | PTY | Vue `ptyClient.ts` WS tới `orrery-core` | `term-core` client trên host-rt, cùng giao thức | Xem 2.4 |
| F6 | Webview fallback | (không có) | Webview tải `http://127.0.0.1:CCM_PORT` (cookie / `x-ccm-app`), bridge `window.ccmDesktop` qua IPC wry / `WKScriptMessageHandler` → cùng `host_core::ipc::dispatch` | SPEC-07 |
| F7 | MCP | Agent → `/mcp` → `Registry` → `ShellBridge` (`apps/shell/src/mcp.rs:28-49`) → page | Agent → `/mcp` → `Registry` → `host_core::mcp::WorkspaceBridge` → `WorkspaceHost` | SPEC-01 mục 4 |
| F8 | Điện thoại | `remote::Host` (`apps/shell/src/remote/ctx.rs:70-95`) cài bởi `AppHost` (`remote/host.rs:15-142`); summary workspace do page dựng rồi đẩy vào `Board::publish` (`remote/workspace.rs:98`) | `host_core::remote::CoreHost` cài `Host` bằng `HostUi` + `WorkspaceHost`; summary do `core-vm::derive::remote_summary` dựng: code ở P4.0; suốt P4 nguồn vẫn là page (`remote.summary.get` qua `Route::Page`, instance `embed=app` còn chạy dịch vụ); P5 đổi nguồn sang `core-vm::workspace` (SPEC-01 D17, R2A-21) | Giao thức phone không đổi; golden hợp đồng summary (SPEC-02) |
| F9 | Dịch vụ nền | Composable trong `App.vue:70-115` và `useWorkspaceView.ts:48-49` (MCP, Telegram inbound) | `host-core` + `core-vm`, không cần page (P4.0) | SPEC-01 mục 13 |

### 2.3 Monitor trong process (F1)

- Đã có: `core_http::StoreTap` với `snapshot()`, `subscribe()`, `attach()` (snapshot + đăng ký trong 1 lần khoá store) và `send()` (`apps/core/crates/core-http/src/tap.rs:42-98`). Shell lấy tap qua callback `on_tap` (`serve.rs:69-71`, `Serve::tap` `serve.rs:88-90`); remote dùng nó (`remote/host.rs:48-50`).
- Thiếu 1: `StoreTap::send` chỉ nhận 8 loại message (`TAP_ALLOWED`, `tap.rs:11`, kiểm ở `tap.rs:82`). UI native cần đủ 35 loại `ClientMessage` (`R0-digest.md` mục 2.2). Quyết định: **kiểu năng lực** `TrustedTap`, không dùng cargo feature (feature hợp nhất trong cùng workspace build nên không chặn được, R1A-28). `TapSink` của `run_embedded` trao `TrustedTap` đúng 1 lần cho `host-core`; remote chỉ nhận `StoreTap` bản lọc tạo từ nó. Lý do: remote vẫn dùng bản lọc như cũ; UI chính trong cùng process đã đáng tin như page có app key.
- Thiếu 2: tap đẩy `Arc<str>` JSON (`tap.rs:66`). Thêm `attach_typed` nhận `Arc<ServerMessage>` (SPEC-02 B3) để pump không parse lại; đo ở spike S6.
- Pump nằm trong `host-core::monitor` (X2): nhận message có type, kiểm seq, phân loại khẩn, gom batch, gọi `core_vm::MonitorState::apply` (hàm thuần), rồi xuất `Arc<VmSnapshot>` bất biến mỗi rev (kiểu `ArcSwap`). UI đọc snapshot không khoá nên không chờ pump lúc tải nặng (R1A-15).
- Seq / resync: giữ quy ước `ServerMessage {seq}`; pump thấy lệch seq hoặc nhận `Lagged` từ broadcast thì gọi `send({"type":"resync"})`, đánh dấu state stale tới khi có snapshot (`tap.rs:88-90`; CLAUDE.md "keep the last state, marked stale").

### 2.4 PTY (F5)

- Endpoint: `HostCore::pty_endpoint()` (đang là `PtyHost::endpoint`, `pty.rs:273-287`) trả `{url, protocol}`; tự khởi động lại child khi chết (`pty.rs:279-283`).
- Auth server PTY: token trong subprotocol + Origin phải nằm trong danh sách `origins` của `init` (`apps/core/crates/core-pty/src/ws.rs:27-40`). Hôm nay danh sách = origin page + `orrery-remote://gateway` (`pty.rs:311`, `apps/shell/src/remote/pty_bridge.rs:19`).
- Quyết định: thêm origin cố định `orrery-native://app` vào `init`; `term-core` gửi header `Origin: orrery-native://app`. Lý do: trình duyệt không giả được Origin scheme lạ, nên kiểm Origin vẫn chặn trang web độc; client native thì token là lớp bảo vệ thật.
- Backpressure, replay, reattach giữ nguyên giao thức (`R0-digest.md` mục 2.3); `term-core` port đúng hằng số (credit 256 KB, reattach max 5 lần / 30 s).
- **PTY đóng cùng app (chốt C10/C22, 09/12/2026)**. Hôm nay `orrery-core` đọc stdin tới `Ok(0)` rồi gửi `StdinEof` (`apps/core/crates/core-pty/src/server.rs:47-64`); trước `init` thì `return 0` (`server.rs:98`), sau `init` thì hub `shutdown()` (`core-pty/src/hub/mod.rs:245`); trên Windows job object có `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` (`core-pty/src/jobs/windows.rs:36`) nên session con chết theo. Native giữ nguyên hành vi này, không có chế độ giữ session:
  1. Crash hay buộc thoát (End task, Force Quit, `kill -9`, tắt máy) thì PTY đóng cùng app: stdin của `orrery-core` EOF, hub `shutdown()` đóng mọi PTY; Windows job object giết cây process con, unix giết process group. Không còn `orrery-core` hay shell mồ côi.
  2. Mở lại app khôi phục bằng `--resume` như 4.1.x: pane khôi phục theo `ccm.workspace.restoreMode`, Claude Code / Codex chạy lại với `--resume` session id cũ; nội dung terminal cũ không replay.
  3. Thứ tự khởi động của app mới: lấy khoá `core-instance` → spawn `orrery-core` mới → ghi `instance.json`. Không đọc file PTY nào của lần chạy trước. Preview và bản chính không bao giờ dùng chung `orrery-core` (R3 C23).
  4. Thoát app bình thường (user bấm Quit): host gửi `stop` rõ ràng trước khi đóng stdin, như hôm nay.
  5. Job object Windows giữ như hôm nay (`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`).
  6. Điện thoại, MCP, serve nhúng chết theo process app; app mở lại thì tự dựng lại (remote nối lại, agent gọi MCP lại).
  - WP-01.17 kiểm hành vi này trên host mới, SPEC-09 E2E crash + mở lại khôi phục bằng `--resume`. Test L0: `stdin_eof_closes_all_sessions`, `no_orphan_after_host_kill`.

### 2.5 Webview fallback (F6)

- Bridge chỉ nhận lời gọi từ frame chính có origin = app origin, giống kiểm `is_app_url` (`state.rs:45-47`, dùng ở `ccm.rs:328`).
- Browser pane (guest) giữ handler riêng, không bao giờ thấy `ccm:*` (hôm nay capability `guest-*` riêng, `apps/shell/src/main.rs:135-142`).
- Chỉ 1 instance Vue fallback tại một thời điểm; localStorage `ccm.*` chỉ ghi qua prefs store Rust; webview Browser pane không chạy Vue app (X5, SPEC-07). Disk treemap / sunburst và Layout / Drawable / Flutter preview port native, không còn webview (R3 C3, C9).

## 3. Quy tắc phụ thuộc

### 3.1 Bảng cạnh được phép (bảng chuẩn, X2)

| Crate / app | Được phụ thuộc | Cấm |
|---|---|---|
| `core-*` hiện có | nhau như hôm nay (vd `core-serve` → `core-http`, `core-monitor`...); `core-pty` thêm `term-proto` | mọi crate mới khác |
| `ui-base` | `serde`, `serde_json`, `unicode-normalization` | mọi crate trong repo, tokio, mọi IO |
| `core-prefs` | `serde`, `serde_json` | crate mới khác, tokio, UI |
| `core-instance` | `serde`, `serde_json`; `windows-sys` (Windows), `libc` (Unix) | mọi crate khác trong repo, tokio, UI |
| `term-proto` | `serde`, `serde_json` | mọi crate khác trong repo |
| `perf-probe` | `libc` (Unix), `windows-sys` (Windows) | mọi crate khác trong repo, tokio, UI; chỉ bật trong QA build |
| `core-vm` | `ui-base`, `core-store` (type model), `core-syntax` (span màu cho editor / viewer, Y7), `serde`, `serde_json`, `qrcode` (`default-features = false`, chỉ tính ma trận module, không IO), `serde_norway` (parse YAML cho cây JSON editor, không IO, 21/12) | `host-core`, `ui-api`, `term-core`, `core-http` (`StoreTap`), tokio, thread, mọi IO |
| `core-syntax` | `tree-sitter` + grammar, `streaming-iterator` (dep bắt buộc của `QueryMatches` trong tree-sitter), `ui-base` (token màu) | `host-core`, `core-vm` (cạnh chỉ một chiều `core-vm -> core-syntax`), tokio, UI |
| `term-core` | `term-proto`, `ui-base`, `tokio`, `tokio-tungstenite`, `serde_json`; feature `grid`: `alacritty_terminal` | `host-core`, `core-vm`, UI |
| `host-core` | `core-desk`, `core-serve`, `core-store`, `core-procs`, `core-monitor`, `core-transcript`, `core-remote-proto`, `core-http`, `core-prefs`, `core-instance` (façade `instance_acquire` cho mac), `ui-base` (gồm `URGENT_EVENTS`), `core-vm` (chỉ cho pump + `WorkspaceService` gọi hàm thuần), `term-core` (cho dịch vụ nền cần đọc terminal từ P5) | `ui-api`, `ffi-swift`, `tauri*`, `gpui*`, `uniffi`, `wry`, `objc2-app-kit`, `webview2-com` |
| `ui-api` | `host-core`, `core-vm`, `core-desk`, `core-store`, `core-prefs`, `ui-base` | `term-core`, UI framework, `uniffi` |
| `ffi-swift` | `host-core::facade` (chỉ module này, kiểm bằng quét `use host_core::`), `ui-api`, `core-vm`, `ui-base`, `term-core`, `core-syntax`, `uniffi` | module khác của `host-core`, `core-instance` trực tiếp (đi qua façade), `gpui`, `tauri` |
| `ffi-remote` | `core-remote-proto`, `uniffi`, `base64`, `chacha20poly1305`, `hkdf`, `sha2`, `zeroize` (lá FFI như `ffi-swift`, được dùng token `uniffi::`) | mọi crate khác trong repo, tokio, IO, `tauri*`, `gpui*` |
| `apps/win` | `ui-api`, `core-vm`, `ui-base`, `term-core` (feature `grid`), `core-syntax`, `core-instance` (`boot/single.rs`), `host-core` (để cài `HostUi` / `UiEffects` và gọi `prepare` / `attach`), `gpui`, `gpui-component`, `wry`, `tray-icon`, `muda` | `tauri*`, `ffi-swift`, `uniffi` |
| `apps/mac` (Swift) | `OrreryCore.xcframework` (từ `ffi-swift`), SwiftTerm (không Sparkle: mac giữ updater tự viết `update_host.rs` trong `host-core`, R3 C18) | gọi Rust ngoài `ffi-swift` |
| `apps/shell` (tới P12) | `host-core`, `core-prefs`, `core-instance` (4.2.x, SPEC-10), `ui-base`, các `core-*` đang dùng (`apps/shell/Cargo.toml:32-37`) | `ui-api`, `core-vm` (không cần) |
| crate E2E (SPEC-09) | `host-core` (chỉ đọc), `ui-api` | được phụ thuộc bởi `apps/win` / `ffi-swift` **chỉ** qua feature `e2e`; build release có `e2e` thì fail |

Lý do chính: `core-vm` và `ui-base` thuần để golden vector chạy nhanh, không cần runtime; thread và IO của monitor nằm ở `host-core` nên `core-vm` không cầm `StoreTap`; `host-core` không biết UI nên 3 vỏ (Tauri, GPUI, Swift) dùng chung; `ffi-swift` chỉ chạm façade hẹp của `host-core` để Swift chỉ thấy API có type. Cạnh `host-core -> core-vm` một chiều: `core-vm` không biết `host-core`.

Ràng buộc thêm (kiểm trong `layer-rules`):
- `core-vm`, `ui-base`, `core-syntax`, `term-proto` không chứa `std::thread::spawn`, `tokio::`, `std::fs::`, `std::net::`.
- `core-instance` là crate duy nhất được mở `instance.lock` / `ctl.sock` / pipe điều khiển và ghi `instance.json` (quét chuỗi tên file trong source).
- `ffi-swift` chỉ có `use host_core::facade`; mọi đường `host_core::<khác>` là fail.
- `host-core` chỉ gọi hàm thuần của `core-vm` (không giữ `core-vm` type nào trong trait công khai ngoài `WorkspaceService`, `monitor`).

### 3.2 Kiểm bằng test

- Crate `layer-rules`, test `tests/edges.rs`:
  1. Đọc `apps/core/crates/*/Cargo.toml`, `apps/win/Cargo.toml`, `apps/shell/Cargo.toml` bằng `toml` (dev-dependency), lấy `[dependencies]` + `[target.*.dependencies]`.
  2. So với bảng 3.1 (hằng trong test); cạnh lạ → fail kèm tên file + dòng.
  3. Quét `src/**/*.rs` của crate cấm UI tìm token `tauri::`, `gpui::`, `uniffi::`, `objc2_app_kit::`, `wry::` (giống cách `importRules.test.ts` quét `import`, `apps/web/src/importRules.test.ts:10-11`); quét crate thuần tìm `thread::spawn`, `tokio::`, `std::fs::`, `std::net::`; quét `ffi-swift` tìm `host_core::` khác `facade`.
  4. So bản major `tokio`, `serde_json` giữa 3 `Cargo.lock`.
- `scripts/qa-fast.mjs`: đổi bất kỳ `Cargo.toml` / `Cargo.lock` nào → chạy `cargo test -p layer-rules`. Chưa kiểm cấu trúc map hiện tại của `qa-fast.mjs`; WP-01.0 (SPEC-01) xác nhận.

## 4. Threading model

### 4.1 Hôm nay

| Thread / runtime | Ở đâu |
|---|---|
| Main thread Tauri (event loop) | `apps/shell/src/main.rs:240-252` |
| `tauri::async_runtime` + `spawn_blocking` cho mọi lệnh `ccm:*` | `ccm.rs:73-75`, `desk.rs:126` |
| Thread `core-serve` + runtime current_thread | `serve.rs:71`, `core-serve/src/lib.rs:119` |
| Runtime `remote` 2 worker | `remote/mod.rs:306` |
| Thread MCP server, mỗi tool chạy thread phụ có deadline | `core-desk/src/mcp/server.rs:172-173`, `pane_host.rs:49-55` |
| Thread `pty-control` đọc stdout child | `pty.rs:319` |
| Hỏi UI bằng `mpsc` + `recv_timeout` | `state.rs:56-67` |
| Dialog macOS hop main thread bằng `run_on_main_thread` | `apps/shell/src/hosts.rs:144-154` |

### 4.2 Đích

| Quy tắc | Lý do |
|---|---|
| T1. `host-core` tạo 1 runtime `host-rt` (tokio multi-thread, 2 worker) trong `HostCore::start`; runtime serve và remote giữ nguyên ở P1 | Không viết lại phần đang chạy; gom việc mới (ui-api, term-core) vào 1 chỗ có giới hạn thread |
| T2. Mọi hàm `ui-api` gọi từ UI thread là async hoặc trả ngay; việc nặng chạy `spawn_blocking` trên host-rt | UI thread không bao giờ chờ IO / lock của Desk |
| T3. Phương thức `HostUi` có thể bị gọi từ bất kỳ thread nào trừ UI thread. Cài đặt tự hop sang UI thread | Giữ kiểu gọi đồng bộ hiện có của `hosts::confirm` (`hosts.rs:102-126`) mà không treo UI |
| T4. Phương thức chặn của `HostUi` (`confirm`, `pick`, `save_as`) có deadline do caller truyền hoặc chờ tới khi user trả lời; tuyệt đối không gọi từ UI thread (debug assert `!ui.is_ui_thread()`). Hàm `HostCore` có thể hỏi user (`confirm_quit`, `save_all`) là **async chạy trên `host-rt`**, UI gọi rồi nhận kết quả qua `UiJob` / callback (R1A-16) | Gọi từ UI thread = deadlock; đường thoát Windows (nút X, tray Quit) chạy trên UI thread GPUI |
| T5. GPUI: `WinUi` giữ `async_channel::Sender<UiJob>`; foreground task trong GPUI nhận job, chạy trên main thread, trả kết quả qua `oneshot` | GPUI chỉ cho đụng entity trên foreground executor |
| T6. Swift: UniFFI callback interface đồng bộ; Swift cài bằng `DispatchQueue.main.sync` khi không ở main, `MainActor.assumeIsolated` khi đã ở main (không xảy ra theo T4) | Model `@Observable` chỉ sửa trên MainActor |
| T7. Event Rust → UI dồn lô **đúng 1 chỗ**: `HostCore::emit` đẩy vào hàng đợi, flush max 60 lần/giây sang UI; `WinUi`, `MacUi`, bridge webview không gom thêm tầng nào (R1A-25). Event khẩn flush ngay theo **1 bảng chung** `ui_base::URGENT_EVENTS` (menu, attention, `ccm:orrery`, `ccm:focus`); bảng đặt ở `ui-base` vì `host-core` không được phụ thuộc `ui-api` (Y7, R2A-10), `ui-api` chỉ re-export | Spike S6 đo; tránh 2 000 lần nhảy main thread mỗi giây, tránh trễ cộng dồn 2 đến 3 tầng |
| T8. Lock: dùng helper `lock()` bỏ qua poison (`state.rs:36-38`) cho mọi `Mutex` mới; không giữ lock khi gọi `HostUi` / `WorkspaceHost` | Tránh deadlock chéo UI ↔ host |

## 5. Lifetime và shutdown

### 5.1 Thứ tự khởi động hôm nay

`main.rs:145-237`: env PATH mac (`:147`) → `ShellConfig::from_env` (`:149`) → appearance + strings (`:150-151`) → log (`:153`) → `desk::boot` (`:155`) → `Serve::start`, cổng bận thì báo lỗi rồi thoát (`:156-160`) → `Shell` (`:162-178`) → plugin Tauri (`:183-191`) → setup: capability, folder picker, `desk::wire` (vault, preview, sink, host link, MCP, lifecycle, menu toast, episodes, power, toast health, migrate bridge, update; `desk.rs:33-54`), `remote::host::install`, `disk_map::manage`, `disk_organize::start`, đăng ký `before_stop`, cửa sổ, tray, deep link (`main.rs:198-236`).

### 5.2 Đích

```rust
pub struct HostConfig {
    pub version: String,
    pub serve: core_serve::config::ServeConfig,
    pub data_dir: std::path::PathBuf,
    pub core_bin: std::path::PathBuf,
    pub port: u16,
    pub app_key: String,
    pub pty_origins: Vec<String>,
}

pub enum ShellKind {
    Page(std::sync::Arc<dyn WorkspaceHost>),
    Native(std::sync::Arc<dyn UiEffects>),
}

impl HostCore {
    pub fn prepare(cfg: HostConfig) -> Result<std::sync::Arc<HostCore>, BootError>;
    pub fn attach(self: &std::sync::Arc<Self>, ui: std::sync::Arc<dyn HostUi>, shell: ShellKind);
    pub fn shutdown(&self);
}
```

**Chữ ký `attach` chuẩn duy nhất** (A14, Y7, R2A-09); SPEC-01, SPEC-05, SPEC-06 gọi đúng dạng này:
- `ShellKind::Page(w)`: vỏ Tauri (`NullWorkspace` ở WP-01.2, `PageWorkspace` từ WP-01.4) và test headless (`FakeWorkspace`). `HostCore::workspace()` trả đúng `w`; `effects` là `NullEffects`.
- `ShellKind::Native(fx)`: app GPUI (`WinEffects`) và mac (`MacEffects` qua `UiEffectsCallback`). `HostCore` tự dựng `RoutedWorkspace` (SPEC-01 mục 5.3) từ P3: ở P3 mọi action `Route::Page` tới `PageWorkspace` nói với instance Vue fallback (SPEC-07); P4.0 / P5 đổi dần sang `Route::Native` (`WorkspaceService`). `effects` = `fx`.
- Vỏ không bao giờ tự tạo `WorkspaceService` / `RoutedWorkspace`.

| Bước | Việc | Thất bại |
|---|---|---|
| `prepare` | log, Desk boot + `desk:backup-apply-pending` (`desk.rs:25-31`), serve nhúng (đợi `/health`, `serve.rs:63-86`), tạo `PtyHost` (chưa spawn) | `BootError::PortInUse` / `Start(String)`; vỏ hiện dialog lỗi rồi thoát như `main.rs:113-124` |
| `attach` | gắn sink + host link vào Desk, MCP, remote, disk, organize, episodes, power, lifecycle boot, update start | Lỗi từng phần chỉ log, giống hôm nay (`mcp.rs:87`) |
| UI | vỏ tạo cửa sổ, tray, menu, single instance | thuộc SPEC-05 / 06 / 10 |
| `shutdown` | idempotent (`stopped.swap`, `state.rs:74`); flush đồng bộ `Prefs::flush` (X15); chạy hook trước khi dừng: remote shutdown, power dispose, `lifecycle::clean` (dừng disk map / organize / clean, `desk:run-clean`, `desk:tg-stop`; `lifecycle.rs:338-347`) → `pty.stop()` (`pty.rs:384`, gửi `stop` rõ ràng) → serve stop có deadline 3 s (`serve.rs:98-108`) | Mỗi bước có deadline; quá hạn thì bỏ qua bước đó, không treo thoát |

- Hỏi trước khi thoát (pane còn chạy, file chưa lưu): logic ở `host_core::lifecycle::quit_prompt` (`lifecycle.rs:116`), dialog qua `HostUi::confirm`; vỏ gọi `core.confirm_quit()` (async trên `host-rt`, T4) rồi mới `shutdown()`. Mac gọi `try await core.confirmQuit()`; Windows gửi job, nhận kết quả qua `UiJob`.
- macOS đóng cửa sổ cuối không thoát app (`main.rs:241-247`); quy tắc này ở vỏ, không ở `host-core`.
- PTY sống qua reload webview / đổi UI (child riêng); thoát app bình thường thì dừng PTY như hôm nay; crash hay buộc thoát thì PTY đóng cùng app, mở lại khôi phục bằng `--resume` (mục 2.4). Panic hook của app (cả GPUI và FFI) flush prefs trước khi abort (X15) bằng `try_lock` có deadline 200 ms, không chờ khoá vô hạn (Y12, SPEC-02 C3).

### 5.3 Façade `host-core::facade` (danh sách đủ, Y7)

`ffi-swift` chỉ gọi các hàm dưới đây; thêm hàm thì sửa bảng này trước, cùng PR với SPEC-06 mục 2.1. `layer-rules` so danh sách `pub fn` của `facade` với bảng.

| Hàm façade | Bọc | Dùng ở SPEC-06 |
|---|---|---|
| `prepare(cfg) -> Arc<HostCore>`, `attach(core, ui, ShellKind::Native(fx))`, `shutdown(core)`, `confirm_quit(core) async` | `HostCore` mục 5.2 | 2.1 khởi động, gắn vỏ, mục 3 thoát |
| `install_preview_ipc(core)` | `preview::ipc::install`: cài kênh `ccm:preview` cho vỏ native gắn sau `attach` (mac 2026-12-20, win gọi thẳng trong `core_source`); gọi lại chỉ log "already installed" | 2.1 khởi động |
| `use_layout_kit(cfg)` | `resources::apply_layout_env`: nạp đường dẫn bộ render Layout cho vỏ native khởi động bằng `config_from` (mac 2026-12-23, win đi qua `ShellConfig::from_env`) |
| `boot(core)` | Desk boot + wire (`hosts::call`), `start_mcp`, serve nhúng (`start_serve`, đợi `/health`); `PortInUse` / `Start` như `prepare`. Tách khỏi `prepare` để test façade không bind cổng (WP-06.0) | 2.1 khởi động, mục 3.1 bước 6 |
| `boot_with(core, BootOptions { desk, mcp })`, `config_from(version, args, get) -> HostConfig` | `boot` = `boot_with(BootOptions::default())`; `BootOptions::headless()` tắt Desk + MCP (test, không ghi `orrery-mcp.json`). `config_from` dựng config từ hàm tra cứu (`ShellConfig::from_lookup`), không đọc / ghi env process (WP-HC-WIRE) | 2.1 khởi động |
| `monitor_attach(core, sink) -> (snapshot, MonitorGuard)`, `monitor_send(core, json, reply)` | `HostCore::monitor` (TrustedTap trong process, cùng JSON với WS `/ws`) | cầu tạm cho `FfiCoreSource` tới khi `vm` có frame thật (WP-02.16) |
| `mac_adopt_login_shell_path()` | `mac_env::adopt_login_shell_path` | 2.1 boot phụ, mục 3.1 bước 1 |
| `appearance_bounds()`, `set_appearance_bounds(b)` | `appearance` | 2.1 boot phụ |
| `instance_acquire(data_dir) -> Acquire` | `core_instance::acquire` | mục 3.2 |
| `vm(core) -> VmHandle` (`start(sink)`, `set_focus`, `set_visible`, `focus_session`, `observe(view) -> ObserveGuard`, `send(json)`, `set_rail_context`, `set_inbox_context`, `set_usage_query`, `terminals_json`, `terminal_of_pid`, `answer_plan`) | pump `host-core::monitor` + `core-vm`; frame có `header`, `rail` (heads + `RailDelta`), `inbox`, `usage` (WP-HC-WIRE) | 2.1 view model, SPEC-02 B4 |
| `term_hub(core) -> TermHub` (`open(TermOpen, cols, rows, sink) -> TermPane`, `owners(pids)`, `owner_of(pid)`, `send_keys(owner, bytes)`, `menu_choices(owner)`, `answer_menu(owner, item)` chỉ khi chủ nhân bấm; pane `input` / `resize` / `detach` / `kill` / `bookmarks` / `toggle_bookmark`; event `Ready` có `cols` / `rows`, `Resized`, `Marks`) | `PtyHost::endpoint` + `term_core::PtyClient` trên runtime riêng (token, URL không qua FFI). Byte qua UniFFI `Vec<u8>` (WP-06.0), C ABI `orrery_term_*` để sau khi S2 đo | 2.1 terminal, SPEC-03 mục 4.2 |
| `web_boot(core, slot) -> WebBootDto`, `web_nav(kind, url) -> NavDecision`, `ipc_dispatch(core, page, ch, args)` (sync, gọi ngoài main thread; WP-HC-WIRE) | `web`, `ipc::dispatch` | 2.1 webview, SPEC-07 |
| `tray_state(core) -> TrayState` | `HostCore::tray_state` (hàm của `HostCore`, không thuộc `HostUi`; SPEC-01 mục 4.1) | mục 5.2 |
| `flush_prefs(core)` | `Prefs::flush` (quit, trước installer update, relaunch; X15) | mục 3 thoát, 9 |
| `handle_link(core, url)` | `hc::links::handle` (deep link, qua `LinkRate` / `LinkGate`) | mục 3.2, 5.6 |
| `notice_reply(core, ev)` | WP-HC-WIRE: `VmHandle::reply_bytes` (item inbox còn đúng `stamp` + pane, plan `Text`, `clean_answer_text`) rồi `TermHub::send_keys(pane, text + Enter)` (ngoại lệ #10, R3 C6; SPEC-01 mục 13.1, WP-01.19) | notification có ô trả lời |
| `appearance_zoom(data_dir) -> f64`, `set_appearance_zoom(data_dir, level) -> f64` | `appearance::Store` field `zoom` (clamp `clamp_zoom`, giữ nguyên field khác của `shell-appearance.json`); `ffi-swift` không đọc / ghi zoom trực tiếp | mục 5.5 cỡ chữ UI |
| `api_failure(text) -> Option<ApiFailure>` | Phân loại chuỗi lỗi của `ipc_dispatch` (`denied`, `notFound`, `busy`, `cancelled`, `invalid`, `failed`, `unknown`; dạng `code: detail` hoặc JSON) để FFI dựng lỗi có type (FFI-GAPS) | SPEC-06 mục 2.1 lỗi API |
| `set_look_bounds(core, bounds)`, `look_bounds(core) -> Option<Bounds>` | `HostCore::look` (Store giữ trong process, lần lưu `look` sau không ghi đè bounds; FFI-GAPS) | 2.1 boot phụ, cửa sổ chính |
| `login_item_get(core)`, `login_item_set(core, on)` | `host-core::autostart` (LaunchAgent plist, SPEC-10 mục 3.5) | mục 5.5 |
| `log_line(level, tag, text)`, `install_panic_hook(core)` | `log`, panic hook | mục 7, mục 6 |
| `e2e_attach(core, adapter)` (chỉ feature `e2e`) | crate E2E (SPEC-09) | 8.1 |
| `ws_save_panes(core, ...)` | `WorkspaceService` lưu danh sách pane | mục 5.5 |
| `ws_wake(core, keys) -> Vec<String>` | `WorkspaceService` đánh thức pane đang parked theo key (MAC-WIRE-2) | mục 5.5 |
| `ws_take_requests(core) -> PaneRequests` | hàng đợi yêu cầu pane do MCP, phone, Telegram hoặc link gây ra (`service/requests.rs`, max 64, mỗi yêu cầu lấy đúng 1 lần); vỏ gọi khi `workspace_changed` và lúc core sẵn sàng (MAC-N7) | mục 5.5 |
| `mcp_pane_facts(core, pty_id) -> Option<McpFacts>` | `HostCore::mcp_link().reg.mcp_state(pty_id)` (None khi server MCP tắt; id chưa đăng ký trả `McpFacts::default()`); `ffi-swift` gọi `core_vm::workspace::pane_state::mcp_missing_for` để ra nhãn "thiếu MCP" (PHD-015) | mục 5.5, header pane mac |
| `notify_levels_get(core) -> Option<String>` / `notify_levels_set(core, raw) -> bool` | đọc / ghi `ccm.notify.projects` trong `HostCore::prefs()` (một nguồn duy nhất; `Facts::read`, `services::level_gate` cho toast / push đọc cùng key); `ffi-swift` bọc `notify_levels_load` / `notify_levels_save` | mục 5.5, mức thông báo project mac (RAIL-018) |
| `shell_notice_title(core, command, code, ms) -> String` | `services::shell_notice::title`: tiêu đề thông báo lệnh shell xong theo locale của host, lệnh gộp 1 dòng, che secret, max 80 ký tự; đang share thì trả chuỗi ẩn nội dung (MAC-C3) | mục 5.5 |

Ngoài bảng hàm, façade chỉ có `pub use` (không phải `pub fn`; gồm `row_hash`, `relocate_row` của `term_core::anchor`, MAC-B13B) để `ffi-swift` không chạm module khác: kiểu `Bounds`, `AppearanceStore`, hằng `APPEARANCE_FILE`, module `autostart`, `channel`, `tray_state`, `tray_waiting` (hàm thuần, không giữ state). Test `ffi_swift_uses_only_facade` chỉ chấp nhận đường `host_core::facade::...`.

Hàm `ui-api` theo domain nhận `&HostCore` (type mờ do façade re-export), nên Swift gọi API có type mà không đi qua module khác của `host-core`.

## 6. Error model

| Lớp | Kiểu | Quy tắc |
|---|---|---|
| `core-desk` | `DeskError` (`apps/core/crates/core-desk/src/lib.rs:51`) | Giữ nguyên |
| `host-core` | `HostError { Unknown(String), Args(&'static str), Denied, Unavailable, Failed(String) }` + `impl From<DeskError>` | Thay `Result<Value, String>` ở module dời sang; chuỗi wire cho webview giữ y hệt (`"not ported: ..."`, `desk.rs:101-106`; `"denied"`, `ccm.rs:330`) để Vue không đổi |
| `ui-api` | `UiError { code: ErrorCode, detail: Option<String> }`, `serde` | `detail` không chứa path tuyệt đối của user, env, token, argument tool thô (hard rule CLAUDE.md) |
| `ffi-swift` | `#[derive(uniffi::Error)] enum OrreryError` ánh xạ 1-1 `ErrorCode` | Swift `throws`, không string-matching |
| MCP | giữ mã lỗi hiện có `unavailable`, `caller`, `failed`, `limit`, `target`, `busy` (`core-desk/src/mcp/parse_page.rs:7`) | `WorkspaceHost` trả đúng các mã này |
| Panic | release giữ `panic = "abort"` (`apps/shell/Cargo.toml:79-84`, `apps/core/Cargo.toml:15-20`) | Code `host-core` không `unwrap` trên dữ liệu ngoài; panic qua biên UniFFI khi abort: chưa kiểm, đưa vào spike S2 / S6. Hệ quả của panic trong process (UI, serve, remote, MCP chết cùng lúc) được giảm bằng: panic hook flush prefs + ghi crash file vào data dir (bug report lấy được); PTY đóng cùng app, mở lại khôi phục bằng `--resume` (mục 2.4). E2E `app crash {where: ui, host-thread, ffi}` thuộc SPEC-09 |

## 7. Logging

- Giữ `log::install(data_dir, version)` (`apps/shell/src/log.rs`): ghi stderr vào `<data>/shell.log`, xoay vòng 2 MB sang `shell.old.log` (`log.rs:5-7`, `log.rs:21-28`); bật / tắt bằng `CCM_SHELL_LOG` (`docs/env.md:32`, đọc ở `log.rs:66`, hàm `wanted` ở `log.rs:9-15`). Dời nguyên module sang `host-core`.
- Tag dòng log: `[host]` (host-core), `[win]`, `[mac]`, `[vm]`, `[term]`; module dời sang giữ tag cũ `[shell]` tới P12 để grep log cũ vẫn khớp.
- Swift: `os.Logger(subsystem: "dev.ccm.monitor")` cho log UI; lỗi đáng gom vào bug report thì chuyển sang Rust qua `ffi_swift::log_line(level, tag, text)` để vào `shell.log`.
- Không thêm `tracing` ở P1-P2 (A9). Xem lại ở G5 nếu cần đo độ trễ theo span.
- Cấm log: nội dung session, env, secret, token PTY / MCP, argument tool thô (hard rule CLAUDE.md). `layer-rules` thêm test quét `eprintln!` chứa `token` / `key` trong `host-core` (cảnh báo, không fail, để người review xem).

## 8. Cấu hình môi trường

| Biến | Đọc ở | Native |
|---|---|---|
| `CCM_PORT`, `CCM_APP_KEY` (vỏ tự sinh), `CCM_WEB_DIST`, `CCM_DATA_DIR`, `CCM_TOAST_LINK`, `CCM_TOAST_BACKEND`, `CCM_STATUSLINE_COMMAND` | `apps/shell/src/config.rs:134-181` (vỏ ghi đè rồi chuyển cho `ServeConfig::from_vars`, `config.rs:146-165`) | `host_core::config::HostConfig::from_env` giữ đúng logic; `CCM_WEB_DIST` chỉ cần khi có webview fallback |
| `CCM_SHELL_WEBVIEW_DIR` | `config.rs:168` | Đổi nghĩa: thư mục dữ liệu WebView2 / WKWebView của webview con. Giữ tên |
| `CCM_CORE_BIN` | `config.rs:176` | Giữ |
| `CCM_SHELL_LOG`, `CCM_KEYRING_SERVICE`, `CCM_UPDATE_FEED`, `CCM_REMOTE_PORT`, `CCM_LAYOUT_*`, `CCM_E2E_*` | `docs/env.md:31-37`, `config.rs:49-60` | Giữ |
| `CCM_HOST_RPC` | vỏ ép tắt (`config.rs:162`) | Giữ ép tắt |
| `CCM_ELECTRON_*` | `legacy.rs` | Giữ tới khi gỡ import Electron (ngoài phạm vi) |
| `ORRERY_API`, `ORRERY_TOKEN` | bơm vào env pane agent (`pty.rs:158-159`) | Giữ |
| `ORRERY_E2E_PORT`, `ORRERY_E2E_TOKEN` (mới) | E2E bridge native (PLAN mục 7 L5) | Chỉ build E2E; tên cờ cuối cùng theo SPEC-09 / SPEC-10 (thống nhất với `CCM_E2E_*`, R1A-11) |

Quy tắc: biến app đọc dùng `CCM_`; biến bơm vào process con dùng `ORRERY_`; mọi biến mới ghi vào `docs/env.md` cùng PR.

## 9. Bảo mật

| Chủ đề | Hôm nay | Đích |
|---|---|---|
| App key HTTP / WS `/ws` | Sinh 32 byte mỗi lần chạy (`config.rs:143`), header `x-ccm-app` hoặc cookie `ccm_app` (`apps/core/crates/core-http/src/cookie.rs:16-29`); serve thoát nếu thiếu key mà không `--dev` (`core-serve/src/lib.rs:76-79`) | Giữ cho webview fallback và client ngoài. UI native không cần key (monitor trong process). Key không bao giờ vào `core-vm`. **Ngoại lệ có tên (R1A-14)**: `WKWebView` tạo trong Swift phải tải URL có key và init script có bridge token; đi qua `host_core::facade::web_boot(slot) -> WebBootDto { url, init_script }`, Swift chỉ chuyển nguyên DTO cho `WKWebView`, không log, không lưu; test `no_secret` có allowlist đúng 1 type này. Phương án thay nếu S5 cho phép: Rust đặt cookie `ccm_app` qua `WKHTTPCookieStore` để URL không chứa key |
| Lệnh từ page | Chỉ webview có origin = app origin (`ccm.rs:328`, `state.rs:45-47`); ask/reply chỉ nhận từ `main` (`ccm.rs:119-121`) | Bridge webview fallback kiểm frame chính + origin; native gọi thẳng `ui-api` |
| Token PTY | 32 byte, qua stdin, subprotocol `ccm.pty.<token>`, Origin trong danh sách (`pty.rs:310-311`, `core-pty/src/ws.rs:36-40`); env child chỉ 11 key (`pty.rs:26`) | Thêm origin `orrery-native://app` (mục 2.4). Token chỉ sống trong `HostCore` và `term-core`; không qua FFI sang Swift (Swift nhận byte, không nhận URL / token). Token đổi mỗi lần `orrery-core` khởi động, không ghi ra file |
| Khi không còn page | Page là chỗ duy nhất trả lời `ccm:orrery`; không có page thì MCP trả `unavailable` (`mcp.rs:37`, `state.rs:57`) | `WorkspaceService` trong `host-core` trả lời từ model workspace của `core-vm`; không có cửa sổ vẫn trả lời được, không chờ UI thread |
| MCP | Bind loopback cổng ngẫu nhiên (`server.rs:173`); `Host` phải đúng `127.0.0.1:<port>`, có `Origin` là từ chối, Bearer 64 hex (`core-desk/src/mcp/rpc.rs:96-115`); token theo pane, file config chỉ ghi tên env (`mcp.rs:13`, test `mcp.rs:95-100`) | Giữ nguyên; MCP server dời cùng `host-core`, không phụ thuộc UI |
| Secret ra UI | Cấm (hard rule) | Cơ chế chính: kiểu `Masked<T>` (SPEC-02 A6) cho mọi giá trị nhạy cảm, serialize ra chuỗi đã che. Test phụ `ui-api` bằng `syn`: không field công khai nào có tên trong danh sách cụ thể `app_key`, `token`, `secret`, `password`, `api_key`, `bot_token`, `pat` mà kiểu không phải `Masked<_>`; không quét chữ `key` chung chung (pane key, i18n key, `PrefKey`, chord key) để tránh báo nhầm (R1A-30) |
| Keychain | `keyring` (`apps/shell/Cargo.toml:38`), service theo `CCM_KEYRING_SERVICE` | Sửa bug trước khi dời (WP-01.V, X12): `Keyring::get` nuốt lỗi bằng `get_password().ok()` (`apps/shell/src/vault.rs:27-28`) nên `Vault::master(create=true)` coi lỗi đọc là "chưa có" và sinh master key mới đè lên (`vault.rs:168-182`), `available()` gọi `master(true)` (`vault.rs:206-207`). Đích: phân biệt "không có" với "lỗi đọc", lỗi thì không tạo key mới. Sau đó dời `vault.rs` sang `host-core` |
| Ngoại lệ core principle | 10 ngoại lệ (`docs/core-principle.md`; #10 thêm 09/12/2026, R3 C6: ô trả lời trên notification) | Ngoại lệ 1 đến 9 không đổi. Đường gõ phím vào pane (ngoại lệ 1 đến 7, 9, 10) đi qua `WorkspaceService` (một bản cài cho 2 nền tảng) thay page; mỗi đường giữ đúng điều kiện (click của chủ nhân, menu signature, remote off mặc định) và có test hồi quy riêng một lần ở SPEC-01 / SPEC-08a, không phải test 2 lần theo nền tảng |

## 10. Quy ước đặt tên

| Loại | Quy ước | Ví dụ |
|---|---|---|
| Crate | kebab-case, không tiền tố `core-` cho crate mới phía UI | `host-core`, `ui-api`, `core-vm`, `term-core` |
| Trait vỏ | danh từ, hậu tố `Host` / `Ui` / `Effects` | `HostUi`, `UiEffects`, `WorkspaceHost` |
| Cài đặt trait | `<Vỏ><Trait>` | `TauriUi`, `PageWorkspace` (Tauri); `WinUi`, `WinEffects` (GPUI); `MacUiBridge` (Rust phía FFI) + `MacUi`, `MacEffects` (Swift). `WorkspaceService` là cài đặt Rust duy nhất của `WorkspaceHost` cho native, không có `WinWorkspace` / `MacWorkspace` |
| Fake cho test | `Fake<Trait>` trong `host_core::testing` (feature `testing`) | `FakeUi`, `FakeEffects`, `FakeWorkspace` |
| Hàm `ui-api` | `<domain>::<verb>_<object>` snake_case | `remote::pair_start()`, `disk::organize_plan()` |
| Event | giữ chuỗi `ccm:*` làm id; enum Rust `UiEvent::RemoteChanged(..)` có `const NAME` | `"ccm:remote-changed"` (`remote/mod.rs:153`) |
| Action workspace | giữ chuỗi hiện có làm id (`session.open`, `ws.menu`...), enum `WorkspaceAction` | SPEC-01 mục 4 |
| Swift | module `OrreryCore`; type FFI không tiền tố, Swift view hậu tố `View`, model hậu tố `Model` | `SessionModel`, `MonitorView` |
| Test id E2E | `<feature>.<phần>.<khoá>` theo SPEC-09 (nguồn duy nhất của E2E bridge, R1A-10), dùng chung 2 app | `monitor.card.<id>`, `workspace.pane.header` |
| Thread | tên ngắn có nghĩa | `host-rt`, `core-serve`, `remote`, `pty-control` |
| Data dir / app id | không đổi (`ccm`, `dev.ccm.monitor`, "Agent Monitor"; DECISIONS C13) | |

## 11. Liên hệ với các spec khác

| Spec | Nhận gì từ SPEC-00 |
|---|---|
| SPEC-01 | `host-core`, `HostUi`, `UiEffects`, `WorkspaceHost`, `WorkspaceService`, thứ tự dời module, vault (WP-01.V), PTY đóng cùng app (WP-01.17), dịch vụ nền P4.0 |
| SPEC-02 | `ui-api`, `core-vm` thuần, pump `host-core::monitor`, `TrustedTap`, `core-prefs`, `ui-base` (i18n, theme runtime) |
| SPEC-03 | `term-proto`, `term-core`, origin `orrery-native://app`, quy tắc token không qua FFI |
| SPEC-04 | Token / i18n sinh vào `ui-base`, `core-syntax` cho widget code editor |
| SPEC-05 / 06 | `WinUi` / `MacUi`, `UiEffects`, threading T5 / T6, quy tắc tầng của `apps/win`, `apps/mac`, façade `ffi-swift -> host-core::facade` |
| SPEC-07 | Bridge webview fallback dùng `host_core::ipc::dispatch`; 1 instance Vue; `web_boot` |
| SPEC-09 | `layer-rules`, fake host, E2E bridge (giao thức, test id, crate), crash test |
| SPEC-10 | Thứ tự `prepare` / `attach` / `shutdown`, crate `core-instance` (bảng 3.1), `instance.json` (chỉ app ghi) |

## 12. Rủi ro kiến trúc

| Rủi ro | Mức | Giảm |
|---|---|---|
| `host-core` kéo nhiều dependency vào `apps/core/Cargo.lock`, `cargo test` core chậm hơn | TB | Đo thời gian `cargo test -j 4` trước / sau WP-01.0; nếu tăng > 30% thì tách `host-core` thành workspace riêng như `apps/shell` |
| `TrustedTap` lộ cho remote do nhầm | Cao | Kiểu năng lực trao 1 lần qua `TapSink`, không có constructor công khai; test remote chỉ thấy bản lọc |
| Gọi `HostUi::confirm` từ UI thread gây treo | Cao | T4 debug assert; `confirm_quit` async; test GPUI / XCTest gọi thử từ main thread phải panic ở debug |
| Dồn lô event (T7) làm trễ hiển thị chờ menu | TB | Gom 1 chỗ, bảng event khẩn chung flush ngay; đo ở S6 |
| 2 lock file lệch bản `tokio` gây hành vi khác giữa Tauri và native | Thấp | Test so lock (mục 3.2) |
| UniFFI + `panic = "abort"` | TB | Spike S2 / S6 xác nhận; nếu cần unwind thì profile riêng cho `ffi-swift` |
| Process app crash giết serve, remote, MCP, terminal | Cao | Chấp nhận (chốt C10/C22): PTY đóng cùng app, mở lại khôi phục bằng `--resume`; panic hook flush prefs |
| App và `orrery-core` cùng ghi 1 file trạng thái, mất token hoặc `ctlToken` | Cao | Tách 2 file 2 chủ (A15); `layer-rules` quét tên file; test `expiry_does_not_touch_instance_json` |
| `host-core` phụ thuộc `core-vm` làm `core-vm` bị kéo theo IO | TB | Cạnh một chiều, `layer-rules` quét thread / IO trong `core-vm` |

## 13. Câu hỏi mở

1. `host-core` để trong workspace `apps/core` (đề xuất) hay workspace riêng? Phụ thuộc kết quả đo mục 12 dòng 1.
2. ~~`StoreTap` giữ JSON hay thêm kênh có type ngay P2?~~ Đã chốt: thêm `attach_typed` (SPEC-02 B3); S6 chỉ đo.
3. Có cần `orrery-core` thứ 2 (disk) giữ là child riêng trên native không, hay gộp vào process app? Đề xuất giữ child (cách ly crash khi quét đĩa); chủ nhân duyệt.
4. ~~Swift có cần gọi `host-core` cho việc ngoài `ui-api`?~~ Đã chốt: chỉ qua `host-core::facade` (A13).
5. Runtime remote và serve có gộp vào `host-rt` sau G5 không? Đề xuất để sau G5, chỉ khi đo thấy lợi RAM / CPU.
6. ~~`CCM_PTY_GRACE`~~ Đã chốt (C10/C22, 09/12/2026): không giữ session; crash hay buộc thoát thì PTY đóng cùng app, mở lại khôi phục bằng `--resume`.
7. Có thêm tiến trình giám sát nhỏ tự mở lại app sau crash (R1A-01 đề xuất) không? Đề xuất chưa làm ở P1; xét sau G5 nếu chủ nhân muốn.
8. ~~`crossAttach`~~ Đã chốt (R3 C23): không gắn chéo kênh; đóng hết terminal cũ, khôi phục bằng `--resume` (mục 2.4 bước 3).
9. ~~`forceQuit`~~ Đã chốt (C10/C22, 09/12/2026): buộc thoát xử lý như crash, PTY đóng cùng app, mở lại khôi phục bằng `--resume`.

## Lịch sử sửa

- R1, 09/12/2026: áp X1, X2, X4, X5 (nhắc), X12 (nhắc), X15 (shutdown flush), X17, X19 (`core-syntax`), X23 (F9); R1A-01, R1A-02, R1A-04, R1A-10 (test id), R1A-13, R1A-14, R1A-15, R1A-16, R1A-25, R1A-28, R1A-30, R1A-36; R1B-02, R1B-14 (stale khi lag), R1B-15 (panic hook, crash file). Thêm A11 đến A13, mục 2.4 chế độ giữ session, bảng 3.1 thành bảng chuẩn.
- R2, 09/12/2026: áp Y2 (`pty-session.json`, A15, mục 2.4, 5.2, 9, 12), Y3 (F8 nguồn summary suốt P4), Y7 (`core-instance` vào A1, 1.1, 1.2, 3.1; `URGENT_EVENTS` sang `ui-base`; cạnh `core-vm -> core-syntax`; façade đủ hàm mục 5.3; một chữ ký `attach` A14 + mục 5.2), Y12 (panic hook `try_lock` 200 ms); R2A-03, R2A-07 (gồm `autostart` sang `host-core::autostart`), R2A-09, R2A-10 (phần SPEC-00), R2A-16 (cây `apps/win` theo SPEC-05 1.2), R2A-21 (F8), R2A-25 (`Orrery.exe`); R2B-05 (thứ tự khởi động, kiểm `proto`, gắn chéo kênh). Thêm câu hỏi 8, 9.
- R3, 09/12/2026: áp Z3 (mục 1.1, 1.2: mọi thứ workspace trong `apps/core/crates/host-core/src/workspace/`, `WorkspaceService` ở `workspace/service/`, chủ WP-01.14), Z8 phần cây thư mục (thêm `apps/web-host`, `apps/e2e-native`, `docs/qa/native/`, `docs/perf/native/`, `.planning/native-ui/qa/`, bảng tên thư mục spike `s0-pin` đến `s8-pty-keep` kèm WP chủ; R3-10), X21 (mục 1.3 bỏ chữ "rev GPUI", trỏ cặp pin WP-05.0; R3-18), S8 trỏ 01.S8 (đã bỏ, C10/C22).
- Áp trả lời R3, 09/12/2026: `reviews/ANSWERS-R3.md` C3 + C9 (webview lâu dài chỉ còn Browser pane; treemap / sunburst, Layout / Drawable / Flutter preview port native; fallback strangler giữ tạm), C6 (10 ngoại lệ, đường ngoại lệ #10 qua `WorkspaceService`), C18 (không Sparkle, updater tự viết), C23 (không gắn chéo kênh, mục 2.4 bước 3, câu 8); C10 / C22 ghi nhãn chờ ở A4, mục 2.4, 9, env, câu 6, 9.
- Chốt C10/C22, 09/12/2026: không giữ terminal khi crash lẫn buộc thoát, bỏ chế độ giữ session (`reviews/ANSWERS-R3.md` mục "Chốt C10 / C22", chi tiết `reviews/C10-C22-applied.md"): A4, A15, cây `spikes/` bỏ `s8-pty-keep`, `host-core` / `core-instance` trong bảng crate, mục 2.4 viết lại (PTY đóng cùng app), luật quét file, bảng thứ tự khởi động bỏ dòng `pty-session.json`, mục 5.2, panic, env bỏ `CCM_PTY_GRACE`, token, bảng spec, rủi ro, câu 6, 7, 9.
- WP-LAYER-FIX, 16/12/2026: bảng 5.3 thêm `appearance_zoom`, `set_appearance_zoom`, `api_failure`, `set_look_bounds`, `look_bounds` + các `pub use` của façade; mục 3 thêm `qrcode` (tắt default features) cho `core-vm`, `streaming-iterator` cho `core-syntax`; `apps/win` dùng `e2e-host` / `e2e-proto` (feature `e2e`, optional, như `ffi-swift`).
