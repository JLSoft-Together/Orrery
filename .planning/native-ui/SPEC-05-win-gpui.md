# SPEC-05: App Windows bằng GPUI (`apps/win`)

Bản 2 (sau R1), 09/12/2026. Thuộc `PLAN-native-ui.md` (P0, P3; nền cho P4 đến P12). Quyết định gốc: `DECISIONS.md` (V1-1 GPUI, C2 chỉ next, C3 đủ theme, C5 font, C9 titlebar hệ thống, C11 a11y cơ bản, C12 kênh Preview, C13 giữ app id / data dir, C14 cargo-packager-updater, C15 ngưỡng, C16 test chỉ chạy trên máy).

Phụ thuộc: `SPEC-00` (crate, bảng phụ thuộc chuẩn có `ui-base`, threading T1 đến T8), `SPEC-01` (`HostCore`, trait `HostUi` mục 4.1 là nguồn duy nhất, `WorkspaceService` + trait `UiEffects`), `SPEC-02` (`ui-api`, `VmHandle`, `Frame` / `FrameSink` mục B4 là nguồn duy nhất), `SPEC-03` (renderer terminal, S1, S3), `SPEC-04` (token, font, Kit, focus, registry phím tắt), `SPEC-07` (WebHost, 1 instance Vue fallback, router strangler, overlay), `SPEC-09` (E2E bridge chung, định nghĩa RAM / CPU C15), `SPEC-10` (Preview, `core-instance`, feed update, migrate). Chốt cắt ngang theo `reviews/RESOLUTIONS-R1.md` (X1 đến X26) và `reviews/RESOLUTIONS-R2.md` (Y1 đến Y18). Câu ghi **[chờ chủ nhân, câu `<id>`]** trỏ id câu hỏi ở trang `https://orrery.jinvu.vn/migrate-engine/r3/`.

Quy ước: `file:line` trong repo tính theo nhánh `feat/new_engine_ui` ngày viết. Mã nguồn Zed dẫn theo `zed@main` tải ngày 09/12/2026 (commit cuối của `crates/gpui_windows/src/window.rs` là `9ad6cc9`, 05/12/2026) hoặc theo snapshot `zed@344bcda` khi ghi rõ. "Chưa kiểm" = chưa đọc code / chưa chạy thử ở cặp pin WP-05.0 (`GPUI_PIN.md`, X21).

## 0. Phát hiện cần chủ nhân biết trước

