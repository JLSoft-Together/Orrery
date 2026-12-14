# EXECUTION: vận hành giai đoạn code (native UI)

Bản 1, 09/12/2026. Tài liệu cho main agent (Claude hoặc Codex) chạy pha code **một mạch**: chọn WP, giao subagent code, subagent tự kiểm, agent review, main nghiệm thu, commit + push theo đợt, đóng cổng. Nguồn phạm vi: `PLAN-native-ui.md`; quyết định: `DECISIONS.md`; chốt review: `reviews/RESOLUTIONS-R1.md`, `-R2.md`, `-R3.md` (Z2, Z4, Z7, Z8); danh sách WP máy đọc: `wp.json` (sinh bởi `node scripts/wp-index.mjs`, không sửa tay). Câu trả lời r3 (C1 đến C34) ở `reviews/ANSWERS-R3.md` là chuẩn bắt buộc; C10 / C22 đã chốt 09/12/2026: không giữ terminal khi crash lẫn buộc thoát (PTY đóng cùng app, mở lại khôi phục bằng `--resume`); không còn nhãn chờ.

Chuẩn cột WP (Z4, mọi spec): `id | phase | máy | tên | file chạm | bước | test | xong khi (agent / cổng) | phụ thuộc | size`. `máy` ∈ `win`, `mac`, `any`, hoặc `win, mac` (WP hai nửa, `wp.json` ghi `machine: "both"`). EXECUTION đọc theo chuẩn này; spec chưa sửa xong thì lấy `platform` trong `wp.json` và ánh xạ ở mục 1.2.

## 0. Thứ tự đọc khi mở phiên mới

**Ưu tiên số 1 (chủ nhân, 09/12/2026): hiệu năng phải nhanh, mượt và ổn định.** Khi phải đánh đổi giữa hiệu năng / ổn định và tính năng, độ giống bản cũ, tốc độ làm hay độ đẹp code thì chọn hiệu năng / ổn định. Cụ thể: không chặn UI thread (IO, parse, diff, git, FFI chậm đều chạy nền); khung hình ổn định 60 fps khi cuộn, resize, gõ phím; gõ phím tới hiện chữ < 16 ms, mở app < 1,5 s; không rò RAM / handle qua soak 8 giờ; không crash, lỗi phải bắt và hồi phục được; mọi WP chạm đường nóng (terminal, list dài, event stream, render) có test hoặc benchmark đo được, hồi quy hiệu năng là lỗi chặn cổng như lỗi chức năng. Review mỗi WP có mục bắt buộc "Hiệu năng / ổn định": việc gì chạy trên UI thread, cấp phát trong vòng lặp vẽ, lock giữ lâu, kênh không giới hạn, `unwrap` / `force unwrap` trên đường chạy thật, retain cycle, timer không dừng khi ẩn.

1. File này (mục 5 vòng đời WP, mục 8 pipeline).
2. `node ~/.claude/jin/scripts/pipeline.mjs status --dir /Users/jin/work/web/Orrery` (phase đang chạy, câu đang chờ).
3. `.planning/native-ui/wp-status.json` (trạng thái từng WP) và `PROGRESS.md` (tóm tắt hiện tại).
4. HANDOFF mới nhất trong `.planning/` nếu có.
5. Spec của WP sắp giao, chỉ mục được trỏ; không đọc cả spec.

## 1. Máy chạy, đồng bộ 2 máy, song song 2 nền tảng

### 1.1 Bảng máy

| Việc | Máy | Lý do |
|---|---|---|
| `apps/win` (GPUI, `windows` crate, WebView2, `tray-icon`, toast AUMID, NSIS, Narrator) | `win` | Không biên dịch được trên mac |
| Spike `s0-pin`, `s1-term-win`, `s4-tray-win`, nửa Windows của `s5-webview`, `s3-ime` với Unikey / EVKey | `win` | GPUI + IME Windows |
| Code Rust có `#[cfg(windows)]` (job object, Run key, named pipe `core-instance`, mutex `dev.ccm.monitor-sim`) | `win` để chạy test | Test `cfg` chỉ chạy trên đúng OS |
| `apps/mac` (SwiftUI, XcodeGen, `OrreryCore.xcframework`), `scripts/mac-core.mjs`, notarize | `mac` | Chỉ có Xcode trên mac |
| Spike `s2-term-mac`, `s6-uniffi-mac`, `s7-editor-mac`, nửa mac của `s5-webview`, `s3-ime` với bộ gõ macOS | `mac` | SwiftTerm, UniFFI, TextKit |
| Code Rust có `#[cfg(target_os = "macos")]` (Unix socket `ctl.sock`, LaunchAgent, Keychain) | `mac` để chạy test | Như trên |
| Crate chung trong `apps/core/crates` (`host-core`, `ui-api`, `ui-base`, `core-prefs`, `core-instance`, `core-vm`, `term-proto`, `term-core`, `core-syntax`, `ffi-swift` phần Rust, `e2e-proto`, `e2e-host`, `layer-rules`) | `any` | `cargo test` chạy được trên cả 2 |
| `apps/web` (embed mode, cờ dịch vụ), `apps/web-host`, `apps/e2e-native` (runner Node), `scripts/*.mjs` | `any` | Node + vitest |
| `apps/shell` (Tauri 4.2.x trong P1, P2) | `any`; E2E CDP mốc 4.1 chạy theo WP-09.0 | Tauri build được cả 2 |
| Soak 8 giờ, ma trận instance trên VM, E2E đầy đủ ban đêm | máy của nền tảng đó, chạy một mình | SPEC-09 mục 7.5 |

### 1.2 Ánh xạ `platform` của `wp.json` sang hàng đợi

| `platform` | `máy` | Hàng đợi mặc định | Đóng WP khi |
|---|---|---|---|
| `win` | `win` | Windows | test xanh trên Windows |
| `mac` | `mac` | Mac | test xanh trên mac |
| `both` | tách 2 nửa `#win`, `#mac` | mỗi nửa vào hàng đợi máy đó | mỗi nửa đóng riêng; WP `done` khi cả 2 nửa `done` |
| `rust`, `tool`, `web` | `any` | Mac (máy điều phối) | test xanh trên máy làm; nếu chạm code `cfg` OS thì nửa kia chạy `cargo test -p <crate>` ở lần pull kế, ghi `cross: ok` |

Windows được lấy thêm WP `any` khi hàng đợi Windows rỗng: đánh dấu `doing` + `m: "win"` trong `wp-status.json`, commit + push ngay (`chore(wp): claim WP-xx`) rồi mới giao subagent, để máy kia không lấy trùng.

### 1.3 Đồng bộ 2 máy

- Một nhánh làm việc chung: `feat/new_engine_ui`. Không mở nhánh dài khác; WP chạy song song trong cùng gói biên dịch thì subagent dùng `isolation: "worktree"`, main nghiệm thu trong worktree rồi merge về nhánh chung.
- Đầu mỗi đợt và trước mỗi lần push: `git pull --rebase origin feat/new_engine_ui`. Xung đột ở hot file (mục 5.6) main gộp tay; xung đột ở file của WP máy kia thì lấy bản máy kia, báo lại trong PROGRESS.
- Mỗi máy chỉ sửa thư mục của mình: Windows sửa `apps/win`, mac sửa `apps/mac`. Crate chung chỉ sửa khi WP đang `doing` ở máy đó.
- `wp-status.json` giữ 1 WP mỗi dòng để merge ít xung đột; `.planning/pipeline.json` chỉ main của máy đóng cổng cập nhật.

### 1.4 Song song 2 nền tảng (C17, V1-4, C34)

- Thứ tự nhóm P4 đến P11 theo C17; cổng G<n> chỉ đóng khi cả 2 nửa đạt (V1-4).
- Nửa nhanh chạy trước **tối đa 1 phase**: hàng đợi một máy chỉ nhận WP phase N+1 khi máy kia đã đóng mọi WP của phase N-1 và đang ở phase N. Chạm giới hạn thì máy nhanh làm WP `any` (Rust chung, golden, test, E2E kịch bản) thay vì chờ.
- Chốt C34: lệch tối đa 1 phase giữa 2 nền tảng (như bullet trên); cổng G<n> chỉ đóng khi cả 2 nửa đạt (giữ V1-4).

## 2. Cây thư mục đích sau P3

Tên lấy từ SPEC-00 mục 1.1, SPEC-05 mục 1.2, SPEC-06 mục 1.2, SPEC-07, SPEC-09 mục 4; tên thư mục spike theo R3-10. Thư mục mới thêm vào SPEC-00 mục 1.1 và bảng 3.1 trong cùng commit tạo ra nó, nếu không `layer-rules` báo cạnh lạ.

```
apps/
  core/crates/
    core-*            15 crate có sẵn, giữ nguyên
    host-core/        P1: HostCore, HostUi, UiEffects, WorkspaceHost; P2: monitor pump; P3: workspace::RoutedWorkspace; P4.0: workspace::service (WorkspaceService, WP-01.14), dịch vụ nền; P5: bật bên thực thi 38 action (WP-01.18)
    ui-api/           P1 đến P2: API có type thay kênh ccm:*
    ui-base/          P1 đến P2: i18n Catalog, token theme, secret_mask, fold, URGENT_EVENTS
    core-prefs/       P1: prefs.json
    core-instance/    P1: instance.lock, ctl.sock / named pipe, instance.json, compat
    core-vm/          P2: reducer, derive, workspace model, palette, diff, commit graph
    term-proto/       P2: type giao thức PTY, OscScanner
    term-core/        P2: client PTY WS, phân tích stream, feature grid
    core-syntax/      P6: tree-sitter, span màu (tạo khi tới P6)
    ffi-swift/        P2: façade UniFFI, uniffi.toml, bin uniffi-bindgen
    e2e-proto/        P1 đến P3: Cmd, Reply, NodeInfo, schema.json
    e2e-host/         P3: server WS E2E, chỉ feature e2e
    layer-rules/      P1: test quy tắc tầng
  shell/              Tauri 2, sống tới P12
  win/
    Cargo.toml  Cargo.lock  build.rs  GPUI_PIN.md
    packager/{orrery.toml,preview.toml,installer.nsi,webview2.nsh}
    src/main.rs
    src/{boot,host,os,window,app,vm,ui,ui/kit,features,term,e2e}/
    src/app/web/{host,pool,slot,region,bridge,keys,stats}.rs
    src/app/overlay/*.rs
    tests/
  mac/
    project.yml  Package.swift
    App/
    Sources/{OrreryFFI,OrreryBridge,OrreryUI,WebHost,AppShell,Router,E2EBridge}/
    Sources/Feature{Monitor,Rail,Workspace,Terminal,Files,Editor,Git,AgentTools,Palette,Run,Devices,Settings,Telegram,Remote,Disk,Usage,History}/
    Tests/{OrreryBridgeTests,OrreryUITests,Feature<X>Tests}/
    UITests/
    Frameworks/       OrreryCore.xcframework (sinh, .gitignore)
  web-host/           bridge.js, shim-native.js, routes.json, native-services.json, picker.js
  e2e-native/         package.json (@ccm/e2e-native), run.mjs, lib/, scenarios/<nhóm>/, perf/, adapters/tauri-cdp.mjs, fixtures/, ids.allow
  web/                giữ tới P12
spikes/native/{s0-pin,s1-term-win,s2-term-mac,s3-ime,s4-tray-win,s5-webview,s6-uniffi-mac,s7-editor-mac,s8-pty-keep}/REPORT.md
docs/qa/native/       gates.json, gates/, e2e-baseline-4.1-{mac,win}.csv, e2e-map.md
docs/perf/native/     CSV sampler, gate-times.csv, báo cáo soak
scripts/              gate.mjs, mac-core.mjs, mac-arch-check.mjs, golden-export.mjs, tokens-export.mjs, i18n-export.mjs,
                      lint-ui-strings.mjs, lint-test-ids.mjs, check-no-bridge.mjs, instance-matrix.mjs, parity-ids-check.mjs,
                      e2e-coverage.mjs, e2e-baseline.mjs, compare-shots.mjs, qa-native-map.json, wp-index.mjs
.planning/native-ui/  wp-status.json, wp/<id>.md, wp/<id>-report.md, qa/<nhóm>.md
```

Lệch cần chốt khi sửa R3: SPEC-07 còn ghi `apps/win/src/router.rs`, `apps/win/src/web/bridge.rs`, `apps/win/src/panes/browser/`; theo SPEC-05 mục 1.2 (nguồn đường dẫn Windows duy nhất) router là `src/app/router.rs`, Browser pane là `src/features/browser/`. Agent gặp lệch thì làm theo SPEC-05 và ghi vào báo cáo.

## 3. Quy ước code

### 3.1 Chung

- **Không comment trong code**, mọi loại (`//`, `///`, `//!`, `/* */`, `#`, docstring, `<!-- -->`, TODO, `// region`). Lý do, bất biến, đánh đổi ghi vào `.code_index/` hoặc `.planning/native-ui/`. File cũ có comment thì giữ nguyên, không thêm.
- File ≤ 400 dòng; ViewModel, store, model `@Observable`, reducer module ≤ 300 dòng. Sắp vượt thì tách theo trách nhiệm (parser, mapper, sub-view, use case), không cắt theo số dòng.
- Tìm kiếm bằng `rg` (`rg -n "Symbol" apps/core/crates`, `rg --files -g "*.rs"`), không `grep -r`.
- Reuse trước khi viết: `.code_index/lookup.md`, crate có sẵn, `node ~/.claude/jin/scripts/lib.mjs find <từ> --platform rust` (vd `rust/proc-run`, `rust/instance-lock`).
- Một trạng thái một nguồn: state UI dùng chung ở `core-vm`; Swift và GPUI chỉ giữ bản để vẽ.
- Giới hạn tài nguyên: mọi `cargo`, `xcodebuild`, E2E có `-j $JIN_MAX_THREADS` / `-jobs $JIN_MAX_THREADS` / `--jobs 2`; máy > 90% CPU / RAM thì chờ, không vòng thử lại.