1. **gpui-component không còn pin git rev của Zed.** Repo `longbridge/gpui-component` (GitHub đổi tên thành `longbridge/gpui-kit`, bản `v0.13.0` ngày 07/12/2026) lấy GPUI từ crate snapshot `gpui-pre =0.3.16` trên crates.io; mô tả crate ghi "gpui-pre snapshot of zed@344bcda" (commit 06/12/2026), license Apache-2.0 (nguồn: `Cargo.toml` gốc repo gpui-kit dòng 62-71, crates.io API `gpui-pre`, tra 09/12/2026). Snapshot ra hằng tuần (0.3.12 ngày 09/11 đến 0.3.16 ngày 07/12). Nghĩa là "pin git rev repo zed" (V1-1) trên thực tế thành "pin cặp `gpui-kit 0.13.0` + `gpui-pre =0.3.16` (= zed@344bcda)". Chốt main (RESOLUTIONS X21): spec viết theo cặp pin này, vá qua `[patch.crates-io]`; chủ nhân đã chốt (ANSWERS-R3 C8, Q1). Rủi ro crate snapshot bị yank / ngừng xuất bản xử lý ở mục 2.3 (mirror + phương án B).
2. **License đã kiểm lại.** `crates/gpui`, `crates/gpui_windows`, `crates/gpui_d3d11`, `crates/gpui_platform` của Zed: `license = "Apache-2.0"`. `crates/terminal_view`: `GPL-3.0-or-later` (tra `Cargo.toml` nhánh main ngày 09/12/2026). Các crate app khác của Zed (`workspace`, `editor`, `terminal`, `project`...) mặc định GPL theo quy ước repo Zed, chưa kiểm từng file. Quy tắc: `apps/win` chỉ phụ thuộc crate có license MIT / Apache-2.0 (kiểm bằng `cargo deny` mục 9, WP-05.0); code GPL chỉ được đọc để hiểu cách làm, không chép.
3. **GPUI Windows đã có nhiều thứ ta tưởng phải tự làm**: kéo thả file từ Explorer (`IDropTarget`, `FileDropEvent`, `gpui_windows/src/window.rs:1173-1310`), clipboard ảnh (`CF_DIB`, định dạng `PNG`, `clipboard.rs:15`, `:35-42`), DPI theo màn hình (`WM_DPICHANGED`, `events.rs:107`, `:877-889`), sleep / wake (`WM_POWERBROADCAST`, `platform.rs:1249`, `:1424-1431`; API `App::on_system_sleep` / `on_system_wake`, `gpui/src/app.rs:1964`, `:2021`), thông báo hệ thống có nút (`system_notifications.rs`, `App::show_system_notification`, `app.rs:2229`), a11y qua AccessKit sang UI Automation (`window.rs:1113-1170`; element có `.role()`, `.accessibility_id()`, `.aria_label()`, `gpui/src/elements/div.rs:1353-1402`, có ở snapshot 344bcda). **Không có**: tray icon, overlay badge taskbar, đăng ký URL scheme (`register_url_scheme` trả lỗi "unimplemented", `platform.rs:1158-1160`), single instance, autostart.
4. **Toast hiện tại không có ô nhập reply**, chỉ có nút: tối đa 3 nút trả lời + Open + Snooze + Dismiss, kích hoạt kiểu `protocol` qua deep link (`apps/shell/src/toast.rs:96-108`, `MAX_ANSWERS = 3` ở `:13`). `menu_toast.rs` cũng không phải popup của tray: nó là toast hệ thống có nút chọn cho menu Claude / Codex, hiện sau grace 2 s khi cửa sổ không focus (`menu_toast.rs:14`, `:355-374`). Spec giữ đúng hành vi này và thêm ô reply bằng chữ (chủ nhân chốt C6, ngoại lệ #10 của `docs/core-principle.md`; mục 4.2).
5. **Bản chính đang không ký code**: `certificateThumbprint: null` (`apps/shell/tauri.release.json`). Update tự viết: feed GitHub `releases/latest` + SHA-256 (`apps/core/crates/core-desk/src/update/github.rs:11`), chạy NSIS `/S --updated --force-run` (`apps/shell/src/update_host.rs:72`). cargo-packager-updater thay phần này (C14), cần khoá ký riêng (mục 8.3). Chủ nhân chốt **không ký Authenticode** (ANSWERS-R3 C17): bỏ Azure Trusted Signing, SmartScreen sẽ cảnh báo ở lần cài đầu (hướng dẫn mục 8.1); chữ ký gói update bằng khoá cargo-packager-updater vẫn giữ.
6. **cargo-packager ít bảo trì**: bản mới nhất `0.11.8` (27/11/2025), `cargo-packager-updater 0.2.3` (21/07/2025), cả 2 `Apache-2.0 OR MIT` (crates.io, tra 09/12/2026). Hơn 1 năm không ra bản. Ghi rủi ro R5 và đường lùi.

## 1. Crate `apps/win`

### 1.1 Vị trí và phụ thuộc

- Workspace Cargo riêng (SPEC-00 A2), `[workspace]` rỗng giống `apps/shell/Cargo.toml:7`; binary `Orrery.exe` (Preview: `Orrery Preview.exe`, cùng source, build với `ORRERY_CHANNEL=preview`, mục 8.2).
- Phụ thuộc theo bảng chuẩn SPEC-00 mục 3.1: `host-core`, `ui-base` (i18n runtime, token theme, `secret_mask`, type nhỏ dùng chung; X2), `ui-api`, `core-vm`, `term-core` (feature `grid`), `core-instance` (khoá một bản, SPEC-10 mục 3), `gpui` (package `gpui-pre`), `gpui_platform`, `gpui-component`, `wry` (SPEC-07 W1), `tray-icon` (kèm `muda` re-export `tray_icon::menu`), `windows`, `arboard` (đã có ở `apps/shell/Cargo.toml:28`); chỉ khi feature `e2e`: `e2e-proto`, `e2e-host` (mục 7). Cấm `tauri*`, `ffi-swift`, `uniffi`.
- Profile release giữ như shell: `opt-level = "s"`, `lto`, `codegen-units = 1`, `panic = "abort"`, `strip` (`apps/shell/Cargo.toml:79-84`).

### 1.2 Cây module (feature + tầng, mỗi file ≤ 400 dòng)

```
apps/win/
  Cargo.toml, build.rs (manifest DPI PerMonitorV2, icon, version resource)
  packager/{orrery.toml, preview.toml, installer.nsi, webview2.nsh}
  src/
    main.rs                 vào app, thứ tự khởi động (≤ 150 dòng)
    boot/{args,single,tauri_compat,crash,log}.rs
    host/{ui,effects,jobs,dialog,clipboard,shell_open}.rs       cài HostUi / UiEffects
    os/{tray,tray_menu,toast,badge,flash,autostart,deeplink,dwm,power,aumid}.rs
    window/{main_win,compact,bounds,zoom,close}.rs
    app/{root,router,route_table,web_slot,actions,keymap,focus}.rs
    app/web/{host,pool,slot,region,bridge,keys,stats}.rs         WebHost Windows (SPEC-07 WP-07.2, 07.4, 07.9, 07.12)
    app/overlay/*.rs                                             overlay chồng webview (SPEC-07 WP-07.8)
    vm/{model,pump,rows}.rs                                      Entity nối core-vm
    ui/{theme,fonts,i18n,motion,backdrop}.rs + ui/kit/<widget>.rs (SPEC-04)
    features/<f>/{mod,view,...}.rs                               P4 đến P11 (monitor, rail, workspace...)
    term/{element,paint,cache,font,input,ime,mouse,select}.rs    SPEC-03 WP-03.10W-a, WP-03.10W-b
    e2e/{adapter,tree,input,capture,metrics}.rs                  adapter UI cho e2e-host, chỉ khi feature "e2e"
  tests/ (gpui::test, TestAppContext)
```

**Cây này là quy ước đường dẫn Windows duy nhất** (Y11, R2A-16): feature ở `apps/win/src/features/<f>/`, cầu `HostUi` / `UiEffects` ở `apps/win/src/host/`; không dùng `src/views/`, `src/ui/<f>`, `src/ui_host.rs`. `ui/` chỉ chứa theme, font, i18n, motion và `ui/kit/` (widget dùng chung), không chứa feature. Spec khác (SPEC-00, 08a, 08b, SPEC-09 map) đổi theo cây này.

Quy tắc tầng trong `apps/win` (kiểm bằng `layer-rules`, SPEC-00 mục 3.2, mở rộng quét `use crate::`):
- `os/*` không import `app/`, `features/`, `ui/`; chỉ nhận dữ liệu thuần (`TrayModel`, `Notice`).
- `features/<a>` không import `features/<b>`; dùng chung thì xuống `ui/kit` hoặc `core-vm`.
- `host/*` là cầu duy nhất giữa thread nền và GPUI (T5).
- Logic thuần (bounds trên màn hình, chọn icon, dựng XML toast, parse args) tách thành hàm không phụ thuộc Win32 để `cargo test` chạy được trên máy dev mac (`#[cfg(windows)]` chỉ bọc lớp gọi API).

### 1.3 Gắn các crate dùng chung

| Crate | Cách gắn | Ở đâu |
|---|---|---|
| `host-core` | `HostCore::prepare(HostConfig)` trước khi mở GPUI; `core.attach(Arc::new(win_ui), ShellKind::Native(Arc::new(win_effects)))` trong callback `run` (`WinUi` cài `HostUi`, `WinEffects` cài `UiEffects`), đúng **chữ ký duy nhất ở SPEC-00 mục 5.2** (Y7, R2A-09). App không truyền `WorkspaceHost`: với `ShellKind::Native`, `HostCore` tự dựng bên thực thi (`RoutedWorkspace`, mọi route là page ở P3) theo SPEC-00 / SPEC-01. `WorkspaceService` (38 action `handleOrrery`, MCP, phone, Telegram, deep link, tray) chạy trong `host-core` trên host-rt, **không** cài trong app (X4) | `main.rs`, `host/ui.rs`, `host/effects.rs` |
| `ui-base` | `Catalog` i18n, token theme đã tính, `secret_mask`; dùng chung với `host-core` và `term-core` (X2) | `ui/*`, `os/*` |
| `ui-api` | gọi hàm có type từ view qua `cx.background_spawn` hoặc host-rt (T2); không gọi chặn trên UI thread | `features/*` |
| `core-vm` | thuần (không thread, không IO). Pump monitor nằm trong `host-core` (X2): nhận `ServerMessage` có type từ serve nhúng, đẩy vào reducer `core-vm`, xuất `Frame` qua `FrameSink`. App chỉ cài `sink = VmSink(async_channel::Sender<Frame>)`; `Entity<VmModel>` | `vm/*` (mục 5.3) |
| `term-core` | `TermHub` trên host-rt, `TerminalElement` đọc `Term` (SPEC-03 mục 3) | `term/*` |

`WinUi` (cài `HostUi`, SPEC-01 mục 4.1):
- Giữ `async_channel::Sender<UiJob>`; `UiJob = Box<dyn FnOnce(&mut App) + Send>`. Một foreground task (`cx.spawn`) nhận job và chạy trên main thread (T5).
- Phương thức chặn (`confirm`, `pick`, `save_as`) gửi job kèm `oneshot::Sender`, chờ `recv`; `debug_assert!(!self.is_ui_thread())` (T4). `is_ui_thread` so `std::thread::current().id()` với id lưu lúc vào `run`.
- `confirm`: dùng Kit Dialog nếu cửa sổ chính đang hiện; cửa sổ ẩn thì `TaskDialogIndirect` (Win32) để không phải hiện app khi user chưa muốn. Dialog gốc giữ đúng thứ tự `HostCore::confirm` (SPEC-01 mục 4.2).
- `pick` / `save_as`: `IFileOpenDialog` / `IFileSaveDialog` (crate `windows`, feature `Win32_UI_Shell`), owner = HWND chính lấy qua `raw_window_handle` (`gpui_windows/src/window.rs:607`). GPUI có `dialog.rs` riêng (chưa kiểm API công khai); dùng nếu đủ filter + thư mục bắt đầu.
- `emit(Target, event, payload)`: nhận lô event **đã gom** ở `HostCore::emit` (chỗ gom duy nhất, SPEC-00 T7; bảng event khẩn chung `URGENT_EVENTS` ở `ui-base`, Y7), chuyển thẳng thành 1 `UiJob`. `WinUi` không gom thêm tầng nữa để trễ không cộng dồn (R1A-25).

`WinEffects` (cài trait `UiEffects`, SPEC-01): chỉ phần thuần UI mà `WorkspaceService` (code WP-01.14, bật thực thi 38 action ở P5 WP-01.18) cần: focus / hiện cửa sổ, reveal pane trên canvas, mở dialog native, cuộn tới dòng. Mỗi hàm gửi `UiJob`, không chặn host-rt quá 1 frame; không chứa logic workspace (model, chỉ mục session, inbox, run cache đều ở `host-core`). Trước P5 page Vue fallback vẫn là bên thực thi action workspace như hôm nay (SPEC-07 mục 5.3); `WinEffects` chỉ thêm việc từ P5.

## 2. Pin GPUI

### 2.1 Chọn

- Cặp đề xuất: `gpui-component = "=0.13.0"` (và `gpui-kit` nếu dùng) + `gpui = { package = "gpui-pre", version = "=0.3.16" }`, `gpui_platform = { package = "gpui-pre-platform", version = "=0.3.16" }` đúng như `Cargo.toml` của gpui-kit (dòng 69-70). Ghi vào `apps/win/GPUI_PIN.md`: bản gpui-kit, bản gpui-pre, commit Zed (`344bcda06a42124147911e689684d48a8853ef6b`), ngày, kết quả S1 / S3 / S4 / S5.
- Lý do không pin thẳng git rev Zed: gpui-component đổi tên package qua `package = "gpui-pre"`; trỏ thẳng repo Zed thì phải `[patch]` từng crate snapshot và tự giải xung đột, mất lợi ích "cặp đã biên dịch được" của upstream.
- Kiểm trước khi chốt (WP-05.0): snapshot 344bcda có bản sửa IME #46545 (11/01/2026, đã thấy `ImmSetCandidateWindow` ở `events.rs`), có API a11y element (đã thấy `fn aria_label`, `fn accessibility_id` ở `div.rs`), feature `windows-manifest` (`crates/gpui/Cargo.toml`; tắt để `build.rs` của ta tự nhúng manifest, giống `gpui-fast` dùng `windows-manifest-provided-by-host`).
- `Cargo.lock` của `apps/win` commit vào repo; build release dùng `--locked`.

### 2.2 Nâng bản (gói riêng, 1 đến 2 tháng một lần)

Mỗi lần nâng là 1 WP `WP-05.U<n>` riêng, không trộn với tính năng:
1. Chọn bản gpui-kit mới nhất và đúng bản `gpui-pre` nó pin (đọc `Cargo.toml` gốc repo); không tự ghép cặp khác.
2. Đọc release notes gpui-kit + diff `crates/gpui_windows` giữa 2 commit Zed (IME, DPI, a11y, clipboard, drop).
3. Đổi pin, `cargo update -p gpui-pre -p gpui-component --precise`, sửa lỗi biên dịch.
4. Chạy: `cargo test -j 4` của `apps/win`, `#[gpui::test]`, bộ smoke E2E (mục 7), ảnh chuẩn L4, kịch bản S3 rút gọn (Telex + VNI, Unikey 2 chế độ, IME Nhật), S4 rút gọn (tray, toast, badge), đo RAM / CPU ẩn 30 phút.
5. So số đo với `GPUI_PIN.md` bản trước; lệch RAM > 10% hoặc fps giảm thì dừng, báo chủ nhân.
6. Ghi pin mới + kết quả vào `GPUI_PIN.md`, `.code_index/`.

### 2.3 Vendor patch

- Chỉ vá khi S3 / S1 hỏng mà upstream chưa sửa. Cách: fork crate snapshot vào `vendor/gpui-pre-windows-patch/` (hoặc repo git riêng), trỏ bằng `[patch.crates-io] gpui-pre-platform = { path = ... }` trong `apps/win/Cargo.toml`. Bản vá nhỏ, mỗi bản có file `PATCH-<n>.md` (lỗi, file Zed bị sửa, link PR upstream).
- Ứng viên vá đã biết: chốt chữ đang soạn khi mất focus thay vì huỷ (`events.rs` nhánh `WM_IME_*`, SPEC-03 mục 3.5), vị trí candidate theo `bounds_for_range`. Gửi PR upstream cùng lúc; khi nâng bản mà upstream đã có thì gỡ vá.
- Tên crate snapshot con chứa backend Windows (`gpui-pre-windows`?) chưa kiểm; WP-05.0 liệt kê từ `Cargo.lock`.
- Chống yank / ngừng xuất bản (R1A-19): WP-05.0 chạy `cargo vendor` toàn bộ `gpui-pre*` + `gpui-component` vào mirror git riêng (repo private của chủ nhân hoặc `vendor/` có checksum trong `Cargo.lock`); build release đọc từ mirror qua `[source]` thay thế. Phương án B ghi trong `GPUI_PIN.md`: nếu gpui-kit ngừng ra bản thì trỏ thẳng `zed@344bcda` (Apache-2.0) bằng `[patch]` từng crate, chấp nhận tự giải xung đột.

## 3. Cửa sổ

### 3.1 Titlebar hệ thống và màu theo theme

- Titlebar hệ thống (C9): bỏ `decorations(false)` đang dùng ở bản Tauri (`apps/shell/src/window.rs:118-121`), bỏ `header.js` caption tự vẽ. `WindowOptions` dùng titlebar mặc định của OS (tên trường ở cặp pin WP-05.0 chưa kiểm). Tiêu đề: "Orrery" / "Orrery Preview"; khi có câu hỏi chờ thì thêm số chờ `(<n>)` (thay chip đếm trên caption cũ, chờ SPEC-08 xác nhận).
- Dark / light title bar: GPUI tự gọi `DwmSetWindowAttribute(DWMWA_USE_IMMERSIVE_DARK_MODE)` theo **appearance của OS** (`gpui_windows/src/util.rs:133-146`, gọi ở `window.rs:583` và khi đổi setting ở `events.rs:1263`). Orrery cần theo **theme đang chọn** (theme sáng trên OS tối là trường hợp hợp lệ). Cách: `os/dwm.rs::apply(hwnd, Tokens)` gọi lại sau khi tạo cửa sổ, sau mỗi lần đổi theme và trong `observe_window_appearance` (`gpui/src/window.rs:2977`) để ghi đè giá trị GPUI vừa đặt.
- Windows 11 (build ≥ 22000): đặt thêm `DWMWA_CAPTION_COLOR` = token `canvas` (hoặc `chrome`) và `DWMWA_TEXT_COLOR` = token `ink`, để titlebar liền màu với app. Windows 10: chỉ dark / light. Kiểm build bằng `RtlGetVersion`.
- **Không Mica**: GPUI hỗ trợ `WindowBackgroundAppearance::MicaBackdrop` / `MicaAltBackdrop` (`window.rs:941-958`) nhưng `docs/visual-style.md` cấm blur và next chạy solid (SPEC-04 mục 0.3). Dùng `WindowBackgroundAppearance::Opaque`, nền = token `canvas`.

### 3.2 Bounds, multi-monitor, DPI

- Nguồn: `appearance::Store` trong `shell-appearance.json`, struct `Bounds { x, y, width, height, maximized }` (`apps/shell/src/appearance.rs:12`). Bản Tauri lưu **pixel vật lý** (`outer_position`, `inner_size`, `window.rs:165-178`). Trong lúc strangler 2 app đọc chung file (C13) nên giữ đơn vị vật lý trong file; `window/bounds.rs` đổi sang pixel logic của GPUI bằng scale của màn hình chứa điểm `(x, y)`.
- Kiểm còn trên màn hình: port nguyên `on_screen` (`window.rs:158-163`, cho lệch 8 px phía trên) thành hàm thuần dùng danh sách `cx.displays()`. Không khớp màn nào thì mở giữa màn chính, cỡ mặc định 1360 x 860, min 420 x 480 (`window.rs:136-137`, `:49`).
- Lưu: khi đóng / ẩn (như `window.rs:290`), khi thoát (`tray.rs:146-148`), và debounce 500 ms sau move / resize. `maximized` lưu riêng, không ghi đè kích thước thường khi đang maximize / minimize (giữ logic `save_bounds`).
- DPI: GPUI xử lý `WM_DPICHANGED` (`events.rs:877-889`); manifest PerMonitorV2 trong `build.rs`. Đổi DPI: terminal tính lại cell và gửi `resize` (SPEC-03 mục 3.3); icon tray chọn lại cỡ 16 / 20 / 24 / 32 theo scale (`tray_state.rs:43-51`).
- Bỏ được `keep_size_when_minimized` (`window.rs:236-269`): đó là vá cho webview co lại khi minimize, GPUI không cần (vẫn cần cho webview con, chờ SPEC-07).

### 3.3 Compact window

- Cửa sổ thứ 2, cỡ 440 x 720, min 320 x 360 (`window.rs:189`), mở từ tray "compact" và từ link `?mode=compact` cũ. Native: cùng `Root` với `Route::Compact`, dùng chung `Entity<VmModel>`; bounds compact lưu key riêng (bản Tauri chưa lưu bounds compact, chưa kiểm; nếu chưa có thì là tính năng mới nhỏ, ghi Q6).
- Đóng compact = đóng thật (không ẩn); đóng main = ẩn vào tray (mục 3.5).

### 3.4 Zoom UI (Ctrl +, Ctrl -, Ctrl 0)

- Mức zoom `level` trong `[-3, 3]`, bước 0,5, hệ số `1.2^level` (`appearance.rs:6-8`, `:58-76`); lưu ở `appearance.state.zoom`, dùng chung với Tauri.
- Native: `window.set_rem_size(BASE_REM * zoom_factor(level))` (`gpui/src/window.rs:3845`) cho mọi cửa sổ; Kit đo bằng `rems` để zoom ăn đều. Terminal không theo zoom UI (có F6 riêng, SPEC-03 mục 3.3), giống web hôm nay (chưa kiểm hành vi web; xác nhận ở WP-05.4).
- Phím: `Ctrl+=` / `Ctrl++` / `Ctrl+Numpad+`, `Ctrl+-`, `Ctrl+0` khai báo trong registry SPEC-04 (id `zoomIn`, `zoomOut`, `zoomReset`, chưa kiểm id thật trong `shortcuts.ts`); không bind trong ngữ cảnh terminal để Ctrl+0 / Ctrl+- vẫn tới shell nếu registry đánh dấu `terminal`-reserved. Ctrl+wheel ngoài terminal = zoom.

### 3.5 Đóng, ẩn, thoát

- `cx.set_quit_mode(QuitMode::Explicit)` (`gpui/src/app.rs:531-538`, `:2358`): đóng cửa sổ cuối không thoát app.
- Nút X của main: lưu bounds, ẩn, lần đầu hiện toast "vẫn chạy trong tray" (`window.rs:289-310`, cờ `hidden_notice`). Dùng `on_window_should_close` (`gpui/src/window.rs:7905`) trả `false` rồi ẩn (API ẩn cửa sổ GPUI: chưa kiểm; đường lùi `ShowWindow(hwnd, SW_HIDE)` qua HWND).
- Thoát thật (tray Quit, `--orrery-quit` từ `core-instance`, updater): **không** gọi `confirm_quit` trên UI thread (T4 cấm, gọi là deadlock vì `HostUi::confirm` chặn chờ UI). Đường đúng (R1A-16): UI gửi `QuitRequest` sang host-rt; `HostCore::confirm_quit` chạy async trên host-rt, hỏi qua `HostUi::confirm` (job vào UI thread), trả kết quả qua `UiJob`; đồng ý thì `Prefs::flush()` đồng bộ (X15) rồi `shutdown()` rồi `cx.quit()`. Cờ chống hỏi 2 lần như `apps/shell/src/tray.rs:113`.
- Cửa sổ ẩn: gọi `vm.set_visible(false)` (pump chậm 1 000 ms, SPEC-02 B8), dừng nhấp nháy con trỏ, không `request_animation_frame`.

## 4. OS: tray, toast, badge, deep link, single instance, autostart

### 4.1 Tray + menu động

- Crate `tray-icon` 0.28.0 (03/12/2026, MIT OR Apache-2.0) dùng `tray_icon::menu` (muda 0.22.2). Shell hôm nay dùng tray của Tauri, trên nền cùng 2 crate (`tray-icon 0.26.1`, `muda 0.21.2` trong cache cargo).
- Luật của `tray-icon` trên Windows: tạo icon trên thread có vòng lặp Win32 đang chạy, sau khi vòng lặp đã chạy (docs.rs `tray-icon`, tra 09/12/2026). GPUI chạy vòng lặp Win32 trên main thread, nên tạo tray trong foreground task đầu tiên sau `Application::run`, không tạo trước. Event: `TrayIconEvent::set_event_handler` và `MenuEvent::set_event_handler` đẩy vào `async_channel`; foreground task đọc và xử lý. GPUI có đánh thức vòng lặp khi channel có dữ liệu (executor của GPUI dùng message cửa sổ), nhưng việc message của cửa sổ ẩn do `tray-icon` tạo có được `DispatchMessage` trong vòng lặp GPUI hay không: chưa kiểm, là câu hỏi chính của S4.
- Tham khảo: fork `rgpui` có tray riêng viết thẳng Win32 (`rgpui-windows/src/tray.rs`, message `WM_GPUI_TRAY_ICON`); `fc-gpui` có API tray trong app (docs.rs, tra 09/12/2026). Chỉ đọc, không lấy code nếu license không rõ. Nếu S4 cho thấy `tray-icon` không chạy được trong vòng lặp GPUI thì đường lùi: `os/tray.rs` tự viết `Shell_NotifyIconW` + `TrackPopupMenuEx` (~300 dòng), không đổi API của module.
- Menu (giữ y `apps/shell/src/tray.rs:37-59`): mục đang chờ (max 8 dòng, 60 ký tự, `tray_waiting.rs:10-11`) + phân cách, "Mở Orrery", "Compact", phân cách, "Khởi động cùng Windows" (check, tắt ở debug, `tray.rs:20-22`), "Mở thư mục log", phân cách, "Thoát". Chữ lấy từ catalog `host.tray.*` (SPEC-04 mục 4). Dựng lại menu mỗi lần `HostUi::tray_refresh`.
- Icon: 4 trạng thái Idle / Running / Needs / Error (`tray_state.rs:8-13`, `resolve` `:30-41`), 3 biến thể Light / Dark / Mid theo `SystemUsesLightTheme` (`tray_theme.rs:3-31`), cỡ theo DPI; PNG nhúng sẵn (`tray_icons.rs:17-25`). Giữ `Gate` max 1 lần đổi mỗi giây (`MIN_GAP`, `tray_state.rs:3`). Tooltip theo `tooltip()` (`tray_state.rs:102`).
- Click trái = hiện main (`tray.rs:179-183`); click phải = menu; menu không mở bằng click trái (`show_menu_on_left_click(false)`).
- `TrayModel` (dữ liệu thuần) do `host-core` dựng từ `hc::tray_state` (SPEC-01 mục 4.2); `os/tray*.rs` chỉ vẽ.

### 4.2 Notification có nút (toast) và AUMID

- **Giữ toast WinRT tự dựng XML** (`toast.rs:96-108`, `native::show` `:214-221`) dời sang `host-core` (WP-01.10), `apps/win` chỉ chạy worker. Không dùng `App::show_system_notification` của GPUI vì: nút của GPUI kích hoạt kiểu foreground qua callback trong process (`system_notifications.rs:102-128`, `:239-270`), không có `protocol`, nên bấm nút khi app đã thoát thì mất; toast của ta dùng `activationType='protocol'` + `agent-monitor://...` nên app tự mở lại qua deep link. GPUI cũng tắt âm thanh cứng (`audio silent`, `system_notifications.rs:266-268`).
- Nội dung giữ: tối đa 3 nút trả lời (choice của menu Claude / Codex) + Open + Snooze + Dismiss; `scenario='reminder'` khi `persistent`; tag = 16 hex đầu SHA-1 (`toast.rs:36-38`), group `ccm`. Withdraw bằng `RemoveGroupedTagWithId` (`toast.rs:223-225`). Nội dung đã che bí mật và cắt từ phía collector (ngoại lệ 8 của core principle), toast chỉ chuyển tiếp.
- `menu_toast` (`menu_toast.rs:125-266` logic `Core`, `:355-393` đường app): logic dời `host-core`; vỏ native cài `focused()` = cửa sổ chính hiện + không minimize + đang active, `settle()` khi cửa sổ được focus (`window.rs:285-288`), `activate()` khi deep link `menu` tới (`links.rs:190`). Bấm Open thì hiện main; bấm nút trả lời thì gửi phím qua `WorkspaceService` của `host-core` (ngoại lệ 6, không đổi điều kiện).
- **Ô nhập reply trên toast (C6, ngoại lệ #10, tính năng mới):** toast của pane Claude / Codex đang chờ input (câu hỏi mở, pane idle chờ prompt) có `<input id="reply" type="text" placeHolderContent="...">` + nút `Send` (`hint-inputId="reply"`), nhãn qua catalog i18n. Toast menu chọn giữ nút chọn; thêm ô nhập thì tổng nút vẫn trong giới hạn của toast WinRT (max 5 nút, chưa kiểm cách bản Tauri đếm Dismiss; S4 kịch bản 9 kiểm), bớt nút trả lời thứ 3 nếu cần.
  - Kích hoạt: chữ gõ không đi được qua `activationType='protocol'` (deep link không mang `UserInput`), nên nút `Send` dùng `activationType='foreground'` qua COM activator: đăng ký `HKCU\Software\Classes\CLSID\{<CLSID cố định theo kênh>}\LocalServer32 = "<exe>" -ToastActivated`, shortcut Start Menu mang thêm `System.AppUserModel.ToastActivatorCLSID` (template NSIS mục 8.1), app cài `INotificationActivationCallback`. App đang chạy: nhận `ToastActivatedEventArgs.UserInput["reply"]` trong process. App đã thoát: COM mở exe với `-Embedding`, đi qua `core-instance` như deep link (mục 4.4), xử lý sau khi `WorkspaceService` sẵn sàng. Các nút cũ (trả lời, Open, Snooze) giữ `protocol`.
  - Đường gửi: `WorkspaceService` của `host-core` (SPEC-01, cùng đường nút Send của Inbox, ngoại lệ 6 bản v117): ghi chữ vào đúng pane + Enter (submit ngay). Chỉ chạy sau khi chủ nhân gõ và bấm Send trong toast đó, không bao giờ tự gửi. Từ chối khi pane đã đóng / không còn (toast thông báo đơn "Pane đã đóng, chưa gửi"); chữ rỗng thì bỏ qua. Không che bí mật chữ chủ nhân gõ (C6); chữ gõ **không bao giờ** vào log, `shell.log`, bug report hay toast khác.
  - Test: `cargo test` XML toast có `input` + `Send` đúng `hint-inputId` và `activationType`; test thuần `reply_refused_when_pane_gone`, `reply_empty_ignored`, `reply_text_never_logged` (log capture không chứa chuỗi đã gõ); E2E bridge lệnh `toast.activate {tag, button:"send", input}` gửi vào pane giả, kiểm pane nhận chữ + Enter; S4 kịch bản 9 (app đang chạy và app đã thoát).
- AUMID: bản phát hành dùng identifier `dev.ccm.monitor` (`tauri.release.json`, `toast.rs:114-120`); bản dev mượn AUMID PowerShell (`toast.rs:15`, `:110-120`). Native, app không đóng gói MSIX nên toast cần AUMID đã đăng ký:
  1. `SetCurrentProcessExplicitAppUserModelID(aumid)` sớm trong `main` (trước khi tạo cửa sổ) để taskbar nhóm đúng và toast mang đúng tên.
  2. Đăng ký `HKCU\Software\Classes\AppUserModelId\<aumid>` với `DisplayName` (+ `IconUri`) như GPUI làm (`system_notifications.rs:273-280`), ghi lại mỗi lần chạy (rẻ, tự sửa khi user xoá).
  3. Shortcut Start Menu do NSIS tạo mang `System.AppUserModel.ID = <aumid>` (template NSIS, mục 8.1).
  - Preview: AUMID riêng `dev.ccm.monitor.preview` (tên hiện "Orrery Preview") theo SPEC-10 mục 2.1, để Settings > Notifications tách 2 app; data dir vẫn chung (C13). Gỡ Preview không được xoá khoá `AppUserModelId\dev.ccm.monitor` của bản chính (R1B-21, test ở SPEC-10 WP-10.5).
- Toast sức khoẻ: giữ `refresh_health` (`toast.rs:167-178`, đọc `NotificationSetting`) để Settings báo "Windows đang tắt thông báo của Orrery".
- Thông báo đơn (relogin Telegram `notice.rs:22-28`, lần đầu ẩn vào tray): đi chung đường toast, không nút.

### 4.3 Badge taskbar và flash

- Overlay icon: `ITaskbarList3::SetOverlayIcon(hwnd, hicon, label)` (COM, `windows` feature `Win32_UI_Shell`). Ảnh: giữ `badge::icon_rgba` (đĩa đỏ, chữ trắng, "1".."9", "9+", `badge.rs:29-77`) dời `host-core` (thuần), `os/badge.rs` đổi RGBA sang `HICON` bằng `CreateIconIndirect`. `count = 0` thì gỡ overlay. Mô tả accessible của overlay = "N câu hỏi đang chờ" (từ catalog).
- `ITaskbarList3` chỉ dùng được sau khi Explorer gửi message `TaskbarButtonCreated` (`RegisterWindowMessageW`); trước đó lưu count và áp khi nhận message. Cách bắt message thô của cửa sổ GPUI: chưa kiểm (GPUI có hook message không); đường lùi `SetWindowSubclass` trên HWND.
- Flash: `badge::should_flash(flash, count, focused)` (`badge.rs:79-81`) và `attention.rs` (`Bounce` khi toast mới và cửa sổ không focus, `Cancel` khi focus, `attention.rs:22-49`). Native: `FlashWindowEx` với `FLASHW_ALL | FLASHW_TIMERNOFG` cho `Critical` (nháy tới khi focus), `FLASHW_TRAY` 3 lần cho `Informational`, `FLASHW_STOP` cho `Cancel`. Cách Tauri / tao ánh xạ `UserAttentionType` sang cờ: chưa kiểm, WP-05.7 đọc tao để giữ đúng hành vi. GPUI có sẵn `FlashWindowEx` một lần (`window.rs:890-906`), không đủ cho `Critical`.

### 4.4 Single instance (một thiết kế: `core-instance` của SPEC-10, X10)

Thiết kế duy nhất là `core-instance` (SPEC-10 mục 3): khoá theo data dir (`Local\orrery-instance-<hash8>` + `LockFileEx` trên `<data>\instance.lock`), kênh điều khiển named pipe `\\.\pipe\orrery-ctl-<hash8>`, `instance.json` mode chỉ user, op `hello` / `quit` / `link` / `show`. `apps/win` không tự thiết kế khoá; `boot/single.rs` chỉ gọi `core_instance::acquire(data_dir)` **đầu tiên** lúc khởi động (trước `Prefs::open`, trước `HostConfig`, trước spawn `orrery-core`, trước serve bind cổng) và xử lý `Outcome` theo bảng SPEC-10 mục 3.2.

Lớp tương thích với Tauri 4.0 / 4.1 (`boot/tauri_compat.rs`, X10): 4.0 / 4.1 chỉ biết plugin `tauri-plugin-single-instance 2.5.5` (`apps/shell/Cargo.lock:5331-5332`, không bật feature `semver`). Trên Windows plugin dùng mutex `"<identifier>-sim"`, cửa sổ ẩn class `"<identifier>-sic"` tên `"<identifier>-siw"`, instance sau gửi `WM_COPYDATA` với `dwData = 1543`, dữ liệu = `cwd` rồi từng arg ngăn bằng NUL, rồi `exit(0)` (source plugin `src/platform_impl/windows.rs:93-160` trong cache cargo). Native (cả Preview lẫn 5.x) **cũng giữ** mutex `dev.ccm.monitor-sim` và tạo cửa sổ message-only `dev.ccm.monitor-sic` / `-siw` sau khi GPUI chạy, để bản 4.0 / 4.1 mở sau thấy khoá, gửi args rồi thoát (thay vì chạy song song, đụng cổng 4317 và `prefs.json`). Args nhận qua `WM_COPYDATA` đi vào cùng đường `Peer::link` / `show` của `core-instance`, sau bộ lọc giống socket mac (SPEC-06 mục 3.2, R2A-22): chỉ nhận đối số là URL `agent-monitor://` qua được `links::parse` hoặc `--hidden`, mọi đối số khác bỏ; đi qua `LinkRate` (max 10 / phút) như link thường; dữ liệu > 8 KiB hoặc không đúng định dạng `cwd\0args` thì bỏ cả gói. Bộ lọc là hàm thuần trong `core-instance::compat`, dùng chung với socket mac (test L0 `compat_args_filter`). Giữ lớp này tới P12 (SPEC-10 mục 6.1). Chiều ngược (4.0 / 4.1 đang chạy, native mở sau): native thấy mutex plugin nhưng không có `instance.json` thì xử lý như dòng "Bản đang chạy là Tauri 4.0 / 4.1" của SPEC-10 mục 3.2 (báo đóng bản cũ, không kill). 4.2.x Tauri cài thêm `core-instance` (SPEC-10 WP-10.1) nên thấy native qua khoá data dir.

- Debug build: identifier `dev.ccm.orrery.shell` (giống `apps/shell/tauri.conf.json:5`, dùng chung cho Windows và mac, SPEC-06 mục 1.3), data dir tạm qua `CCM_DATA_DIR` nên khoá `core-instance` tự tách khỏi bản cài; không giữ mutex plugin của bản phát hành.
- E2E: cờ duy nhất `ORRERY_E2E_NO_SINGLE=1`, hiệu lực theo đúng điều kiện SPEC-10 mục 3.3 (feature `e2e` + data dir tạm + keyring service khác `Orrery`). Bỏ tên cờ khác.
- Test: L0 `core-instance` (SPEC-10 WP-10.1); ma trận chéo trên VM Windows theo SPEC-10 WP-10.1 (G3: {4.0.11, 4.1.0, 4.2.N, Preview}; 5.0 vào từ G5, R2B-13); thêm test thuần trong `apps/win`: dựng / tách dữ liệu `WM_COPYDATA` đúng định dạng plugin, bộ lọc đối số, tên mutex theo kênh.

### 4.5 Deep link `agent-monitor://`

- Scheme `agent-monitor` (`config.rs:8`, `tauri.conf.json` plugin deep-link). Parse + kiểm (`links.rs:71-104`: `open` cần preset trong 4 loại, cwd tuyệt đối, không UNC, không ký tự điều khiển, ≤ 1024; `focus`, `snooze`, `menu`) dời `host-core` nguyên vẹn, kèm test `links.rs:211-281`.
- Đăng ký: GPUI không làm được (`register_url_scheme` chưa cài trên Windows, `platform.rs:1158-1160`). NSIS ghi `HKCU\Software\Classes\agent-monitor` (`URL Protocol` rỗng, `shell\open\command = "<exe>" "%1"`) qua `deep_link_protocols` của cargo-packager (mục 8.1); app tự ghi lại khi chạy nếu khoá trỏ sai exe (chỉ bản phát hành, chỉ HKCU).
- Nhận: Windows truyền URL trong argv. Instance đầu: `links::link_in(args)` (`links.rs:106-109`) xử lý sau khi cửa sổ sẵn sàng; instance sau: `Peer::link` qua pipe `core-instance` (SPEC-10 mục 3.4), hoặc `WM_COPYDATA` nếu bên mở là Tauri 4.0 / 4.1 (mục 4.4). Hàng đợi chờ UI sẵn sàng giữ `Queue` / `LinkGate` (max 10, `links.rs:18-53`); với native, "sẵn sàng" = `Root` đã vẽ frame đầu và `WorkspaceService` nhận lệnh (không còn page load).
- Preview và bản chính cùng scheme: theo quy tắc SPEC-10 mục 3.4 (installer bản chính luôn ghi khoá; installer Preview chỉ ghi khi khoá chưa có). Thêm (R1A-32): mỗi lần chạy, app tự kiểm `HKCU\Software\Classes\agent-monitor\shell\open\command`; khoá thiếu hoặc trỏ exe không còn tồn tại thì ghi lại về exe của chính mình (chỉ HKCU, chỉ bản phát hành); khoá trỏ exe kênh khác còn tồn tại thì giữ nguyên. Khi một bản đang chạy, link luôn tới bản đó nhờ khoá chung; ghi chú phát hành Preview nói rõ.

### 4.6 Autostart

- Bản Tauri: `tauri-plugin-autostart` với arg `--hidden` (`main.rs:188`), tên value = `package_info().name` = "Orrery" (plugin 2.7.0 `src/lib.rs:225-229`), ghi `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`; crate `auto-launch` còn đọc `...\Explorer\StartupApproved\Run` (`auto-launch-0.6.0/src/windows.rs:6-8`). NSIS hook giữ trạng thái khi gỡ bản Electron cũ (`apps/shell/nsis/hooks.nsh`, macro POSTINSTALL ghi `${PRODUCTNAME}`).
- Native `os/autostart.rs`: theo SPEC-10 mục 3.5, **một** value duy nhất tên "Orrery" cho mọi kênh (Preview không dùng tên khác), giá trị `"<exe của kênh đang bật>" --hidden`; coi là bật khi value trỏ exe của chính mình và `StartupApproved` không đánh dấu tắt. Settings hiện "Đang trỏ tới Orrery Preview" khi value trỏ kênh kia. User đã tắt ở Task Manager (`StartupApproved`) thì installer và app không bật lại. Không dùng crate ngoài (logic ~80 dòng, test thuần đường dẫn / chuỗi). Debug build: tắt như `tray.rs:20-22`.

### 4.7 Power: sleep / resume

- Hôm nay: chỉ poll pin mỗi 30 s (`power.rs:9`, `:53-63`) và giữ máy thức khi agent chạy (`desk:awake-busy`, `SetThreadExecutionState` ở `core-desk/src/power/native.rs:113-118`). Không có hook sleep / wake.
- Native: giữ nguyên 2 việc trên (dời `host-core`, WP-01.10). **Không** tự gắn lại terminal và không resync chủ động sau sleep / wake (chủ nhân chốt C7, Q2): `on_system_sleep` / `on_system_wake` chỉ ghi log; hành vi kết nối sau wake **giữ nguyên bản Tauri** hôm nay. S4 kịch bản 8 chỉ kiểm app không crash và giống bản Tauri.

### 4.7a Crash UI và gắn lại PTY (X1)

- Sự thật về code: `orrery-core` thoát khi stdin EOF (`apps/core/crates/core-pty/src/server.rs:47-64` gửi `StdinEof`, `:98` trả 0) và session con nằm trong job object `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` của chính `orrery-core` (`core-pty/src/jobs/windows.rs:36`). Shell hôm nay spawn `orrery-core` chỉ với `CREATE_NO_WINDOW`, không đặt vào job của app (`apps/shell/src/pty.rs:301-305`), nên `orrery-core` không chết theo app; nó chết vì stdin đóng. Ở native, UI và host chung 1 process (`panic = "abort"`): crash UI làm đóng pipe stdin, tức là **hôm nay** terminal không sống qua crash app. Câu cũ "PTY sống qua crash UI" bỏ.
- Chốt X1: `orrery-core` thêm chế độ giữ session: stdin EOF thì không thoát ngay, giữ session tối đa `CCM_PTY_GRACE` (mặc định 10 phút **[chờ chủ nhân: C10/C22 mâu thuẫn, đã hỏi]**; C10 chọn "không giữ", C22 chọn "giữ terminal", spec giữ nguyên phần giữ session tới khi chốt); hết hạn mà không ai gắn thì thoát như cũ. Phần `orrery-core` + giao thức gắn lại thuộc SPEC-01 / SPEC-03 và spike **S8** ở P0.
- File (Y2): token gắn lại + cổng WS nằm ở **`<data>/pty-session.json`** do chính `orrery-core` ghi (quyền chỉ user, ghi nguyên tử, chỉ nó ghi / xoá); `instance.json` do `core-instance` của process app ghi, không chứa mục PTY. Hai file, mỗi file 1 bên ghi, nên không còn mất token do ghi đè (R2A-03, R2B-05): thứ tự theo SPEC-00 mục 2.4 bước 3 và SPEC-10 mục 3.1: lấy khoá, đọc `pty-session.json`, kiểm `proto` + kênh, gắn lại hoặc spawn mới, rồi mới ghi `instance.json`; `orrery-core` hết hạn chỉ xoá `pty-session.json`, không đụng `instance.json`.
- Phần Windows (`boot/crash.rs`): panic hook ghi `shell.log` + `crash-<ts>.txt`, flush prefs bằng `try_lock` có deadline 200 ms (không chờ khoá vô hạn: thread panic có thể đang giữ khoá prefs; quá hạn thì ghi bản snapshot cuối, Y12, SPEC-02) rồi abort. Lần mở sau: `core-instance` lấy được khoá (mutex do kernel nhả); `HostCore::prepare` thấy `pty-session.json` còn hạn, `proto` khớp và process `orrery-core` còn sống thì gắn lại thay vì spawn mới; mọi pane hiện lại với nội dung replay (ring 256 KB). Không tự mở lại app (không có tiến trình giám sát; ghi lại nếu chủ nhân muốn).
- **Không gắn chéo kênh** (chủ nhân chốt C23): Preview crash rồi mở bản chính (hoặc ngược lại) trong thời gian giữ session thì bản mở sau **không** gắn vào `orrery-core` của kênh kia dù `proto` khớp; nó gửi `stop` để đóng hết terminal cũ của kênh kia, xoá `pty-session.json`, rồi khôi phục pane theo `restoreMode` + `--resume` (SPEC-10 mục 3.2). Không cần giao thức PTY chung giữa Preview và bản chính. Test: `cross_channel_never_attaches` (thuần, `pty-session.json` mang kênh khác thì quyết định là `StopAndResume`).
- Buộc thoát có chủ ý (Task Manager "End task", tắt máy khi app đang mở; C22 chọn coi như crash, **[chờ chủ nhân: C10/C22 mâu thuẫn, đã hỏi]**): app không phân biệt được với crash vì không kịp gửi `stop`, nên `orrery-core` vào `detached` như crash. Nếu chủ nhân chọn "đóng mọi pane ngay": app xử lý `WM_QUERYENDSESSION` / `WM_ENDSESSION` (tắt máy, log off) bằng `pty.stop()` trước khi trả lời; "End task" thì không bắt được, ghi giới hạn.
- Không giữ được: serve nhúng, remote (điện thoại mất kết nối tới khi mở lại), MCP, bot Telegram chết cùng process app; mở lại thì chạy lại. Ghi trong release notes Preview.
- Test: E2E `shell-crash-recover` (SPEC-09, lệnh bridge `app {op:"crash", where:"ui"|"host-thread"}`): mở lại ngay được, prefs có op cuối, `crash-<ts>.txt` nằm trong bug report, 6 pane gắn lại đúng nội dung (R1B-15); chạy cả khi `ORRERY_E2E_NO_SINGLE=1` vì `pty-session.json` vẫn được ghi trong sandbox (SPEC-10 mục 3.3). Thử trên Windows ở spike S8 (WP-01.S8). Test thuần panic hook: `panic_while_prefs_locked_still_exits` (thoát trong ≤ 300 ms).

### 4.8 Kéo thả file từ Explorer

- Native dùng `FileDropEvent` của GPUI (`Entered`, `Pending`, `Submit`, `Exited` với `ExternalPaths`, `window.rs:1225-1310`), giới hạn 200 file như `drop_paths.rs:5`. Không cần cơ chế `postMessage` + `ICoreWebView2File` của bản Tauri (`drop_paths.rs:20-85`). Đích thả: terminal (dán đường dẫn có quote theo shell), Prompt picker (attachment), Explorer (copy / move).
- Vùng webview con (fallback, Browser pane): child HWND nhận drop riêng theo SPEC-07 mục 5.4 (`ccm:drop-paths`).

### 4.9 Clipboard ảnh

- Trong view (dán vào prompt / terminal agent): `cx.read_from_clipboard()` của GPUI, đọc `ClipboardEntry::Image` (PNG / DIB, `clipboard.rs:97-112`).
- `HostUi::clipboard_image_png` / `set_clipboard_text` gọi từ thread nền (T3): dùng `arboard` (không cần UI thread), giữ đường `ccm:clipboard-image` (`ccm.rs:260-267`, `shot.rs:44-50`) cho webview fallback.

## 5. Kiến trúc view

### 5.1 Root và router strangler

```rust
pub enum Route {
    Monitor,
    Workspace,
    Usage,
    History,
    Extensions,
    Devices,
    Disk,
    Compact,
}

pub enum WindowKind {
    Main,
    Compact,
    Settings(SettingsPage),
}

pub enum Surface {
    Native(fn(&mut Window, &mut App) -> AnyView),
    Web(&'static str),
}

pub struct RouteTable {
    entries: Vec<(Route, Surface)>,
}

pub struct Root {
    route: Route,
    table: Rc<RouteTable>,
    vm: Entity<VmModel>,
    web: Option<Entity<WebSlot>>,
    focus: FocusHandle,
}
```

- `Root` vẽ khung next: rail, header, footer (khi đã port, P4), vùng nội dung theo `RouteTable`. Cấu hình màn từng phase theo bảng SPEC-07 mục 4.8: P3 cả app là **1 instance Vue fallback** `embed=app` (chrome web, không chrome native); P4 khung native + Monitor native, cùng instance đó chạy `embed=app&chrome=none` (vẫn `App.vue` đầy đủ và mọi dịch vụ nền chưa native, chỉ ẩn chrome web; workspace web luôn mount, Y3, Y4); từ P5, sau khi mọi dịch vụ nhóm A + B đã native, instance chuyển `embed=root` và chỉ còn vẽ các vùng pane / view / dialog chưa port (SPEC-07 mục 4.1, 4.3). `Root` không bao giờ huỷ instance đó trước khi chuyển `embed=root` (SPEC-07 mục 6.3). Không bao giờ có 2 instance Vue cùng lúc (X5).
- Settings mở trong **cửa sổ riêng** (`WindowKind::Settings`, cỡ nhớ ở `ccm.settings.size`), giống mac (SPEC-06 mục 4), để E2E và test id 2 nền tảng cùng một mô hình (R1A-33).
- `WebSlot` là chỗ đặt của `WebHost` (SPEC-07): GPUI chỉ giữ hình chữ nhật, báo bounds / vùng hiện / ẩn cho child HWND của wry, không vẽ đè lên vùng đó. Overlay native mở khi webview đang hiện theo luật SPEC-07 mục 3.3: fallback dùng (a) ẩn + ảnh chụp; riêng Browser pane, nếu S5 chứng minh được thì overlay vẽ trong **popup HWND riêng** owned bởi cửa sổ chính (c) để trang không đứng hình (X9).
- Port xong 1 route thì đổi entry sang `Native`, route web tương ứng tắt trong embed. Ép 1 route về web dùng pref chung `ccm.native.forceWeb` (SPEC-07 W10, chỉ Preview và debug); bỏ tên pref riêng `ccm.native.routes`.
- Mỗi route native là 1 `Entity<FeatureView>` tạo lười lần đầu mở, giữ sống khi chuyển route (giữ cuộn, focus), huỷ khi RAM nhóm vượt ngân sách (SPEC-09 mục 6.6).
- Không cuộn ngang (luật repo, R1A-29): Kit cắt chữ dài bằng ellipsis hoặc xuống dòng; E2E kiểm offset cuộn ngang = 0 ở mọi view với cửa sổ cỡ min 420 x 480.

### 5.2 Action, keymap, focus

- Một action chung `RunCommand { id: SharedString }` (`#[derive(Action, Deserialize)]`) cho mọi command của registry SPEC-04 mục 6.2; action cục bộ (dialog, list) khai báo bằng `actions!` trong feature.
- `app/keymap.rs`: từ `core_vm::shortcuts::Registry` sinh `Vec<KeyBinding>` với `KeyContext` (`Workspace`, `Terminal`, `Palette`, `Dialog`, `Editor`); đổi phím thì `cx.clear_key_bindings()` (`app.rs:3001`) rồi `cx.bind_keys(...)` (`app.rs:2995`). Chord `terminal`-reserved không bao giờ bind trong ngữ cảnh `Terminal`.
- Rủi ro R-key (SPEC-04): chord theo mã phím vật lý. GPUI Windows có scan code nội bộ (`events.rs:1652-1653`) nhưng `Keystroke` công khai có trường gì: chưa kiểm. Nếu thiếu thì `KeyCapture` và phím dấu câu (`[`, `]`, `\`, `;`) đọc scan code qua subclass HWND (đường lùi), ghi vào `GPUI_PIN.md`.
- Focus: mỗi vùng (rail, nội dung, footer, pane) có `FocusHandle`; `core_vm::focus::FocusStack` quyết định trả focus khi đóng dialog / popover. F6 / Shift+F6 đi vòng giữa vùng lớn; Tab đi trong vùng; roving bằng mũi tên trong list / tab / toolbar. GPUI có `tab_index` / `focus_next` hay không ở cặp pin WP-05.0: chưa kiểm; nếu không thì Kit tự giữ thứ tự Tab theo `FocusScope`.

### 5.3 Entity nối `core-vm` (đăng ký thay đổi, coalesce)

```rust
pub struct VmModel {
    handle: VmHandle,
    rev: Rev,
    rows: HashMap<Arc<str>, Entity<RowModel>>,
}

pub enum VmChanged {
    Slices(SliceMask),
    Rows(KeyDelta),
}

impl EventEmitter<VmChanged> for VmModel {}
```

- `VmSink` cài `FrameSink` (SPEC-02 B4): `on_frame` chỉ `try_send` vào `async_channel` (không chặn thread pump).
- Foreground task trong `vm/pump.rs`: `recv().await` 1 frame, rồi rút hết `try_recv()` có sẵn, gộp `Changes` (hợp `upserted`, `removed`, OR `slices`, `urgent` nếu có frame khẩn) thành 1 lần `model.update(cx, ...)`. Như vậy tối đa 1 cập nhật mỗi vòng executor, tự gom khi UI bận.
- `VmModel` chỉ `cx.notify()` khi `Changes` khác rỗng; `cx.emit(VmChanged::Rows)` để list chỉ notify `Entity<RowModel>` có id trong `upserted`.
- Đọc không khoá (R1A-15): `Pump` (ở `host-core::monitor`) xuất `ArcSwap<VmSnapshot>` mỗi rev; khi nhận `Frame`, `VmModel` lấy `Pump::snapshot()` (`Arc<VmSnapshot>` bất biến, cấu trúc chia sẻ `Arc<T>` theo entity, SPEC-02 B4) rồi view đọc thẳng từ đó. UI thread không bao giờ chờ khoá đọc / ghi của pump, kể cả lúc 2 000 event/s. Struct `Frame` / `FrameDto` theo SPEC-02 B4 là nguồn duy nhất (R1A-26; trường `rev`, `base_rev`, `full`, `terminal_order`, `order_changed`, `header`); gộp nhiều frame thì giữ liên tục `base_rev` của frame đầu tới `rev` của frame cuối, lệch thì xin frame `full`.
- View dẫn xuất (rail, inbox, usage) đăng ký `handle.observe(DerivedView::X)` khi view sống, thả guard khi view bị huỷ (chỉ tính khi có người xem).
- Cửa sổ ẩn / hiện: `handle.set_visible(..)`; focus terminal / agent: `handle.set_focus(..)`.

### 5.4 Theme, font, i18n

- Theme: `ui/theme.rs` (SPEC-04 mục 1.8) đổi `Tokens` của `ui-base::theme` (X2) sang `gpui::Hsla` và `gpui_component::theme` (tên trường chưa kiểm), đặt `cx.set_global(ActiveTheme)` (`app.rs:2840`), `cx.refresh_windows()` khi đổi. Theo OS khi chưa chọn: `UISettings` màu `Background` hoặc `window.appearance()` (`gpui/src/window.rs:3613`). Đổi theme thì gọi lại `os/dwm.rs` (mục 3.1) và tray không đổi (tray theo theme taskbar).
- Font: nạp TTF bundle (SPEC-04 mục 2.4) bằng `text_system().add_fonts` lúc khởi động cho 2 họ đang chọn, nạp lười họ khác. Thư mục `fonts/` cạnh exe.
- i18n: `ui-base::i18n::Catalog` (X2, cùng bản `host-core` dùng cho tray / dialog) làm global; helper `t(cx, key)` / `t_args(cx, key, &[(name, value)])`; đổi `ccm.locale` thì `refresh_windows` + `tray_refresh`. Không chuỗi cứng trong `apps/win/src` (lint `scripts/lint-ui-strings.mjs`, SPEC-04 mục 4).

## 6. Accessibility mức cơ bản (C11)

### 6.1 GPUI có gì ở Windows

- Có cây a11y: `accesskit_windows::Adapter` gắn vào HWND (`gpui_windows/src/window.rs:1113-1170`), AccessKit dịch sang UI Automation nên Narrator / NVDA đọc được (docs `_accessibility` của các fork GPUI trên docs.rs, tra 09/12/2026). Cây chỉ dựng khi có client UIA kết nối (không tốn khi không dùng).
- Element có `.role(accesskit::Role)`, `.accessibility_id(..)`, `.aria_label(..)`, `.aria_description(..)`, `.aria_keyshortcuts(..)` và báo node đang focus (`gpui/src/elements/div.rs:1353-1402`). Zed bản thân gắn rất ít role (một fork ghi "Zed currently doesn't set any a11y APIs on any UI elements"; ngày của nhận xét chưa kiểm), nên độ chín của phần này thấp.
- gpui-component có `live_region.rs` (chưa kiểm API) cho thông báo trạng thái.

### 6.2 Phần thiếu và cách đáp ứng

| Thiếu | Cách |
|---|---|
| Widget chuẩn không tự có role | Mọi `Kit::<Widget>` (SPEC-04 mục 5) bắt buộc gắn `role` + `aria_label` (nhãn đã dịch); test `#[gpui::test]` duyệt cây a11y của từng Kit, thiếu nhãn thì fail |
| Trạng thái chỉ hiện bằng màu | Luật repo: status = icon + chữ + màu; chip / badge có `aria_label` gồm chữ trạng thái |
| Thông báo động (toast trong app, kết quả copy, câu hỏi mới) | `live_region` của gpui-component (polite); nếu không dùng được thì đặt `aria_label` của 1 node ẩn cố định và báo đổi |
| Terminal vẽ tay | Node `Role::Terminal`, nhãn "Terminal <tên pane>", mô tả = dòng cuối có chữ (`term-core::snapshot_text` 1 dòng); không xuất cả lưới (ngoài phạm vi C11) |
| Chart, QR, sao | Chart có bảng chữ thay thế; QR có nhãn + chuỗi ghép nối dạng chữ; sao nền ẩn khỏi cây |
| Tray, toast, titlebar | Là thành phần hệ thống, Narrator đọc sẵn; tooltip tray và nhãn overlay badge lấy từ catalog |

### 6.3 "Bàn phím đủ"

- Mọi lệnh có trong palette Ctrl+K (không có menu bar trên Windows, SPEC-04 mục 6.3); mọi command có phím tắt hiện phím trong palette và tooltip.
- Mọi control tới được bằng Tab / mũi tên; focus ring 2 px token `focus` luôn hiện khi điều hướng bằng phím.
- Dialog trap Tab, Esc đóng, trả focus; popover Esc đóng.
- Thao tác chỉ có chuột phải có đường phím: kéo tab (Mod+Shift+PgUp/PgDn), chia pane, đổi cỡ splitter (← → khi splitter focus), menu ngữ cảnh (Shift+F10 / phím Menu).
- Checklist QA tay WP-05.11: đi hết Monitor + Settings chỉ bằng bàn phím; Narrator đọc tên + vai trò của 20 control mẫu (dòng QA cố định mỗi cổng).
- Tự động (R1B-17): E2E `a11y-tab-walk` mỗi nhóm (SPEC-09): Tab / Shift+Tab qua bridge, mọi node tương tác nhận `focused` ít nhất 1 lần, không bẫy focus ngoài dialog, Esc đóng dialog trả focus về chỗ cũ.

## 7. E2E bridge Windows (giao thức chung SPEC-09 mục 4)

SPEC-09 mục 4 là nguồn duy nhất cho giao thức, lệnh, mã lỗi, test id và bảo mật. Mục này chỉ ghi phần Windows; chỗ nào lệch thì theo SPEC-09.

### 7.1 Bật và bảo vệ

- Chỉ biên dịch khi cargo feature `e2e` (bật ở build debug và build QA, không có trong release). Build QA định nghĩa ở SPEC-09 mục 4.5 (nguồn tên, R2A-26): `cargo build --profile qa --features e2e`, `[profile.qa]` kế thừa `release` (cùng `opt-level`, `lto`) để số đo gần bản phát hành; identifier `dev.ccm.orrery.shell` như debug, data dir tạm. Chạy khi có `ORRERY_E2E_PORT` + `ORRERY_E2E_TOKEN` (SPEC-00 mục 8).
- Truyền tải: WebSocket `ws://127.0.0.1:<port>/e2e`, subprotocol `orrery.e2e.<token>`, mỗi frame text 1 JSON `{id, cmd, args}`; type trong crate `e2e-proto` (SPEC-09 mục 4.2). Server dùng chung 2 nền tảng (R1A-10, R1B-26): crate Rust `e2e-host` (tokio trên host-rt, kiểm token, loopback, sandbox), **không** nằm trong `host-core` để bản release không kéo theo. `apps/win/src/e2e/` chỉ là adapter cài trait UI của `e2e-host` (duyệt cây, input, chụp, metrics), lệnh chạy trên UI thread qua `UiJob` (T5).
- Chống lọt vào bản phát hành (R1B-26): `compile_error!` khi feature `e2e` bật cùng `ORRERY_CHANNEL` là `preview` hoặc `stable`; job release CI in features của `cargo metadata`, fail nếu có `e2e`; `check-no-bridge.mjs` quét chuỗi `orrery.e2e` và `ORRERY_E2E_NO_SINGLE` trong exe release.
- Không lấy focus của chủ nhân (X16, R1B-10): build `e2e` mở cửa sổ bằng `SWP_NOACTIVATE`, không gọi `SetForegroundWindow`; `key {os:true}` (SendInput thật) chỉ chạy khi runner có cờ `--os-input` trong phiên riêng, chạy theo lịch đêm khi máy bật mà không ai dùng (ANSWERS-R3 C20, SPEC-09); ban ngày đi đường event nội bộ.
- Biến `CCM_E2E_*` hiện có (`CCM_E2E_PICK_FOLDER` ở `folder_pick.rs:16-26`, menu toast log `menu_toast.rs:300-313`...) giữ nguyên trong `host-core`.

### 7.2 Gắn test id trong GPUI

- Test id theo SPEC-09 mục 4.3: `<feature>.<phần-tử>[.<khoá>]`, chữ thường, `.` giữa các tầng, khoá là id thực thể (ví dụ `monitor.card.<sessionId>`, `workspace.pane.<paneId>.term`). Bỏ dạng kebab `monitor-card:t1` cũ. Kit nhận `test_id: SharedString` và gắn **đồng thời** `.id(test_id)` (cho state GPUI) và `.accessibility_id(test_id)` (`div.rs:1372`), để 1 id phục vụ cả E2E lẫn công cụ UIA (Accessibility Insights).
- Thu bounds: helper `test_tag(id, element)` đăng ký vào `E2eTree` (global, chỉ khi feature `e2e`) trong `prepaint` với bounds cửa sổ, `label` / `value` hiển thị, `enabled`, `focused`, `visible` (đúng `NodeInfo` của SPEC-09). Cây làm mới mỗi frame có vẽ; bản đọc cho bridge là bản của frame cuối. Build E2E tự kiểm không có node tương tác thiếu id (SPEC-09 T6).

### 7.3 Lệnh: phần cài trên Windows

Bảng lệnh chung ở SPEC-09 mục 4.2 (`hello`, `tree`, `find`, `click`, `type`, `key`, `scroll`, `text`, `screenshot`, `waitFor`, `metrics`, `prefs.*`, `seed`, `window`, `terminal.*`, `latency.key`, `app`, `ime.replay`). Bảng dưới ghi cách cài trên Windows cho `ime.replay`, `app crash` (đã có ở SPEC-09) và 4 lệnh R1A-10 đề nghị thêm vào bảng chung (`vm`, `menu`, `status-item`, `answer`; SPEC-09 quyết, nền tảng không có trả `unsupported`):

| Lệnh | Windows |
|---|---|
| `vm {slice}` | dump JSON slice `core-vm` (đối chiếu golden) |
| `menu {path}` | `unsupported` (không có menu bar, C10 chỉ mac) |
| `status-item` | đọc `TrayModel` hiện tại, bấm mục theo id |
| `answer` | trả lời trước hộp `confirm` như `CCM_E2E_*` hiện có |
| `ime.replay {script}` | phát lại chuỗi `VK_BACK` + `KEYEVENTF_UNICODE` đã ghi từ Unikey / EVKey cả 2 chế độ, qua đường `PostMessageW` vào HWND (R1B-16) |
| `app {op:"crash", where}` | `where`: `ui` (panic trong UI thread), `host-thread` (panic trên host-rt) (R1B-15) |

Cách cài:
- Click / key: tạo `PlatformInput` (mouse down / up tại tâm bounds, key down / up) và đưa vào cửa sổ qua đường dispatch của GPUI. API công khai cho cửa sổ thật (không phải `VisualTestContext`): chưa kiểm. Đường lùi: `PostMessageW(WM_LBUTTONDOWN/UP, WM_KEYDOWN/UP, WM_CHAR)` vào HWND (không cần cửa sổ ở foreground, khác `SendInput`).
- `screenshot`: ghi PNG vào `ORRERY_E2E_OUT`, trả `{path, w, h}` (không trả base64). Chụp bằng **Windows.Graphics.Capture** `CreateForWindow(hwnd)` (Windows 10 1903+), tắt viền vàng bằng `IsBorderRequired = false` khi build ≥ 20348; đường lùi `PrintWindow(hwnd, PW_RENDERFULLCONTENT)`. Swapchain DX11 flip-model có thể làm `PrintWindow` trả ảnh đen (chưa kiểm với GPUI): S5 đo cả 2. Vùng webview ghép bằng `WebHost::capture` theo rect (SPEC-07 mục 7.4).
- `metrics`: `rssPrivate` theo định nghĩa SPEC-09 mục 6.1 (private bytes process app, tính thêm process WebView2 của app ở số đo riêng), `cpu`, `frames`, `threads`, `handles`.
- Runner Node chung `apps/e2e-native` (SPEC-09) thay `apps/shell/e2e/*.cjs` (131 file hôm nay, `run.cjs` chạy 58 tên).

## 8. Đóng gói và update

### 8.1 cargo-packager NSIS

Một file `apps/win/Packager.toml` + biến `ORRERY_CHANNEL=preview|stable` đổi các trường theo SPEC-10 mục 5.1 (SPEC-10 là hợp đồng tên, bundle id, AUMID, asset; mục này khớp theo):

| Mục | Bản chính | Preview |
|---|---|---|
| `product_name` | Orrery | Orrery Preview |
| `identifier` (installer) | `dev.ccm.monitor` | `dev.ccm.monitor.preview` (khoá uninstall / thư mục cài `%LOCALAPPDATA%\Orrery Preview`; data dir vẫn `ccm`, C13; SPEC-10 mục 2.1) |
| `binaries` | `Orrery.exe` (main, cùng tên exe Tauri để cài đè tại chỗ), `orrery-core.exe`, `orrery-bridge.exe` | `Orrery Preview.exe` + 2 sidecar, build với `ORRERY_CHANNEL=preview` |
| `resources` | `fonts/` (TTF + `fonts-LICENSES.txt`), `web/` (bản embed fallback, tới P12), `layout-daemon/ccm-project-model.gradle`, `apk/orrery-remote.apk`, `apk/version.txt` (giống `tauri.release.json` resources) | như bên trái |
| `deep_link_protocols` | `agent-monitor` | `agent-monitor` (mục 4.5) |
| `nsis.install_mode` | `currentUser` (như `tauri.release.json`) | `currentUser` |
| `nsis.template` | `installer.nsi` riêng | dùng chung, đổi biến |
| `windows.digest_algorithm` | `sha256` | `sha256` |
| `windows.sign_command` | không đặt: không ký Authenticode (C17) | như bên trái |
| File version (4 số) | `5.N.0.65535` | `5.N.0.<số preview>` (luôn nhỏ hơn bản chính cùng 5.N, R1B-30; SPEC-10 mục 1) |

- Template NSIS riêng (`nsis.template`) vì cần: (1) port nguyên `hooks.nsh` (gỡ bản Electron cũ theo GUID, giữ trạng thái Run key; `apps/shell/nsis/hooks.nsh`); (2) shortcut Start Menu có `System.AppUserModel.ID` và `System.AppUserModel.ToastActivatorCLSID` + khoá `HKCU\Software\Classes\CLSID\{<CLSID>}\LocalServer32` cho ô reply toast (mục 4.2, C6); (3) cài WebView2 khi thiếu; (4) cờ `--force-run` chạy app sau khi cài (đường update hôm nay dùng `/S --updated --force-run`, `update_host.rs:72`).
- **Cài bản native lên bản Tauri** (G5): cùng `identifier` + cùng thư mục cài + cùng tên `Orrery.exe` thì NSIS ghi đè tại chỗ; template xoá file Tauri còn thừa (`resources\web` chỉ sau khi 5.0 chạy lần đầu thành công, SPEC-10 mục 5.5) và shortcut cũ. Trình tự migrate, gỡ Preview, trỏ lại autostart: SPEC-10 mục 5.5, 5.7.
- WebView2: `WindowsConfig` của cargo-packager chỉ có 6 trường (digest, thumbprint, tsp, timestamp, downgrade, sign_command; docs.rs, tra 09/12/2026), không có chế độ cài WebView2 như Tauri (`webviewInstallMode downloadBootstrapper silent`). Template tự kiểm khoá `HKLM\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}` (và HKCU) rồi chạy `MicrosoftEdgeWebview2Setup.exe /silent /install` (bootstrapper ~2 MB đóng kèm). App vẫn chạy khi thiếu WebView2, chỉ phần webview báo lỗi có hướng dẫn.
- Máy không có WebView2 và offline (R1B-20): từ P3 tới P11 phần lớn UI qua webview fallback nên app gần như trống. Yêu cầu: Monitor / Workspace native (từ P4 / P5) chạy được; chỗ fallback hiện hướng dẫn cài WebView2; tray có mục "Kiểm tra bản mới" không cần webview. Test VM Windows 10 sạch, không WebView2, ngắt mạng ở G3 và G5 (SPEC-10 WP-10.5).
- Cỡ installer: giữ cảnh báo > 70 MB (`dist-tauri.mjs:13`, `:175`).
- Không ký Authenticode (C17): installer và `Orrery.exe` không có chữ ký; SmartScreen hiện "Windows protected your PC" ở lần cài đầu (và có thể sau mỗi bản mới tới khi đủ uy tín tải). Hướng dẫn trong README, trang Releases và release notes: bấm "More info" rồi "Run anyway"; tải từ GitHub Releases chính thức, so SHA-256 trên trang release. Update tự động không qua SmartScreen theo cùng cách (updater chạy NSIS `/S` từ app) và vẫn kiểm chữ ký gói bằng khoá cargo-packager-updater (mục 8.3) trước khi chạy. Test G5: VM Windows sạch, cài từ trình duyệt, ghi ảnh hộp SmartScreen vào hướng dẫn.

### 8.2 Kênh Preview trong binary

- Kênh Preview chỉ phát tới G5; sau G5 dừng, P6 đến P11 phát thẳng bản chính (ANSWERS-R3 C13, SPEC-10 mục 5.7). Mã kênh vẫn giữ để bản Preview đã cài nhận mục chuyển sang bản chính.
- Kênh lấy từ `host_core::Channel::current()` (SPEC-10 mục 2.1), đọc `option_env!("ORRERY_CHANNEL")` lúc biên dịch, không đọc env lúc chạy để user không chạy nhầm kênh. Kênh đổi: tên hiển thị, tên cửa sổ, AUMID, endpoint feed, khoá công khai updater. Không đổi (test `channel_never_changes_shared_identity`): data dir `ccm`, keyring service `Orrery`, scheme `agent-monitor`, tên value autostart "Orrery", khoá `core-instance` và mutex tương thích `dev.ccm.monitor-sim` (mục 4.4).

### 8.3 cargo-packager-updater

- `check_update(current, Config { endpoints, pubkey, windows: install_mode })` rồi `download_and_install()` (README crate, tra 09/12/2026). Chạy trên host-rt, không trên UI thread. `install_mode = Passive` (hiện thanh tiến độ, không hỏi); cách updater gọi NSIS (args nào, có thoát app trước không): chưa kiểm, WP-05.13 đọc source 0.2.3; yêu cầu: app gọi `HostCore::shutdown()` đủ bước trước khi chạy installer, installer chạy lại app sau khi xong.
- Endpoint (R1A-35, R1B-11): theo sơ đồ duy nhất của SPEC-10 mục 5.4, JSON tĩnh trên GitHub Releases: bản chính `https://github.com/JLSoft-Together/Orrery/releases/download/feed-stable/latest.json`, Preview `.../releases/download/feed-preview/latest.json` (repo theo `update/github.rs:11`). Release `feed-*` luôn `prerelease: true`, không bao giờ `--latest`, để `releases/latest` của updater 4.x không bao giờ trả tag feed. Bỏ sơ đồ cũ `latest-win.json` + tag `preview-latest`. JSON: `version`, `minOs`, `pub_date`, `notes`, `platforms.windows-x86_64 { url, signature, format: "nsis" }`. File tĩnh không trả 204: so `version` ở phía app.
- Ký: `cargo packager signer generate` tạo **2 cặp khoá** (Preview, chính; SPEC-10 mục 5.2); khoá riêng ở GitHub secret `ORRERY_UPDATER_KEY` (+ mật khẩu) theo kênh, public key nhúng vào binary lúc biên dịch (`env!("ORRERY_UPDATER_PUBKEY")`). Mục chuyển Preview sang bản chính trong feed Preview ký bằng khoá Preview (R1B-24, SPEC-10 mục 5.7). Mất khoá riêng = không update được nữa: lưu bản sao offline (C17). Khoá này không phải Authenticode: nó chỉ chứng minh gói update do ta phát hành, SmartScreen không đọc.
- UI update (Settings > Update, `update.env` ở `update_host.rs:269`) giữ hợp đồng `kind` / `assetKind` / `canDownload`; `CCM_UPDATE_FEED` vẫn ép endpoint cho test (`docs/env.md`).

### 8.4 Script build thay `dist-tauri.mjs`

`scripts/dist-native.mjs` nhánh Windows (tên script theo SPEC-10 WP-10.5; giữ export test được như `dist-tauri.mjs:17-43`):
1. `npm run build -w @ccm/web` (chỉ khi còn fallback, tới P12).
2. `cargo build --release --locked -p core-bin -p core-bridge -j <jobs> --target x86_64-pc-windows-msvc` trong `apps/core` (như `dist-tauri.mjs:162`).
3. `scripts/gen-fonts-native.mjs` (SPEC-04 WP-04.4), stage APK (`stageApk`, `dist-tauri.mjs:103-125`), daemon kit (`:54-61`).
4. `ORRERY_CHANNEL=<kênh> cargo build --release --locked -j <jobs>` trong `apps/win`.
5. `cargo packager --release --config Packager.toml --formats nsis`.
6. Ký file update bằng khoá của kênh, sinh `latest.json`, đổi tên thành `Orrery_Setup_<ver>.exe` / `Orrery_Preview_Setup_<ver>.exe` (mẫu tên SPEC-10 bảng 2.1, mục 5.1; release `v5.x` đính kèm asset cầu `Orrery-Setup-4.2.N.exe` theo SPEC-10 mục 5.6), chép vào `apps/win/release/`, kiểm cỡ.
- `jobs()` giữ giới hạn `JIN_MAX_THREADS`, max 6 (`dist-tauri.mjs:39-43`).
- CI (`.github/workflows/desktop.yml`): thêm job `windows-latest` cho tag `preview-v*` chạy `npm run dist:native -- --win --preview`; job bản chính đổi sang native ở G5; sau G5 dừng job Preview (ANSWERS-R3 C13: P6 đến P11 phát thẳng bản chính). CI chỉ build (C16), không bước ký Authenticode (C17). Thêm `Swatinem/rust-cache` cho `apps/win`.

## 9. Spike, ngân sách

### 9.1 S1 (phần GPUI, ngoài terminal)

Chủ spike S1 là SPEC-03 WP-03.S1 (Z3); kịch bản terminal ở SPEC-03 mục 6 S1. Phần riêng Windows dưới đây (khung app GPUI, ngoài terminal) do WP-03.S1 chạy thêm trong cùng thư mục `spikes/native/s1-term-win/`, ghi vào cùng `REPORT.md`:

| # | Kịch bản | Đạt |
|---|---|---|
| 1 | Mở exe tới frame đầu có `Root` + 1 list 500 dòng giả | ≤ 400 ms trên máy chủ nhân (phần UI của ngưỡng 1,5 s C15) |
| 2 | List ảo hoá 10 000 dòng (gpui-component), cuộn touchpad | p95 frame ≤ 16,7 ms |
| 3 | Đổi theme liên tục qua mọi id trong danh sách theme của SPEC-04 (22 theme thực + 4 alias; C3 "23" chờ chủ nhân diễn giải, X26) | < 100 ms mỗi lần, không nháy trắng (SPEC-04 mục 1.8) |
| 4 | Kéo cửa sổ giữa 2 màn 100% và 150% | chữ nét, layout không nhảy, title bar đúng màu |
| 5 | Cửa sổ ẩn 30 phút, không event | CPU ≤ 0,1% một nhân, không wakeup định kỳ của GPUI (đo ETW / Process Explorer) |
| 6 | Tiếng Việt Be Vietnam Pro + Inter ở 12 / 13 / 14 px | dấu xếp đúng, so ảnh với web (R-font-2) |

### 9.2 S3 (IME)

SPEC-03 mục 6 S3 (Unikey / EVKey Telex + VNI, 2 chế độ gửi phím; IME Nhật / Trung; mất focus giữa lúc soạn). Thêm: ô Input của gpui-component, ô Search của palette, Input trong Dialog; gõ khi cửa sổ vừa được focus bằng click vào tray. Hỏng thì ghi bản vá theo mục 2.3.

### 9.3 S4 (tray + notification)

| # | Kịch bản | Đạt |
|---|---|---|
| 1 | Tạo tray sau `Application::run`, menu 8 mục chờ + 6 mục cố định | menu mở bằng click phải, mục bấm được, đổi menu 10 lần/giây trong 10 s không rò handle (GDI / USER object ổn định) |
| 2 | Đổi icon 4 trạng thái x 3 biến thể x 4 cỡ; đổi DPI | icon đúng cỡ, gate 1 s giữ đúng |
| 3 | Toast có 3 nút trả lời + Open + Snooze, app đang chạy | bấm nút: deep link `menu` tới app < 500 ms, đúng pane |
| 4 | Như 3, nhưng thoát app trước khi bấm | bấm nút mở app, link được xử lý sau khi UI sẵn sàng |
| 5 | AUMID chưa đăng ký (máy sạch, chưa có shortcut) | toast vẫn hiện với tên "Orrery" nhờ khoá `AppUserModelId` |
| 6 | Overlay badge 0, 1, 9, 9+; flash Critical khi không focus, dừng khi focus | đúng như bản Tauri |
| 7 | Single instance: chạy exe lần 2 có `agent-monitor://focus?...`; chạy Tauri 4.1 khi native đang chạy (lớp tương thích mutex plugin) và ngược lại | link tới đúng instance; 4.1 mở sau thì chuyển args rồi thoát; khác kênh thì hỏi tắt (SPEC-10 mục 3.2) |
| 8 | Sleep máy 2 phút rồi wake | App không crash, không tự gắn lại / resync chủ động (C7); hành vi terminal và Monitor giống bản Tauri 4.1 trên cùng máy |
| 9 | Toast pane chờ input có ô nhập + Send (C6): gõ "ok" rồi Send, lần 1 app đang chạy, lần 2 app đã thoát | pane nhận "ok" + Enter < 500 ms (app chạy) hoặc sau khi app mở xong (app thoát, COM activator); pane đã đóng thì từ chối có thông báo; `shell.log` không chứa chữ đã gõ |

### 9.4 S5 (phần Windows của webview con)

Chủ spike S5 là SPEC-07 WP-07.0 (Z3); kịch bản chung ở SPEC-07 mục 8, kết quả ở `spikes/native/s5-webview/REPORT.md`. Phần Windows WP-07.0 chạy thêm: wry `build_as_child` trên HWND của GPUI (`raw_window_handle`, `window.rs:607`); resize liên tục 10 s không nháy; ẩn / hiện khi đổi route; focus chuyển Tab giữa GPUI và webview; xung đột bản crate `windows` / `webview2-com` giữa GPUI, wry, tray-icon (kiểm `cargo tree -d`); chụp `screenshot` ra ảnh đúng (WGC vs PrintWindow).

Overlay trên Browser pane đo **cả 2 cách** (X9, R1A-09): (a) ẩn webview + ảnh chụp, và (c) overlay vẽ trong popup HWND riêng do GPUI tạo (cửa sổ owned bởi main, `WS_EX_TOOLWINDOW`, không viền, đặt trên child HWND của webview; bóng và trong suốt nếu GPUI cho phép), dùng cho palette Ctrl+K, popover, dialog. Ngưỡng: Ctrl+K mở < 50 ms khi Browser pane đang hiện; trang trong Browser pane không đứng hình; IME Telex gõ được trong ô palette của popup; focus trả về đúng chỗ khi đóng. (c) đạt thì Browser pane dùng (c) cho mọi overlay chồng nó; webview fallback vẫn (a). Không đạt: ghi rõ hạn chế cho chủ nhân duyệt trước P3 (SPEC-07 mục 3.3, S5.5).

### 9.5 Ngân sách RAM / CPU của UI Windows (C15)

Định nghĩa đo (A, A1, B) **và bảng chia ngân sách theo nhóm** đều ở SPEC-09 mục 6.1, 6.6, nguồn duy nhất (X7, R2A-17); mục này không giữ bảng chia riêng. Tóm tắt phần Windows: **A** = private bytes của process app `Orrery.exe` (host + UI chung process); **B** = tổng private bytes mọi process WebView2 do app tạo, đo riêng khi có webview đang mở (1 instance fallback ≤ 150 MB theo SPEC-07 S5.10); không tính `orrery-core` và CLI agent (ghi `cpu_core_pct` của `orrery-core` vào báo cáo, không chặn). Ngưỡng đã chốt (C11): A (host + UI) ≤ 350 MB; A1 (phần UI) đề xuất ≤ 250 MB theo SPEC-09. Mốc so sánh: bản 4.0.11 `Orrery.exe` (Rust) 109 MB, WebView2 7 process 725 MB, ~38% một nhân (`R0-digest.md` mục 8). Số "host nhàn": đo ở P0 trên 4.1.x, đo lại ở G1 trên Tauri 4.2 (process shell trừ WebView2, R1B-06, R2A-17). Các số trong SPEC-03 mục 3.8 (terminal ≤ 15 MiB / pane) là ràng buộc kỹ thuật của renderer, cộng vào bảng SPEC-09 6.6.

CPU khi ẩn < 1% một nhân: không timer vẽ, pump `core-vm` 1 000 ms khi ẩn, terminal ẩn không shape (SPEC-03 mục 3.8), sao Galaxy dừng khi ẩn (C4), tray gate 1 s, poll pin 30 s. Gõ phím tới hiện chữ < 16 ms (S1 SPEC-03 mục 3). Soak G5 / G12 chạy **2 lượt** theo SPEC-09 (Y9, R2B-02): lượt bản QA (`--profile qa --features e2e`, tối ưu như release, có bridge) chấm độ trễ gõ, nội dung pane, A1; lượt bản release đã ký chấm A bằng sampler ngoài; báo cáo ghi chênh lệch QA / release. Mem log hiện có (`mem_log.rs`, mỗi 30 phút) dời `host-core` để soak dài có dữ liệu.

## 10. Gói việc WP-05.x

Cỡ: S ≤ 2 ngày, M 3 đến 6 ngày, L > 6 ngày (cố chia). Mọi WP: không comment trong code (rule chủ nhân; giao subagent phải ghi rule này trong prompt), mỗi file `apps/win/src` ≤ 400 dòng (mục 1.2), cập nhật `.code_index/`, không build bản phát hành (Preview / stable, ký) để verify.

Cột chuẩn (RESOLUTIONS-R3 Z4): `phase` theo PLAN mục 4; `máy`: `win` = máy Windows, `mac` = máy Mac, `any` = máy nào cũng được. Toàn bộ WP-05.x chạy trên máy Windows: agent ở máy Mac không biên dịch được `apps/win` (GPUI, WebView2, crate `windows`), chỉ chạy được test thuần tách khỏi Win32 (mục 1.2). Cột `xong khi` tách 2 dòng (Z2): **Agent tự kiểm** là lệnh agent tự chạy và đọc kết quả (unit, `#[gpui::test]`, clippy, `cargo test`), chỉ chạy đúng lệnh ghi trong ô; **Cổng kiểm** là E2E, app mở được, QA tay, đo, chạy khi đóng cổng theo SPEC-09. Agent được tự build debug / QA và chạy E2E nhóm của WP mình trong giới hạn 90% CPU / RAM (ANSWERS-R3 C31, riêng dự án này); không build phát hành, không ký. Ô `phụ thuộc` chỉ chứa id WP hoặc cổng `G<n>`. Câu `gpui`, `sleep`, `winsign` đã chốt (C8, C7, C17); chỉ phần giữ session mục 4.7a còn chờ C10 / C22.

| id | phase | máy | tên | file chạm | bước | test | xong khi (agent / cổng) | phụ thuộc | size |
|---|---|---|---|---|---|---|---|---|---|
| 05.0 | P0 | win | Chốt pin + license + mirror | `spikes/native/s0-pin/*`, `apps/win/GPUI_PIN.md`, `deny.toml`, mirror vendor | 1. Dựng app rỗng với gpui-kit 0.13.0 + `gpui-pre =0.3.16`. 2. `deny.toml`: cho phép license permissive (MIT, Apache-2.0, BSD-2/3, ISC, Zlib, Unicode-3.0, CC0-1.0, BSL-1.0, CDLA-Permissive-2.0, OFL-1.1 cho font) và copyleft yếu cấp file MPL-2.0 có ghi lý do; cấm GPL, AGPL, LGPL (R1A-27). 3. `cargo vendor` vào mirror + phương án B (mục 2.3, R1A-19). 4. Liệt kê crate snapshot con, `cargo tree -d` (R10). 5. Ghi `GPUI_PIN.md` (cặp pin, commit Zed 344bcda, lệnh mirror) và `spikes/native/s0-pin/REPORT.md`. Câu `gpui` chưa trả lời thì làm theo mặc định (cặp pin này) | `cargo deny check licenses`; build app rỗng từ mirror khi tắt mạng (`CARGO_NET_OFFLINE=true`) | **Agent tự kiểm:** `cargo deny check licenses` xanh; `cargo build --locked -j 4` app rỗng xanh, lần 2 với `CARGO_NET_OFFLINE=true` từ mirror xanh; `GPUI_PIN.md` đủ 5 mục trên.<br>**Cổng kiểm (G0):** app rỗng mở cửa sổ trống trên Windows; REPORT có dòng chủ nhân ghi "duyệt" câu `gpui` (X21) | không | S |
| 05.1 | P0 | win | Spike S4 tray / toast | `spikes/native/s4-tray-win/*` | 1. Dựng app GPUI tối thiểu theo cặp pin WP-05.0 + `tray-icon` + toast. 2. Chạy 9 kịch bản mục 9.3. 3. Đếm GDI / USER object bằng `GetGuiResources` ghi CSV. 4. Ghi số, log, kết luận (giữ `tray-icon` hay đường lùi tray Win32, R3) vào `spikes/native/s4-tray-win/REPORT.md` | `cargo test -j 4` phần thuần trong spike (dựng XML toast, `TrayModel` sang mục menu); kịch bản `qa-do.mjs` tray / toast (SPEC-09 G0): mở menu tray, đổi icon, bấm nút toast, đọc log deep link | **Agent tự kiểm:** `cargo test --locked -j 4` trong spike xanh; REPORT đủ 9 dòng có số và CSV handle.<br>**Cổng kiểm (G0):** 9 mục mục 9.3 đạt trên máy Windows (log `qa-do.mjs` đính REPORT), hoặc REPORT chọn đường lùi tray Win32 và chủ nhân ghi "duyệt" | WP-05.0 | M |
| 05.2 | P0 | win | (thuộc SPEC-03 WP-03.S1 và SPEC-07 WP-07.0) | xem WP-03.S1, WP-07.0 | Xem SPEC-03 WP-03.S1 (S1, chủ duy nhất; chạy thêm 6 kịch bản khung app mục 9.1 trong `spikes/native/s1-term-win/`) và SPEC-07 WP-07.0 (S5, chủ duy nhất; phần Windows theo mục 9.4) | xem WP-03.S1, WP-07.0 | xem WP-03.S1, WP-07.0 | xem WP-03.S1, WP-07.0 | - |
| 05.3 | P3 | win | Khung crate + boot | `apps/win/{Cargo.toml,build.rs,src/main.rs,src/boot/*}`, `apps/win/tests/boot.rs` | 1. Args. 2. `core_instance::acquire` đầu tiên + lớp tương thích mutex plugin có bộ lọc đối số (mục 4.4). 3. Log `[win]`. 4. Panic hook ghi `shell.log` + `crash-<ts>.txt` + flush prefs `try_lock` deadline 200 ms rồi abort. 5. `HostCore::prepare` (gắn lại `orrery-core` đang giữ session qua `pty-session.json` nếu có, mục 4.7a). 6. Lỗi cổng = `MessageBoxW` (thay `fail` ở `main.rs:113-124`). 7. `Application::run`, QuitMode Explicit | `apps/win/tests/boot.rs`: parse args, tên mutex, dữ liệu `WM_COPYDATA`, bộ lọc đối số; chạy exe 2 lần; E2E `e2e/shell/shell-crash-recover` | **Agent tự kiểm:** `cargo test --locked -j 4` và `cargo clippy --locked -j 4 -- -D warnings` trong `apps/win` xanh (gồm `tests/boot.rs`).<br>**Cổng kiểm (G3):** chạy exe lần 2 thì args sang lần 1; Tauri 4.1 / 4.2 và native thấy nhau (ma trận WP-10.1, `scripts/instance-matrix.mjs`); E2E `e2e/shell/shell-crash-recover` xanh | WP-05.0, WP-01.13, WP-01.17, WP-10.1 | M |
| 05.4 | P3 | win | Cửa sổ | `apps/win/src/window/*`, `apps/win/src/os/dwm.rs` | main + compact, bounds vật lý ↔ logic, on_screen, zoom rem, đóng = ẩn + toast lần đầu, title bar theo theme, caption color Win11 (mục 3) | test thuần bounds / zoom với danh sách display giả (rút màn phụ khi app ẩn, 2 màn khác scale, toạ độ âm, màn dọc); đọc / ghi chéo `shell-appearance.json` giữa Tauri và native (R1B-18); E2E mở, ẩn, đổi theme; checklist QA DPI 6 dòng ở G3, G5, G9 | **Agent tự kiểm:** `cargo test --locked -j 4` trong `apps/win` xanh, gồm test bounds / zoom và test đọc / ghi chéo `shell-appearance.json` với fixture do Tauri ghi.<br>**Cổng kiểm (G3):** E2E mở, ẩn, đổi theme xanh; checklist QA DPI 6 dòng đạt | WP-05.3 | M |
| 05.5 | P3 | win | `WinUi` + `WinEffects` | `apps/win/src/host/*` | job channel T5, confirm (Kit / TaskDialog), pick / save (IFileDialog), clipboard (arboard), open url / path / reveal, emit nhận lô đã gom ở `HostCore::emit`; `WinEffects` cài trait `UiEffects` (focus, reveal pane, mở dialog native); `confirm_quit` async trên host-rt (mục 3.5) | `host_core::testing` + gọi từ thread nền; debug assert khi gọi từ UI thread; test `WorkspaceService` với `UiEffects` giả và thật cho cùng kết quả | **Agent tự kiểm:** `cargo test --locked -j 4` trong `apps/win` xanh, gồm bộ headless SPEC-01 (WP-01.13) chạy với `WinUi` thật.<br>**Cổng kiểm (G3):** confirm, pick / save, clipboard, mở url / reveal chạy trong app thật (E2E smoke G3) | WP-05.3, WP-01.2 đến WP-01.4, WP-01.13 | M |
| 05.6 | P3 | win | Tray | `apps/win/src/os/{tray,tray_menu}.rs` | mục 4.1, theo kết quả REPORT của WP-05.1 (`tray-icon` hoặc tray Win32) | test thuần `TrayModel` → mục menu; E2E đọc model tray | **Agent tự kiểm:** `cargo test --locked -j 4` xanh (test `TrayModel`: menu động, icon 4 trạng thái, gate 1 s, chữ từ catalog).<br>**Cổng kiểm (G3):** E2E đọc model tray xanh; QA tay: menu mở bằng click phải, bấm được | WP-05.1, WP-05.5 | M |
| 05.7 | P3 | win | Toast, AUMID, badge, flash | `apps/win/src/os/{toast,aumid,badge,flash}.rs` | worker toast từ `host-core`, đăng ký AUMID, `ITaskbarList3`, `FlashWindowEx` theo bảng ánh xạ mục 4.2, 4.3; ô nhập reply + nút Send qua COM activator (`INotificationActivationCallback`, CLSID theo kênh), gửi qua `WorkspaceService` như nút Send Inbox (C6, ngoại lệ #10) | test XML giữ nguyên (`toast.rs:298-313`) + XML có `input` / `Send`; `reply_refused_when_pane_gone`, `reply_empty_ignored`, `reply_text_never_logged`; test `#[ignore]` toast thật như `toast.rs:327-339`; E2E `toast.activate` có `input` | **Agent tự kiểm:** `cargo test --locked -j 4` xanh (test XML toast khớp bản Tauri, test reply).<br>**Cổng kiểm (G3):** S4 mục 3 đến 6 và 9 đạt trên app; `cargo test -- --ignored` toast thật chạy trên máy Windows | WP-05.1, WP-05.5, WP-01.10 | M |
| 05.8 | P3 | win | Deep link, autostart, power, drop | `apps/win/src/os/{deeplink,autostart,power}.rs`, `apps/win/src/app/root.rs` | 1. Deep link `agent-monitor://` qua `core-instance` (mục 4.5). 2. Autostart qua `host-core::autostart` (mục 4.6). 3. Sleep / wake: chỉ log, không tự gắn lại / resync (C7, mục 4.7). 4. Kéo thả file (`FileDropEvent`, mục 4.8) | test thuần Run value, StartupApproved, parse link; E2E link `open` / `focus` / `menu` / `snooze`; thả file giả qua bridge | **Agent tự kiểm:** `cargo test --locked -j 4` xanh (Run value, StartupApproved, parse link).<br>**Cổng kiểm (G3):** E2E 4 loại link và thả file giả xanh; QA tay sleep 2 phút rồi wake: app không crash, hành vi giống bản Tauri (C7) | WP-05.3, WP-05.5 | M |
| 05.9 | P3 | win | Root, router, `WebSlot`, cửa sổ Settings | `apps/win/src/app/{root,router,route_table,web_slot}.rs`, `apps/win/src/window/settings.rs` | mục 5.1; P3 1 instance Vue `embed=app`; P4 `embed=app&chrome=none` (Y3); `WebSlot` dùng `WebHost` của WP-07.2 | `#[gpui::test]` chuyển route; E2E smoke qua fallback; chạy lại bộ CDP cũ trên webview embed (build `e2e` bật `--remote-debugging-port`), chấm **theo tập** (R2B-08): mọi script `pass` ở mốc 4.1 và có `applies_embed=yes` trong CSV của WP-09.0 phải pass, không bù bằng đếm (X13) | **Agent tự kiểm:** `cargo test --locked -j 4` xanh, gồm `#[gpui::test]` chuyển route.<br>**Cổng kiểm (G3):** E2E smoke qua fallback xanh; bộ CDP cũ chấm theo tập đạt; app native đủ tính năng qua webview embed | WP-05.4, WP-07.2, WP-07.4, WP-07.5, WP-09.0 | L |
| 05.10 | P3 | win | `VmModel` + nhận frame | `apps/win/src/vm/*` | mục 5.3; pump ở `host-core`, app chỉ nhận `Frame` | `#[gpui::test]` với `FrameSink` giả: 2 000 frame/s gộp đúng, row notify đúng id, UI không chờ khoá; `Changes` rỗng không notify; ẩn thì 1 000 ms | **Agent tự kiểm:** `cargo test --locked -j 4` xanh, gồm 4 case `#[gpui::test]` ở cột test.<br>**Cổng kiểm (G3):** Monitor qua fallback cập nhật đúng khi chạy `demo-fixture` 5 session | WP-05.3, WP-02.7 | M |
| 05.11 | P3 | win | Keymap, focus, a11y nền | `apps/win/src/app/{actions,keymap,focus}.rs` (role + nhãn của Kit do WP-04.8, WP-04.12) | mục 5.2, 6; sinh `KeyBinding` từ registry WP-04.11 | test sinh `KeyBinding` từ registry; test cây a11y của khung app; QA Narrator 20 control | **Agent tự kiểm:** `cargo test --locked -j 4` xanh (sinh `KeyBinding`, cây a11y khung app).<br>**Cổng kiểm (G3):** checklist 6.3 đạt trên khung P3; QA Narrator 20 control | WP-05.9, WP-04.8, WP-04.11 | M |
| 05.12 | P3 | win | (thuộc SPEC-09 WP-09.4) | xem WP-09.4 | **Xem SPEC-09 WP-09.4** (chủ WP, Y11, R2A-11); mục 7 của spec này là phần cài Windows WP-09.4 làm theo | xem WP-09.4 | xem WP-09.4 | xem WP-09.4 | - |
| 05.13 | P3 | win | (thuộc SPEC-10 WP-10.5, WP-10.6) | xem WP-10.5, WP-10.6 | **Xem SPEC-10 WP-10.5, 10.6** (chủ WP); mục 8 của spec này là phần Windows khớp hợp đồng SPEC-10 | xem WP-10.5, WP-10.6 | xem WP-10.5, WP-10.6 | xem WP-10.5, WP-10.6 | - |
| 05.14 | P3 | win | (thuộc SPEC-09 WP-09.8b) | xem WP-09.8b | **Xem SPEC-09 WP-09.8b** (chủ WP, Z3); đo trên khung P3 theo SPEC-09 mục 6.1 | xem WP-09.8b | xem WP-09.8b | xem WP-09.8b | - |
| 05.U<n> | P4 đến P12 | win | Nâng pin GPUI | `apps/win/Cargo.toml`, `Cargo.lock`, `GPUI_PIN.md` | mục 2.2 bước 1 đến 6 | checklist mục 2.2 bước 4 | **Agent tự kiểm:** `cargo test --locked -j 4` + `#[gpui::test]` của `apps/win` xanh; `GPUI_PIN.md` ghi pin mới.<br>**Cổng kiểm:** smoke E2E, ảnh chuẩn L4, S3 / S4 rút gọn, RAM / CPU ẩn 30 phút không xấu đi quá 10% so với bản trước | G3 | S đến M |

Thứ tự: 05.0 → 05.1 song song WP-03.S1, WP-03.S3, WP-07.0 → G0 → 05.3 → {05.4, 05.5} → {05.6, 05.7, 05.8, 05.10} (max 3 gói song song) → 05.9 (cần WP-07.2, 07.4, 07.5) → 05.11, song song WP-09.4 (adapter E2E) → WP-10.5, 10.6 (đóng gói) → WP-09.8b (đo lần đầu) → G3. Renderer terminal Windows là WP-03.10W-a, 03.10W-b (SPEC-03), làm ở P5 trên khung này.

## 11. Rủi ro

| # | Rủi ro | Mức | Cách giảm |
|---|---|---|---|
| R1 | IME Windows của GPUI lỗi với Unikey / EVKey hoặc IME có candidate | Cao | S3 sớm; vá vendor mục 2.3; PR upstream |
| R2 | Snapshot `gpui-pre` đổi API hằng tuần, gpui-component pre-1.0 | Cao | pin chính xác `=`; nâng theo gói riêng mục 2.2; không dùng API "unstable" ngoài cần thiết |
| R3 | `tray-icon` không nhận message trong vòng lặp GPUI | TB | S4 mục 1; đường lùi tray Win32 tự viết, cùng API module |
| R4 | Title bar theo theme bị GPUI ghi đè khi OS đổi appearance | Thấp | gọi lại trong `observe_window_appearance`; test E2E đổi theme OS |
| R5 | cargo-packager / updater ít bảo trì (bản cuối 11/2025, 07/2025) | TB | template NSIS của ta giữ phần lớn logic; đường lùi: giữ updater tự viết hiện có (`update_host.rs` + `update/github.rs`) và chỉ thêm kiểm chữ ký; Velopack là phương án thứ 3 (R0 mục 7) |
| R6 | Preview và bản chính tranh scheme `agent-monitor`, Run key, shortcut | TB | mục 4.4 đến 4.6; `core-instance` chung; ghi chú phát hành; SPEC-10 |
| R6a | Tauri 4.0 / 4.1 mở song song với native, 2 tiến trình ghi `ccm/` | Cao | lớp tương thích mutex plugin (mục 4.4); ma trận chéo trên VM |
| R7 | A11y GPUI non, Narrator đọc thiếu | TB | C11 chỉ yêu cầu cơ bản; Kit gắn role / nhãn có test; ghi giới hạn đã biết cho chủ nhân |
| R8 | Phím theo mã vật lý không có trong `Keystroke` | TB | đọc scan code qua subclass HWND; xin upstream |
| R9 | Không ký code (C17): SmartScreen cảnh báo, AV xoá `orrery-core.exe` | TB | Chủ nhân chốt không ký; hướng dẫn "More info > Run anyway" trong README + release notes (mục 8.1); updater vẫn kiểm chữ ký cargo-packager-updater; AV xoá thì hướng dẫn thêm ngoại lệ thư mục cài, ghi trong bug report |
| R10 | Xung đột bản crate `windows` giữa GPUI, wry, tray-icon (nhiều bản trong 1 binary làm tăng cỡ) | Thấp | `cargo tree -d` ở 05.0 / S5; chấp nhận 2 bản nếu không xung đột type |
| R11 | Crash UI làm mất PTY, serve, remote, MCP, bot Telegram (cùng process; `orrery-core` thoát khi stdin EOF) | Cao | chế độ giữ session `CCM_PTY_GRACE` + gắn lại (mục 4.7a, X1, spike S8 WP-01.S8); panic hook ghi log + flush prefs; lần mở sau gợi ý gửi bug report |

## 12. Câu hỏi mở

| # | Câu hỏi | Đề xuất |
|---|---|---|
| Q1 | Chấp nhận pin "cặp gpui-kit 0.13.0 + `gpui-pre =0.3.16`" thay vì git rev Zed (V1-1)? | Đã chốt C8: pin cặp này; vẫn ghi commit Zed tương ứng trong `GPUI_PIN.md`; mirror vendor |
| Q2 | Thêm reattach / resync chủ động sau wake (mục 4.7)? | Đã chốt C7: không; giữ hành vi bản Tauri |
| Q3 | Preview dùng AUMID `dev.ccm.monitor.preview` và identifier installer riêng, nhưng data dir chung? | Đã chốt theo SPEC-10 mục 2.1 (C14) |
| Q9 | `CCM_PTY_GRACE` giữ session bao lâu sau crash app? **[chờ chủ nhân: C10/C22 mâu thuẫn, đã hỏi]** (X1) | C10 chọn "không giữ", C22 chọn "coi như crash, giữ terminal"; spec giữ nguyên phần giữ session (10 phút) tới khi chủ nhân chốt |
| Q10 | Ngưỡng RAM số A (process app gồm host)? | Đã chốt C11: A (host + UI) ≤ 350 MB; A1 theo SPEC-09 mục 6.1 |
| Q11 | Buộc thoát có chủ ý (End task, tắt máy) có giữ terminal như crash? **[chờ chủ nhân: C10/C22 mâu thuẫn, đã hỏi]** | C22: coi như crash, giữ session (mục 4.7a); chờ chốt cùng C10 |
| Q12 | Preview crash rồi mở bản chính trong thời gian giữ session: gắn chéo? | Đã chốt C23: không gắn chéo; bản mở sau đóng hết terminal cũ, khôi phục bằng `--resume` (mục 4.7a) |
| Q4 | Toast có ô nhập reply bằng chữ? | Đã chốt C6: có, toast WinRT có ô nhập + nút Send qua COM activator (mục 4.2), ngoại lệ #10 |
| Q5 | Ký code Windows? Ai giữ khoá updater? | Đã chốt C17: không ký Authenticode, bỏ Azure Trusted Signing; khoá updater cargo-packager-updater lưu GitHub secret + bản offline |
| Q6 | Lưu bounds riêng cho cửa sổ compact? | Có, nếu bản Tauri chưa có thì là tính năng mới nhỏ |
| Q7 | Windows tối thiểu: 10 1903 (cần cho Windows.Graphics.Capture) hay 10 bản cũ hơn? | 10 1903+; chỉ ảnh hưởng E2E bridge, không ảnh hưởng app |
| Q8 | Giữ `orrery-bridge.exe` trong gói native? | Giữ (đang đóng ở `dist-tauri.mjs:131`); chưa kiểm vai trò ở native, xác nhận ở SPEC-10 |

## 13. Nguồn ngoài (tra 09/12/2026)

- Zed repo (github.com/zed-industries/zed), nhánh main: `crates/gpui/Cargo.toml` (license Apache-2.0, dep `accesskit`), `crates/terminal_view/Cargo.toml` (GPL-3.0-or-later), `crates/gpui_windows/{Cargo.toml, src/window.rs, src/events.rs, src/clipboard.rs, src/system_notifications.rs, src/platform.rs, src/util.rs}`, `crates/gpui/src/{app.rs, window.rs, elements/div.rs}`. Release mới nhất Zed v1.31.0 (02/12/2026).
- Commit Zed `af6385a` "Fix Windows IME composition string being displayed incorrectly (#46545)" (11/01/2026), mirror git.secluded.site.
- gpui-kit / gpui-component (github.com/longbridge/gpui-component, đổi tên gpui-kit): `Cargo.toml` gốc (pin `gpui-pre =0.3.16`), release v0.13.0 (07/12/2026), `LICENSE-APACHE`, thư mục `crates/component/src` (có `dock`, `tab`, `table`, `tree.rs`, `input`, `theme`, `notification.rs`, `live_region.rs`, `chart`, `diff`, `text`, `title_bar.rs`, `native_menu`); crate `gpui-webview`.
- crates.io API: `gpui-pre` 0.3.16 ("snapshot of zed@344bcda"), `tray-icon` 0.28.0, `muda` 0.22.2, `wry` 0.58.2, `accesskit_windows` 0.35.3, `cargo-packager` 0.11.8, `cargo-packager-updater` 0.2.3, `auto-launch` 0.6.1, `notify-rust` 4.19.0, `tauri-winrt-notification` 0.8.1.
- docs.rs `tray-icon` (luật vòng lặp Win32, re-export muda), `rgpui-windows` `src/tray.rs`, `fc-gpui` (tham khảo tray trong fork GPUI).
- docs.rs `cargo-packager` `config::{Config, NsisConfig, WindowsConfig}`; README `cargo-packager-updater` (endpoints, pubkey, JSON `platforms`, `format: nsis`, `install_mode` Passive / BasicUi / Quiet); docs.crabnebula.dev/packager/updater.
- Source cache cargo: `tauri-plugin-single-instance-2.5.5/src/platform_impl/windows.rs`, `tauri-plugin-autostart-2.7.0/src/lib.rs`, `auto-launch-0.6.0/src/windows.rs`.

## Lịch sử sửa

| Vòng | Ngày | Đã áp |
|---|---|---|
| R1 | 09/12/2026 | X1 (mục 4.7a, R11), X2 (mục 1.1, 1.3, 5.4), X4 (mục 1.2, 1.3, `WinEffects`), X5, X6 (mục 5.1), X7 (mục 9.5, Q10), X9 (mục 5.1, 9.4), X10 (mục 4.4, R6a), X13 (WP-05.9), X15 (mục 3.5, 4.7a), X16 (mục 7.1), X21 (mục 0, Q1), X26 (mục 7.3, 9.1); R1A-10, R1A-11, R1A-15, R1A-16, R1A-19, R1A-25, R1A-26, R1A-27, R1A-29, R1A-32, R1A-33, R1A-35; R1B-03, R1B-06, R1B-10, R1B-11, R1B-15, R1B-16, R1B-17, R1B-18, R1B-20, R1B-21, R1B-22, R1B-24, R1B-26, R1B-30. Thống nhất với SPEC-10: tên exe `Orrery.exe`, `Packager.toml` + `ORRERY_CHANNEL`, `dist-native.mjs`, 1 value autostart "Orrery", feed `feed-stable` / `feed-preview` |
| R2 | 09/12/2026 | Y2 (mục 4.7a: `pty-session.json` do `orrery-core` ghi, `instance.json` của `core-instance`, thứ tự mở), Y3 + Y4 (mục 5.1, WP-05.9: P4 `embed=app&chrome=none`, workspace luôn mount, `embed=root` từ P5), Y7 (mục 1.3: `attach` theo chữ ký SPEC-00 mục 5.2, không truyền `WorkspaceHost`; `URGENT_EVENTS` ở `ui-base`), Y9 (mục 9.5 soak 2 lượt QA / release), Y11 (mục 1.2 quy ước đường dẫn Windows duy nhất; mục 4.4 lọc đối số `WM_COPYDATA`; WP-05.12, 05.13, 05.14 thành tham chiếu WP-09.4, 10.5 + 10.6, 09.8), Y12 (mục 4.7a panic hook `try_lock` 200 ms); R2A-03, R2A-09, R2A-11, R2A-16, R2A-17 (mục 9.5 bỏ bảng chia riêng, trỏ SPEC-09 6.6; host nhàn đo P0 trên 4.1.x, đo lại G1), R2A-22, R2A-26 (mục 7.1 build QA `--profile qa --features e2e`); R2B-02, R2B-05, R2B-08 (WP-05.9 chấm theo tập), R2B-13 (ma trận G3 không có 5.0). Câu [chờ chủ nhân] trỏ id r3 (`gpui`, `sleep`, `grace`, `ram`, `forceQuit`, `crossAttach`, `winsign`, `osinput`) |
| R3 | 09/12/2026 | Z1 (S8 trỏ WP-01.S8: mục 4.7a, R11, WP-05.3), Z2 (mọi WP tách xong khi Agent tự kiểm / Cổng kiểm, câu `agentBuild`), Z3 (WP-05.2 thành hàng trỏ: S1 chủ SPEC-03 WP-03.S1, S5 chủ SPEC-07 WP-07.0; mục 9.1 là phần riêng Windows WP-03.S1 chạy thêm trong `s1-term-win`, mục 9.4 phần Windows của WP-07.0; WP-05.14 trỏ WP-09.8b), Z4 (bảng WP đủ cột chuẩn `id, phase, máy, tên, file chạm, bước, test, xong khi, phụ thuộc, size`; đường dẫn đầy đủ `apps/win/...`), Z5 / X21 (bỏ "rev pin", thay cặp pin WP-05.0), Z6 (03.10W thành WP-03.10W-a, 03.10W-b ở mục 1.2 và thứ tự), Z9 (05.1: test `qa-do.mjs` + REPORT `s4-tray-win`; 05.2 bỏ trùng chủ; 05.3 phụ thuộc WP-01.13, 01.17, 10.1), R3-08 (ô phụ thuộc chỉ còn id WP: 05.9, 05.11), R3-10 (tên thư mục spike); mục 1.2 thêm `app/web/`, `app/overlay/` cho WebHost Windows (SPEC-07 theo cây này) |
| Đồng bộ cuối | 09/12/2026 | Tham chiếu WP-01.14 (code) / WP-01.18 (bật thực thi) cho `WorkspaceService`; WP-05.14 trỏ WP-09.8b |
| Áp trả lời R3, 09/12/2026 | 09/12/2026 | ANSWERS-R3 C6 (mục 0.4, 4.2 ô nhập reply + nút Send qua COM activator, đường `WorkspaceService` như Send Inbox, ngoại lệ #10; mục 8.1 `ToastActivatorCLSID`; S4 kịch bản 9; WP-05.1, WP-05.7; Q4), C7 (mục 4.7 bỏ reattach / resync sau wake; S4 kịch bản 8; WP-05.8; Q2), C8 (mục 0.1, Q1), C11 (đầu file, Q10), C13 (mục 8.2, CI: dừng Preview sau G5), C14 (Q3), C17 (mục 0.5, 8.1 `sign_command` + hướng dẫn SmartScreen, 8.3, R9, Q5: bỏ Azure Trusted Signing, giữ khoá cargo-packager-updater), C20 (mục 7.1 `--os-input` chạy đêm), C23 (mục 4.7a không gắn chéo kênh, đóng terminal cũ + `--resume`; Q12), C31 (mục 10 agent tự build debug / QA + E2E nhóm WP); C10 / C22 mâu thuẫn: giữ phần giữ session, nhãn `[chờ chủ nhân: C10/C22 mâu thuẫn, đã hỏi]` (mục 4.7a, Q9, Q11) |