### 3.2 Rust

- Theo skill `rust-conventions` (`~/.claude/skills/rust-conventions/SKILL.md`): `thiserror` theo crate, trait backend + `Fake*` để test, process con có timeout + `kill_on_drop`, `spawn_blocking` cho IO nặng, runtime dựng trước service, `catch_unwind` ở biên UniFFI, không giữ `std::sync::Mutex` qua `.await`.
- Lỗi theo SPEC-00 mục 6: `HostError` (host-core), `UiError { code, detail }` (ui-api, `detail` không chứa path tuyệt đối, env, token, argument tool thô), `OrreryError` (ffi-swift, ánh xạ 1-1 `ErrorCode`). Không `unwrap` / `expect` trên dữ liệu ngoài.
- Log theo SPEC-00 mục 7: tag `[host]`, `[win]`, `[mac]`, `[vm]`, `[term]`, module dời từ shell giữ `[shell]`; không `tracing` ở P1, P2; cấm log nội dung session, env, secret, token.
- Test cạnh module: `#[cfg(test)] mod tests;` trỏ file `tests.rs` cùng thư mục module để file chính dưới 400 dòng; test tích hợp ở `tests/`; golden ở `core-vm/tests/golden`. Test cần máy thật đánh `#[ignore = "lý do"]`.
- Tầng: cạnh crate theo SPEC-00 mục 3.1, `layer-rules` kiểm; `host-core` không kéo `tauri`, `gpui`, `uniffi`, `wry`; `core-vm` không IO, không thread.
- Tự kiểm mỗi WP Rust: `cargo test --locked -j $JIN_MAX_THREADS -p <crate>`, `cargo clippy -p <crate> --all-targets -j $JIN_MAX_THREADS -- -D warnings`, `cargo test -p layer-rules` khi đổi `Cargo.toml`.
- Đếm dòng Rust: chưa có script (R3 mục 4.3). Đề xuất WP-EX.2 mở rộng `mac-arch-check.mjs` thành `scripts/native-arch-check.mjs` quét cả `apps/core/crates/<crate mới>`, `apps/win/src`, `apps/mac/Sources`.

### 3.3 Swift

- Theo skill `ios-swiftui-conventions` phần chung (concurrency, XcodeGen, không sửa `.xcodeproj`), nhưng **SPEC-06 thắng** khi khác: AppKit lifecycle (M1), package `OrreryKit` mỗi feature + tầng 1 target (M2), i18n qua `L10n.t` gọi `ui-base` (SPEC-04 chọn A, không dùng `Localizable.xcstrings`).
- Swift 6, `SWIFT_STRICT_CONCURRENCY: complete` cho mọi target **trừ** `OrreryFFI` (Swift 5 mode, `-strict-concurrency=minimal`); target khác `@preconcurrency import OrreryFFI`. View và model `@MainActor`; không `@unchecked Sendable` hàng loạt.
- Phụ thuộc target theo SPEC-06 mục 1.2: `Feature<X>` chỉ import `OrreryUI`, `OrreryBridge` (+ `WebHost` nếu có pane webview), không import feature khác.
- Không viết lại reducer bằng Swift; model nhận `FrameDto` từ `ffi-swift`.
- Kiểm: `node scripts/mac-arch-check.mjs` (dòng file), build `OrreryKit` với `-warnings-as-errors` trừ `OrreryFFI`, `xcodebuild test -only-testing:<Target>Tests/<Lớp>`. Chưa có swift-format; không thêm tool format khi chưa có WP.

### 3.4 GPUI

- Pin theo SPEC-05 mục 2: `gpui = { package = "gpui-pre", version = "=0.3.16" }`, `gpui_platform = { package = "gpui-pre-platform", version = "=0.3.16" }`, `gpui-component = "=0.13.0"`, ghi ở `apps/win/GPUI_PIN.md` (C8 chốt cặp pin này). Không tự ghép cặp khác; nâng bản là WP `WP-05.U<n>` riêng.
- Vá chỉ qua `[patch.crates-io]` trong `apps/win/Cargo.toml`, mỗi bản vá có `PATCH-<n>.md`. Không chép code GPL của Zed (`terminal_view`); `cargo deny check licenses` xanh.
- API chưa rõ (input cho E2E bridge, chụp ảnh, `#[gpui::test]` cần GPU không): đọc mã `gpui-pre` trong `~/.cargo/registry` hoặc mirror, ghi kết luận vào `.code_index/native-win.md`, không đoán.
- Logic thuần tách khỏi Win32 để `cargo test` chạy được trên mac; `#[cfg(windows)]` chỉ bọc lớp gọi API.

### 3.5 UI, i18n, token, chữ

- Mọi chuỗi UI qua i18n (`t!("khoá")` trên Windows, `L10n.t` trên mac), đủ `en` + `vi`; `lint-ui-strings.mjs` bắt literal.
- Mọi màu qua token theme (22 theme + 4 alias); không rẽ nhánh theo id theme trong component; trạng thái = icon + chữ + màu.
- Không gradient, không blur, không `backdrop-filter` (ngoại lệ đã ghi trong CLAUDE.md: sao Galaxy tĩnh). Không cuộn ngang.
- Font từ bundle, không tải mạng.
- Glossary (`~/.claude/jin/claude/GLOSSARY.md`): chuỗi `vi` và tài liệu không dùng các từ đã bỏ trong bảng general; giới hạn trên viết `max`, hẹn giờ chống treo viết `deadline chờ <cái gì>`, `timer timeout`, `countdown`; không em dash, không dấu chấm giữa làm ngăn cách trong UI (dùng dấu phẩy, `;`, `/`, `|`, `-`). Soát: `node ~/.claude/jin/scripts/glossary.mjs check <file> --all`.

## 4. Chạy dev từng app

### 4.1 Rust chung (`apps/core`)

```bash
cd /Users/jin/work/web/Orrery/apps/core
cargo test --locked -j $JIN_MAX_THREADS -p host-core
cargo clippy -p host-core --all-targets -j $JIN_MAX_THREADS -- -D warnings
cargo test --locked -j $JIN_MAX_THREADS -p core-vm --test golden
cargo test --locked -j $JIN_MAX_THREADS -p layer-rules
```

Windows dùng PowerShell (Git Bash `link` che `link.exe`), thay `$JIN_MAX_THREADS` bằng `$env:JIN_MAX_THREADS`.

### 4.2 Bản Tauri trong P1, P2

```bash
npm run shell:dev
cd apps/shell && cargo test --locked -j $JIN_MAX_THREADS
npm run qa -- --no-e2e
```

### 4.3 Windows (`apps/win`, PowerShell)

```powershell
cd F:\work\web\Orrery
npm run build -w @ccm/web
node scripts/gen-desk-shim.mjs --target=native
cd apps\core; cargo build -j $env:JIN_MAX_THREADS -p core-bin -p core-bridge; cd ..\win
$env:CCM_DATA_DIR = "$env:TEMP\orrery-dev-win"
$env:CCM_WEB_DIST = "F:\work\web\Orrery\apps\web\dist"
$env:CCM_CORE_BIN = "F:\work\web\Orrery\apps\core\target\debug\orrery-core.exe"
cargo run -j $env:JIN_MAX_THREADS
cargo test --locked -j $env:JIN_MAX_THREADS
cargo clippy --all-targets -j $env:JIN_MAX_THREADS -- -D warnings
cargo build --profile qa --features e2e -j $env:JIN_MAX_THREADS
```

Bản dev dùng identifier `dev.ccm.orrery.shell` và data dir tạm nên chạy song song được với Orrery 4.1.x chủ nhân đang dùng; không giữ mutex plugin của bản phát hành.

### 4.4 macOS (`apps/mac`)

```bash
cd /Users/jin/work/web/Orrery
node scripts/mac-core.mjs
cd apps/mac && xcodegen generate && cd ../..
xcodebuild -project apps/mac/Orrery.xcodeproj -scheme Orrery -configuration Debug -derivedDataPath apps/mac/.build/dd -jobs $JIN_MAX_THREADS build
CCM_DATA_DIR=$TMPDIR/orrery-dev-mac apps/mac/.build/dd/Build/Products/Debug/Orrery.app/Contents/MacOS/Orrery
xcodebuild test -project apps/mac/Orrery.xcodeproj -scheme Orrery -destination 'platform=macOS' -only-testing:FeatureMonitorTests/MonitorTests -jobs $JIN_MAX_THREADS
node scripts/mac-arch-check.mjs
```

Cấu hình `QA` (= Release + `ORRERY_E2E`) cho E2E: `-configuration QA`. Tên project / scheme chốt ở WP-06.0.

### 4.5 `apps/web-host`, embed mode, E2E native

```bash
node scripts/gen-desk-shim.mjs --target=native --check
npm test -w @ccm/web -- src/core/lib/embed
npm run dev
node apps/e2e-native/run.mjs --platform auto --group shell --jobs 2
node apps/e2e-native/run.mjs --platform auto --only monitor-rail-filter --jobs 2 --shots-on-fail
```

Embed trong trình duyệt dev: `http://127.0.0.1:5173/?embed=app&chrome=none&view=workspace` (SPEC-07 mục 4.1, 4.8). `npm run dev` cần `CCM_DATA_DIR` riêng.

### 4.6 Quyền build của agent (C31, chủ nhân chốt)

Luật duy nhất về build cho pha code (thay câu ở SPEC-09 mục 9.3; Z2). Cho phép riêng dự án này, ghi ở `.jin/config.json` key `build.agentBuild` (main làm). Rule chung "không tự build verify" của chủ nhân vẫn áp cho mọi project khác. Không còn nhánh B.

| | Quyền |
|---|---|
| Agent được chạy | `cargo test`, `cargo clippy`, `cargo build` debug và `--profile qa`, `cargo run` để đo spike, `xcodebuild` Debug / QA build + test, `node scripts/mac-core.mjs` (không `--release`), `npm run qa`, build debug để QA, E2E nhóm của WP (`--jobs 2`), mọi lệnh trong giới hạn 90% CPU / RAM |
| Agent không chạy | `npm run dist*`, `cargo build --release` cho phát hành, ký, soak 8 giờ, ma trận VM, `--os-input` ban ngày |
| "Xong khi (agent)" | đóng được WP, kể cả dòng "app mở được", smoke E2E nhóm của WP |
| "Xong khi (cổng)" | E2E đầy đủ, soak, QA tay ở cổng |
| P0 spike | agent tự build và đo, ghi `REPORT.md` |

## 5. Vòng đời 1 WP

### 5.1 Trạng thái và nơi lưu

`wp.json` là dữ liệu sinh, chạy lại script sẽ ghi đè, nên **không** thêm cột trạng thái vào đó. Trạng thái ở file riêng `.planning/native-ui/wp-status.json`, 1 WP mỗi dòng, commit cùng code.

```json
{
"WP-05.0": { "s": "done", "m": "win", "model": "sonnet", "commit": "abc1234", "at": "2026-12-10" },
"WP-07.0": { "win": { "s": "doing", "model": "sonnet", "at": "2026-12-10" }, "mac": { "s": "todo" } },
"WP-02.6": { "s": "blocked", "m": "mac", "why": "golden spy asserted chưa chứng minh", "q": "pipeline wait 02.6" }
}
```

| `s` | Nghĩa | Ai đổi |
|---|---|---|
| `todo` | chưa giao (mặc định, không cần ghi dòng) | |
| `doing` | đã giao subagent, có `wp/<id>.md` | main lúc giao |
| `review` | subagent báo DONE, đang review / nghiệm thu, hoặc chờ build của chủ nhân (`wait: "build"`) | main |
| `done` | nghiệm thu đạt, đã commit (`commit` có hash) | main |
| `blocked` | kẹt vì spec sai, câu chủ nhân, phụ thuộc hỏng (`why`, `q`) | main |

WP hai nửa (cột `máy` = `win, mac`, hoặc `any` mà cần cả 2 máy): giao 2 agent cùng id, mỗi agent làm nửa của máy mình; `wp-status.json` tách khoá `<id>@win` và `<id>@mac`; WP `done` khi cả 2 nửa `done`. Hai nửa chỉ sửa thư mục máy mình, phần chung do nửa đến trước làm và nửa kia pull.

Trường thêm: `m` máy, `model`, `cross` (`ok` khi máy kia đã chạy `cargo test` cho WP `any` chạm code `cfg` OS), `why`, `q`. Đề xuất WP-EX.1 viết `scripts/wp-next.mjs`: đọc `wp.json` + `wp-status.json`, in WP sẵn sàng theo `--machine win|mac`, kiểm phase lệch tối đa 1 (mục 1.4) và cảnh báo 2 WP `doing` chạm chung file.

### 5.2 Chọn WP sẵn sàng

WP sẵn sàng khi đủ cả 5: `s` là `todo`; mọi `deps` đã `done` (dep `both` chỉ cần nửa cùng máy nếu WP này cùng máy, còn lại cần cả 2 nửa); `máy` khớp máy đang chạy; không vướng nhãn **[chờ chủ nhân]** trong spec của WP (hiện không còn nhãn nào); `file chạm` không trùng WP đang `doing`. Trong các WP sẵn sàng, ưu tiên WP nằm trên đường găng (`WP-INDEX.md` mục "Đường găng"), rồi WP mở khoá nhiều WP khác (`refs_from` dài), rồi WP nhỏ.

Mỗi lượt giao tối đa 3 subagent viết code cùng lúc (giới hạn máy này: `JIN_MAX_SUBAGENTS` = 4, chừa 1 chỗ cho reviewer). WP cỡ L chia thành bước con trong `wp/<id>.md`, mỗi bước 1 lượt subagent, có mục "Nhật ký".

Thang cỡ duy nhất (R3-15), các spec trỏ về đây: **S** ≤ 2 ngày, 1 lượt subagent; **M** 3 đến 6 ngày, 1 đến 2 lượt; **L** > 6 ngày, bắt buộc chia bước con.

### 5.3 Brief và prompt giao subagent

Brief ngắn ở `.planning/native-ui/wp/<id>.md` (mục tiêu 1 câu, trỏ spec + mục, phạm vi, hot file cấm, model, lệnh tự kiểm, nhật ký). Prompt trỏ tới brief để agent chết giữa chừng thì giao lại được.

Model: `opus` cho WP chạm vault, prefs migrate, `core-instance`, PTY đóng cùng app, remote, MCP, `WorkspaceService`, biên UniFFI, concurrency host-rt, kiến trúc crate; `sonnet` mặc định (UI, feature, test, script, spike thường); `haiku` cho cập nhật `.code_index/`, script nhỏ cơ học, chạy test rồi báo. Mọi spawn ghi `model` tường minh, không dùng `fork`.

```text
Bạn là subagent làm <id> (<tên>) trong /Users/jin/work/web/Orrery, nhánh feat/new_engine_ui. Main điều phối, bạn chỉ làm gói này.
BRIEF: .planning/native-ui/wp/<id>.md
SPEC: .planning/native-ui/<SPEC-xx>.md mục <số mục>, dòng WP <id>. Chỉ đọc mục được trỏ và mục nó tham chiếu.
MÁY: <win|mac>. FILE CHẠM: <danh sách từ cột file chạm>. HOT FILE CẤM SỬA: <danh sách mục 5.6>.
BƯỚC: <cột bước>. TEST: <cột test>.
XONG KHI (agent): <dòng agent tự kiểm>. XONG KHI (cổng, không làm): <dòng cổng>.
PHỤ THUỘC ĐÃ XONG: <id, commit>.
SKILL ĐỌC TRƯỚC: <~/.claude/skills/rust-conventions/SKILL.md | ~/.claude/skills/ios-swiftui-conventions/SKILL.md + SPEC-06 mục 1.2, 2.6 | frontend-design + ui-ux-pro-max cho UI web>.
NGỮ CẢNH: .code_index/lookup.md rồi 1 đến 2 file module; .planning/native-ui/EXECUTION.md mục 3.

LUẬT:
- KHÔNG viết comment trong code, mọi loại (//, ///, //!, /* */, #, docstring, TODO). Lý do / bất biến ghi vào .code_index/<module>.md.
- File ≤ 400 dòng, model / store / reducer ≤ 300 dòng.
- Tìm bằng rg. Mọi cargo / xcodebuild có -j $JIN_MAX_THREADS; E2E --jobs 2; máy > 90% thì chờ.
- Build: được tự build debug / QA và chạy E2E nhóm của WP theo EXECUTION mục 4.6 (C31, `build.agentBuild`), trong giới hạn 90% CPU / RAM. Không build phát hành, không ký, không soak.
- KHÔNG git commit / push / stash / reset / checkout. Không sửa ngoài FILE CHẠM; cần thì ghi vào báo cáo.
- Chuỗi UI qua i18n en + vi, màu qua token; chuỗi vi theo GLOSSARY.md (giới hạn trên viết max), không em dash, không dấu chấm giữa.
- Không đổi giá trị đã chốt ở DECISIONS.md / RESOLUTIONS. Thấy spec sai hoặc thiếu: dừng phần đó, ghi "SPEC SAI: <spec:dòng>, <đề xuất>" vào báo cáo.
- Kiểm bằng text (test, log, tree E2E); chụp ảnh chỉ khi WP có UI và cần nhìn, 1 ảnh sau lần sửa cuối; ảnh tạm xoá khi xong.
- Sau mỗi bước append 1 dòng vào mục Nhật ký của brief.

QUY TRÌNH: 1 AUDIT diff (đúng phạm vi, không code chết, không log secret). 2 REVIEW từng dòng XONG KHI (agent). 3 TEST chạy lệnh tự kiểm, thiếu test cho logic mới thì viết. 4 Cập nhật .code_index/<module>.md của phần mình sửa (không sửa lookup.md, _meta.md: ghi dòng đề xuất vào báo cáo).

BÁO CÁO: ghi .planning/native-ui/wp/<id>-report.md TRƯỚC khi trả lời, khung:
## <id> DONE | PARTIAL | BLOCKED
- Đã đổi: <file, 1 dòng mỗi file>
- Xong khi (agent): <n/m đạt; dòng chưa đạt>
- Xong khi (cổng): CHƯA KIỂM, lệnh cho cổng: <lệnh>
- Test: <lệnh> -> <N pass / M fail>
- Spec sai: <không có | spec:dòng, đề xuất>
- Hot file cần thêm: <file: nội dung | không có>
- Dòng lookup.md / _meta.md đề xuất: <...>
- Commit message đề xuất: <type(scope): mô tả (WP-xx)>
```

### 5.4 Review

Main không đọc cả diff: `git status --short`, `git diff --stat`, rồi đoạn then chốt. Reviewer nhận brief + diff, không nhận báo cáo của agent làm.

| Ngôn ngữ / vùng | Reviewer | Model |
|---|---|---|
| Rust, diff < ~100 dòng vùng thường | `caveman:cavecrew-reviewer` + mục Review của `rust-conventions` | `haiku` |
| Rust, WP M / L | skill `/code-review medium` trên diff WP, kèm mục Review của `rust-conventions` (`unwrap` ngoài test, `Command` thiếu timeout, IO đồng bộ trong `async fn`, lock qua `.await`, log secret) | main |
| Rust chạm vault, prefs, PTY, `core-instance`, remote, MCP, FFI | `/code-review high` + reviewer `general-purpose` | `opus` |
| Swift | `general-purpose` với checklist: SPEC-06 mục 1.2 (tầng target), 2.3 MainActor hop, 2.6 (Sendable, không `@unchecked`), không reducer Swift, i18n `L10n.t`, dòng file | `sonnet` |
| TS / Vue / script Node | `typescript-reviewer` | `sonnet` |
| Diff nhỏ cơ học (index, json, docs) | `caveman:cavecrew-reviewer` | `haiku` |

Reviewer xếp lỗi HIGH / MED / LOW kèm `file:line`. HIGH / MED: `SendMessage` cho agent làm sửa (vòng 1); vẫn fail thì agent mới bậc model cao hơn (vòng 2); vẫn fail thì `blocked`, báo chủ nhân.

### 5.5 Main nghiệm thu

1. `wp/<id>-report.md` có trên đĩa; không có thì coi như PARTIAL.
2. File đổi khớp FILE CHẠM; file lạ thì hỏi agent hoặc revert.
3. Đối chiếu từng dòng "Xong khi (agent)"; dòng chưa đạt mà báo DONE thì chưa đạt.
4. Main tự chạy lại lệnh tự kiểm chính khi nghi ngờ, theo phạm vi WP (không typecheck toàn repo khi WP khác đang dở).
5. Gộp "Hot file cần thêm" (main sửa), thêm dòng `lookup.md` + `_meta.md`, chạy `node scripts/index-check.mjs` (0 đường chết, module ≤ 8 KB). File module mới cho phần native: `host-core.md`, `ui-api.md`, `ui-base.md`, `core-vm.md`, `term-core.md`, `core-prefs.md`, `core-instance.md`, `ffi-swift.md`, `native-win.md`, `native-mac.md`, `e2e-native.md`, `web-host.md`.
6. `node scripts/wp-index.mjs --quiet` nếu spec đổi; `npm run qa -- --no-e2e` (bộ nhanh) xanh trên máy đang làm.
7. Đổi `wp-status.json` sang `done` + hash commit; append 1 dòng `PROGRESS.md`: `- <id> ĐẠT <model>, test <tóm tắt>, review <reviewer>, commit <hash>`.

### 5.6 Hot file (1 chủ là main)

`apps/core/Cargo.toml`, `apps/core/Cargo.lock`, `apps/win/Cargo.toml`, `apps/win/Cargo.lock`, `apps/mac/Package.swift`, `apps/mac/project.yml`, `ui-base` i18n `en.json` / `vi.json`, `themes.json`, `packages/shared/src/types.ts`, `apps/web-host/routes.json`, `apps/web-host/native-services.json`, bảng cạnh của `layer-rules`, `scripts/qa-native-map.json`, `scripts/jin-scripts.json`, `docs/env.md`, `.code_index/lookup.md`, `.code_index/_meta.md`, `wp-status.json`, `PROGRESS.md`. WP tạo crate mới thì được thêm member của chính crate đó vào `apps/core/Cargo.toml` khi không có WP khác đang `doing` chạm file này (main ghi rõ trong brief).

## 6. Cổng

### 6.1 Lệnh, người chạy, nơi lưu (Z7)

Một lệnh mỗi cổng, script là WP mới của SPEC-09 (Z7), làm trong P1 trước G1:

```bash
node scripts/gate.mjs G3 --os win --part fast
node scripts/gate.mjs G3 --os mac --part night
node scripts/gate.mjs G4 --os mac --part manual
```

`gate.mjs` đọc `docs/qa/native/gates.json` (mỗi cổng: lệnh, ngưỡng, máy, người chạy), chạy theo thứ tự, ghi `docs/qa/native/gates/G<n>-<os>-<yyyymmdd>.md` + `.json` (lệnh, exit code, số test, link CSV / ảnh diff), in OK / FAIL.

| Phần | Gồm | Ai chạy |
|---|---|---|
| `fast` | L0, L1, L2, `parity-ids-check`, `e2e-coverage`, lint, `index-check` | main agent, mỗi khi phase gần xong |
| `night` | E2E đầy đủ nhóm, `qa-remote`, `remote-host-real`, `mcp-tools-matrix`, snapshot, soak 1 giờ (G4 đến G11), soak 8 giờ 2 lượt (G5, G12), ma trận instance VM | theo lịch đêm (máy bật, không dùng; gồm E2E `--os-input`, C20); E2E nhóm của WP do agent chạy lúc làm WP (C31); soak 8 giờ và VM do chủ nhân bật |
| `manual` | QA tay checklist `.planning/native-ui/qa/<nhóm>.md`, duyệt ảnh native, video IME | chủ nhân ký trong file kết quả |

G0 chưa có `gate.mjs`: main ghi tay `docs/qa/native/gates/G0.md` (bảng 7 spike: đạt / phương án / ai duyệt, link `spikes/native/<sN>/REPORT.md`, CSV baseline, CSV mốc E2E 4.1). Cổng chỉ đóng khi đủ 3 phần trên mọi nền tảng cổng đó đòi (mục 1.4).

### 6.2 Khi FAIL

| Loại | Làm gì |
|---|---|
| Test đỏ do 1 WP | WP về `review`, `SendMessage` agent cũ hoặc WP sửa mới (test tái hiện fail trước, pass sau); chạy lại đúng phần đỏ |
| Flaky | `--retry 1`; vẫn chập chờn thì ghi vào file cổng + `bug_pool/`, mở WP sửa; không bù bằng script khác pass |
| Ngưỡng hiệu năng (RAM, CPU ẩn, gõ phím, mở app) | WP perf riêng (`opus` nếu do concurrency); báo chủ nhân số đo + ngân sách nhóm SPEC-09 mục 6.6 |
| Spec sai / thiếu | theo mục 10.3 |
| Thiếu máy / VM (câu `machines`) | phần đó chuyển QA tay, ghi lý do trong file cổng |

Cổng FAIL: `pipeline.mjs fail G<n> "<lý do>"`; sửa xong chạy lại phần đỏ rồi `pipeline.mjs done G<n>`. WP phase sau không phụ thuộc phần đỏ vẫn chạy (X8).

### 6.3 Duyệt ảnh native (C32, chủ nhân chốt: duyệt từng màn khi xong)

- Mỗi màn native xong thì chụp ảnh (Win + mac cạnh nhau theo scene x theme, sinh từ `scripts/compare-shots.mjs`) và gửi cho chủ nhân qua Telegram hoặc trang duyệt (nút OK / Sửa, ô ghi chú), không gom theo cổng. Chủ nhân bấm OK thì ảnh vào `baseline/` và từ đó là chuẩn (X13, không so pixel với web).
- WP UI để `review` với `wait: "shot"` tới khi chủ nhân duyệt màn đó; WP khác không phụ thuộc màn đó vẫn chạy.
- Ảnh có script chấm thì không mở; chỉ mở ảnh diff khi FAIL. Ảnh tạm xoá khi xong.

## 7. Nhịp commit / push

- Chủ nhân đã dặn commit + push dần trên `feat/new_engine_ui` (PROGRESS 09/12). Main commit sau khi WP nghiệm thu đạt; subagent không commit.
- Đơn vị: 1 commit mỗi WP; WP S liền nhau cùng crate được gộp 1 commit. `git add <đúng file trong báo cáo>` + `wp-status.json` + `PROGRESS.md` + `.code_index/` liên quan; không `git add -A` / `.`.
- Message tiếng Anh, conventional, có id WP, **không** `Co-Authored-By`, `Generated with Claude` hay trailer nào: `feat(host-core): add HostUi trait and TauriUi (WP-01.2)`, `test(core-vm): golden for rail derive (WP-02.8)`, `chore(wp): claim WP-02.9 on win`.
- Push sau mỗi đợt (lượt WP song song xong + bộ nhanh xanh): `git pull --rebase origin feat/new_engine_ui` rồi `git push origin feat/new_engine_ui`. Mỗi cổng đóng xong push ngay kèm file kết quả cổng.
- Không commit file của phiên khác: trước khi add, so `git status --short` với danh sách file của WP; file lạ (vd hôm nay `apps/mobile/rust_builder/cargokit/run_build_tool.sh`, `.planning/site/...`) để nguyên, báo chủ nhân. Hook fail thì sửa nguyên nhân, không `--no-verify`.
- Chủ nhân rút quyền commit thì main ghi message + danh sách file vào `.planning/native-ui/COMMITS.md`, dừng trước lệnh `git`.

## 8. Pipeline

### 8.1 Pha

Một pipeline cho dự án ở `.planning/pipeline.json` (file có track trong git). Pipeline cũ `v110-modules` đã đóng (`finish`, 09/12/2026); có thể `init native-ui` ngay.

| Pha | Nội dung | Kết thúc khi |
|---|---|---|
| `P0` | 7 spike, baseline Tauri, mốc E2E 4.1 | mọi WP P0 `done` |
| `G0` | file `gates/G0.md`, chủ nhân duyệt pin GPUI (C8), editor TextKit 2 (C9), phương án spike hỏng | `pipeline.mjs done G0` sau khi chủ nhân OK |
| `P1` / `G1` | tách Rust, `ui-api`, `core-prefs`, `core-instance`, PTY đóng cùng app (`--resume`), phát hành 4.2.0 | G1 theo PLAN mục 6 |
| `P2` / `G2` | `ui-base`, `core-vm`, pump, `term-core`, `ffi-swift` | G2 |
| `P3` / `G3` | 2 vỏ native, WebHost, embed, E2E bridge, đóng gói, Preview | G3 |
| `P4.0`, `P4` / `G4` | dịch vụ nền Rust, Monitor + rail | G4 |
| `P5` / `G5` đến `P11` / `G11` | theo C17; G5 xong thì dừng kênh Preview (C13), P6 đến P11 phát thẳng bản chính | G<n> |
| `P12` / `G12` | gỡ fallback, Tauri, release 5.0.0 | G12 |

Phase gối nhau theo phụ thuộc WP thật (X8): `start P3` được chạy khi `P2` còn `running`. Pha chỉ `done` khi mọi WP của nó `done` (cả 2 nửa).

### 8.2 Lệnh

```bash
cd /Users/jin/work/web/Orrery
node ~/.claude/jin/scripts/pipeline.mjs status --dir .
node ~/.claude/jin/scripts/pipeline.mjs init native-ui --phases P0,G0,P1,G1,P2,G2,P3,G3,P4.0,P4,G4,P5,G5,P6,G6,P7,G7,P8,G8,P9,G9,P10,G10,P11,G11,P12,G12 --args ".planning/native-ui/EXECUTION.md" --dir .
node ~/.claude/jin/scripts/pipeline.mjs start P0 --dir .
node ~/.claude/jin/scripts/pipeline.mjs done P0 "12 WP done (gồm 09.8a, 09.17), xem gates/G0.md" --dir .
node ~/.claude/jin/scripts/pipeline.mjs wait G0 "Duyệt G0: pin gpui, editor S7, spike hỏng" --dir .
node ~/.claude/jin/scripts/pipeline.mjs answer "OK G0" --dir .
node ~/.claude/jin/scripts/pipeline.mjs fail G3 "mcp-tools-matrix đỏ 2 tool trên mac" --dir .
node ~/.claude/jin/scripts/pipeline.mjs prompt --dir .
```

Khi cần chủ nhân quyết (câu r3 chưa trả lời mà WP sắp giao cần, duyệt cổng, duyệt ảnh, spec mâu thuẫn quyết định đã chốt): `wait <id-câu hoặc G<n>> "<cần gì>"` (bot Telegram gửi nút OK / Sửa), WP liên quan để `blocked` với `q`, WP khác chạy tiếp. Câu trả lời ghi `DECISIONS.md` rồi `answer`.

Session sau hoặc Codex làm tiếp: `pipeline.mjs prompt` + mục 0 của file này; không hỏi lại chủ nhân điều đã có trong `DECISIONS.md`, `wp-status.json`, `PROGRESS.md`.

## 9. Bắt đầu P0 ngay

Trước khi giao: pipeline cũ `v110-modules` đã `finish`; `init native-ui`, `start P0`; tạo `wp-status.json` rỗng `{}`; không cần hỏi `agentBuild` (đã chốt C31). Tên thư mục spike theo R3-10; mỗi spike tự đủ, không chạm `apps/`.

| # | WP | Máy | Phụ thuộc | Song song | Model | Ghi chú |
|---|---|---|---|---|---|---|
| 1 | WP-09.8a sampler + soak rút gọn (Z6 tách 09.8) | any, chạy đo trên cả 2 | không | có | sonnet | phải có trước số baseline |
| 2 | WP-09.0 mốc E2E 4.1 (129 script x 3 lượt) | win (CDP WebView2) | không | có, chạy đêm | sonnet | ra `docs/qa/native/e2e-baseline-4.1-win.csv` có cột `applies_embed` |
| 3 | WP-09.9 baseline Tauri 4.1.x + adapter CDP | win, mac | 09.8a | chạy đêm, máy rảnh | sonnet | chủ nhân bật lượt đo |
| 4 | WP-05.0 chốt pin + license + mirror | win | không | đầu hàng Windows | sonnet | chủ nhân duyệt câu `gpui` |
| 5 | WP-03.S1 terminal Windows (chủ S1, Z3) | win | 05.0 | với 6, 7 | sonnet | |
| 6 | WP-05.1 spike S4 tray / toast | win | 05.0 | với 5, 7 | sonnet | QA tay toast có nút |
| 7 | WP-07.0 spike S5 (chủ S5, Z3), nửa win | win | 05.0 | với 5, 6 | sonnet | đo cả cách (a) và (c) |
| 8 | WP-09.17 chạy cổng `scripts/gate.mjs <G>` + `gates.json` | any | không | có | sonnet | phải có trước mọi spike để đóng G0 |
| 9 | WP-06.S6 UniFFI stream | mac | không | với 10, 11, 12 | opus | biên FFI, panic qua UniFFI |
| 10 | WP-03.S2 terminal mac (gồm 06.S2) | mac | không (X8, Z5) | với 9, 11, 12 | sonnet | chọn C ABI hay UniFFI |
| 11 | WP-07.0 nửa mac (WKWebView, cùng id `WP-07.0@mac`) | mac | không | với 9, 10, 12 | sonnet | |
| 12 | WP-06.S7 editor mac (L) | mac | không | với 9, 10, 11 | sonnet | editor tự viết trên TextKit 2 (C9), bỏ STTextView; spike chỉ còn TextKit 2 |
| 13 | WP-03.S3 IME | win + mac | dùng bản 03.S1 / 03.S2 nếu có, không thì tự dựng ô nhập | sau 5, 10 | sonnet | QA tay + video của chủ nhân |

Hàng đợi Mac lượt 1: 9, 10, 11 (3 agent); lượt 2: 12, 1. Hàng đợi Windows lượt 1: 4, 2 (đêm); lượt 2: 5, 6, 7; lượt 3: 13 nửa win, 3. Đề xuất thêm (chưa có WP, cần main ghi vào SPEC-05 / 09 trước khi giao): spike nhỏ "E2E bridge GPUI" (API input + chụp ảnh + `#[gpui::test]` có cần GPU) đi cùng 05.0, giảm rủi ro cho WP-09.4. Song song P0, nhánh Rust không phụ thuộc spike được bắt đầu sớm theo X8: WP-01.0, WP-02.1, WP-02.5, WP-02.6, WP-10.3 (đều `any`), và 2 WP công cụ: WP-EX.1 `scripts/wp-next.mjs`, WP-EX.2 `scripts/native-arch-check.mjs` (`haiku` / `sonnet`).

## 10. Rủi ro vận hành

### 10.1 Bảng

| Rủi ro | Dấu hiệu | Xử lý |
|---|---|---|
| Subagent kẹt | không báo về lâu bất thường, nhật ký brief không tăng, lặp cùng lỗi | `TaskStop`; đọc nhật ký + diff; giao lại từ bước dở với agent mới, prompt kèm nhật ký |
| Agent báo DONE thiếu tiêu chí | report thiếu dòng "Xong khi", test không có output | về `review`, `SendMessage` vòng 1; vòng 2 nâng model |
| Model yếu so với việc | fail 2 lần cùng lỗi logic, chạm concurrency / FFI | `haiku` lên `sonnet`, `sonnet` lên `opus`; ghi lý do vào `wp-status.json` (`model`) |
| Hết quota giữa đợt | cảnh báo quota, chủ nhân sắp `/clear` | viết HANDOFF ngay (skill `hand-off`), WP `doing` kèm brief + nhật ký; Codex làm tiếp qua `pipeline.mjs prompt` |
| 2 máy sửa chung file | rebase xung đột ngoài hot file | WP máy kia thắng, WP máy này về `doing` làm lại phần xung đột; xem lại quy tắc claim mục 1.2 |
| Diff lớn xung đột với việc khác trên `apps/shell` (01.7, 01.9) | WP L dời 118 file | khoá: không giao WP nào khác chạm `apps/shell` khi 01.7 / 01.9 đang `doing` |
| GPUI API khác giả định | lỗi biên dịch lạ, thiếu hàm | đọc mã `gpui-pre`, ghi `.code_index/native-win.md`; cần vá thì WP vá riêng theo SPEC-05 mục 2.3 |
| Golden spy (02.6) không chứng minh được `asserted` | L1 không ghi được | dừng 02.7 trở đi, `pipeline.mjs wait 02.6`, đề xuất cách thay cho chủ nhân |
| Máy > 90% CPU / RAM | hook `resource-guard` chặn | chờ việc đang chạy xong; không chạy 2 build lớn cùng máy; `JIN_FORCE=1` chỉ khi chủ nhân cho |
| Quên lớp test máy kia | WP `any` chạm `cfg` OS đóng mà chưa `cross: ok` | `wp-next.mjs` liệt kê WP thiếu `cross`; cổng `fast` của máy kia chạy lại |

### 10.2 Nâng model

Thứ tự: `haiku` → `sonnet` → `opus`. Chỉ nâng sau 1 vòng sửa fail, hoặc ngay từ đầu khi WP thuộc nhóm `opus` ở mục 5.3. Không quá 2 vòng; vẫn fail thì `blocked` + báo chủ nhân.

### 10.3 Spec sai phát hiện khi code

1. Agent ghi "SPEC SAI" trong báo cáo và dừng phần đó; WP về `blocked` (`why: "spec"`).
2. Main kiểm lại trong code thật (`file:line`). Sai thật và không đụng quyết định đã chốt: **sửa spec trước** (main hoặc agent `sonnet` chỉ sửa spec), thêm 1 dòng vào mục "Lịch sử sửa" của spec đó (ngày, WP, dòng đổi, lý do), chạy `node scripts/wp-index.mjs`, append PROGRESS.
3. Đụng DECISIONS hoặc câu **[chờ chủ nhân]**: `pipeline.mjs wait <id> "<mâu thuẫn + đề xuất>"`, không tự đổi.
4. Lệch do Claude Code / Codex giới hạn: ghi thêm `docs/claude-code-integration.md` hoặc `docs/codex-integration.md` theo CLAUDE.md.
5. Spec sửa xong mới giao lại WP; code đã viết theo spec cũ thì agent sửa trong cùng WP.

## Lịch sử sửa

- 09/12/2026: bản 1 theo Z8 (RESOLUTIONS-R3), R3-readiness mục 3, 4, 6, 7.
- Đồng bộ cuối, 09/12/2026: cây `apps/win/src/app/{web,overlay}`; luật WP 2 nửa (mục 5.1); id mới 01.S8 (đã bỏ, C10/C22), WP-01.18, WP-09.8a/b, WP-09.17; phase 01.14a P1, 02.6 P2, 03.9 + 03.11 P3; danh sách P0 khớp `WP-INDEX.md`.
- Áp trả lời R3, 09/12/2026: C31 (mục 4.6 chỉ còn một quyền build, `build.agentBuild`, bỏ nhánh B), C32 (mục 6.3 duyệt từng màn), C13 (G5 dừng Preview), C34, C8, C9, C20; pipeline `v110-modules` đã finish, có thể `init native-ui` ngay; C10 / C22 giữ nhãn chờ. Chi tiết: `reviews/ANSWERS-applied-C.md`.
- Chốt C10/C22, 09/12/2026: không giữ terminal khi crash lẫn buộc thoát, bỏ chế độ giữ session (`reviews/ANSWERS-R3.md` mục "Chốt C10 / C22", chi tiết `reviews/C10-C22-applied.md"): đầu file, luật WP sẵn sàng, model, bảng phase, `pipeline.mjs done P0` 12 WP, bỏ hàng WP-01.S8 khỏi danh sách P0 (đánh số lại, hàng đợi), G0 7 spike.
- Ưu tiên hiệu năng, 09/12/2026: chủ nhân chốt ưu tiên số 1 là hiệu năng nhanh, mượt, ổn định; thêm đoạn ưu tiên + mục review "Hiệu năng / ổn định".
