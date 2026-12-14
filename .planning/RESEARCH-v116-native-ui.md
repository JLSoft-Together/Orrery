# RESEARCH v116: UI native thay WebView (07/12/2026)

Chỉ đọc + đo, không sửa code. Nối tiếp `.planning/BACKLOG-native-ui.md`.

Kết luận trước: **chọn A (giữ webview, tối ưu)**, làm theo 3 bước đo được. B chỉ cân nhắc sau khi A xong mà số vẫn cao. C không làm.

## 1. rustyfiles (github.com/gelenmedya/rustyfiles, bản 1.1.4)

Clone nông chỉ để đọc, không build.

| Mục | Kết quả |
|---|---|
| UI framework (Windows) | **GPUI** (framework của editor Zed) qua fork riêng `gelenmedya/gpui-pre-windows` (patch trong `Cargo.toml`, rev cố định) + kit component `gpui-kit =0.9.0` (Input, menu, scroll...) |
| UI macOS | **Không dùng GPUI**: app Swift riêng (`macos/`, khoảng 23k dòng Swift, AppKit + Liquid Glass) gọi chung core Rust qua `crates/rf-mac`. Tức là 2 bộ UI cho 2 nền tảng |
| Kiến trúc render | GPUI: retained entity/view + mỗi frame dựng lại cây element (gần immediate), vẽ bằng GPU (DirectX 11 trên Windows). Fork thêm **renderer lai GPU/CPU** (`gpui_windows::hybrid::RendererMode` Auto/Gpu/Cpu, `crates/rf-app/src/settings.rs:670`): card bận thì chuyển sang software device |
| List lớn | `uniform_list` (ảo hoá, chỉ dựng hàng đang thấy), vd `folder_view.rs:7251`, `:7242` (grid). README: 100.000 file mở 105 ms, RAM 52 MB, frame UI thread 2,1 đến 16,8 ms |
| Ảnh | element `img` / `RenderImage` của GPUI (212 chỗ), decode trên executor nền, có decoder riêng (`rustdecoder`, `rf-jxl`) |
| Text | text system của GPUI (DirectWrite trên Windows), shaping + cache glyph trên GPU atlas |
| Theme | struct `Settings.theme: ThemePref`, Mica / Acrylic / Solid, icon theme (`icon_theme.rs`); không có hệ token kiểu CSS |
| Input / IME | ô nhập dùng `gpui_kit::component::input::InputState` (`command_palette.rs:8`), IME đi qua input handler của GPUI (Zed có hỗ trợ IME trên Windows). Không tìm thấy test IME tiếng Việt riêng: Telex/VNI phải tự thử |
| Accessibility | **Không có**: không thấy AccessKit / UIA trong `rf-app`; chỉ đọc setting "Animation effects" của Windows. GPUI chưa có cây accessibility cho screen reader |
| i18n | macro `t!("...")` khoá tiếng Thổ, bản Anh trong `i18n_en.rs`, json locale |
| Quy mô | `rf-app` (UI GPUI) 148.742 dòng Rust; `rf-win` 141.258; `rf-core` 21.187; Swift 23.178. `folder_view.rs` một file 497 KB |
| Nguyên tắc | "Nothing waits on the interface thread": disk / shell / network chạy executor nền |

**Điểm đáng học**
- Đo và công bố số (ms mở thư mục, MB RAM, ms/frame, `GPUI_FRAME_LOG=frames.tsv`). Orrery nên có bảng số tương tự trước khi chọn hướng.
- Renderer lai: process nhỏ (dock 3 cửa sổ) luôn ép GPU vì software device tốn vài giây CPU.
- Chế độ "chạy nền" (process giữ sẵn) để mở cửa sổ 100 ms.
- List ảo hoá cho mọi danh sách dài.

**Giới hạn khi áp cho Orrery**
- GPUI chỉ ổn trên 1 nền tảng ở dự án này; macOS họ viết lại bằng Swift. Orrery cần Windows + macOS cùng lúc: dùng GPUI = 2 UI hoặc dựa vào GPUI macOS (Zed dùng Metal, ổn) nhưng fork Windows của họ là bản riêng, API chưa ổn định, không có semver.
- Không có terminal widget, browser, editor code, markdown, diff sẵn. Zed có terminal (alacritty_terminal) và editor nhưng là crate nội bộ, kéo theo cả workspace Zed.
- Không có accessibility, i18n phải tự dựng, theme không có token tương đương `--ccm-*`.

## 2. Đo Orrery hiện tại

**Lần này: không đo được.** Lúc 07/12 không có process Orrery / Agent Monitor / orrery-core nào chạy; 6 process `msedgewebview2` đang có là của `SearchHost.exe` (Windows Search), không phải Orrery.

Số cũ có sẵn (BACKLOG-native-ui.md, bản 4.0.11 chạy 6,5 giờ, `--hidden`):

| Phần | RAM private | CPU đã dùng |
|---|---|---|
| WebView2 (7 process) | 725 MB | 8.859 giây (trung bình khoảng 38% 1 nhân) |
| Orrery.exe (Rust shell) | 109 MB | 312 giây |
| orrery-core x2 | 568 MB | 45 giây |

Ghi chú: 38% 1 nhân trong khi app ẩn ở tray là bất thường, đúng với nghi vấn ở mục 2.1 dưới (cờ chống throttling + animation vô hạn).

### 2.1 Nguồn tốn CPU / RAM khi chạy lâu (xếp theo ước tính tác động)

1. **Cờ tắt throttling của WebView khi bật Remote**: `apps/shell/src/remote/awake.rs:7-8` `--disable-background-timer-throttling --disable-renderer-backgrounding --disable-backgrounding-occluded-windows`, gắn vào cửa sổ chính (`apps/shell/src/window.rs:122-123`) và mọi browser pane (`apps/shell/src/guest.rs:129-132`). Khi remote on, Chromium không còn hạ ưu tiên, không giảm timer, không dừng vẽ khi cửa sổ bị che / ẩn. Mọi nguồn dưới đây chạy full tốc độ 24/7.
2. **Animation sao Galaxy vô hạn, mặc định bật**: `apps/web/src/core/stores/settings.ts:121` mặc định `starsFx = 'twinkle'`; `apps/web/src/style.css:428-431` (`:root::after` twinkle 3,4s full cửa sổ), `:797-806` (`.ccm-panel::before` và `.ccm-sky-well::before` twinkle, `background-attachment: fixed`), `:439-444` + `:773` (meteors). Mỗi panel một layer animate opacity cộng nền fixed: compositor + raster chạy liên tục 60 fps dù không có gì đổi. Chỉ tắt khi Reduce Motion hoặc chọn Off.
3. **Mọi pane của mọi tab luôn mounted**: `apps/web/src/features/workspace/components/WorkspaceView.vue:2110-2133` dùng `v-show` cho `TermPane` và viewer pane. Mỗi terminal giữ 1 xterm `scrollback: 3000` (`features/workspace/lib/termBuffer.ts:1`, `TermPane.vue:1323`, `DropTerminal.vue:201`) và vẫn parse output PTY khi tab ẩn. WebGL đã có pool chỉ cho pane đang hiện (`TermPane.vue:855-866`), phần này ổn.
4. Spinner / shimmer vô hạn: `style.css:951` (`.ccm-spin` 2,4s), `:1273` shimmer, `:2026-2031` boot, `features/next/components/rail/RailRowItem.vue:156`, `features/workspace/components/SubagentOrbit.vue:123` (orbit 14s quay liên tục khi có subagent), `features/run/components/LayoutPreview.vue:941-951`. Chạy khi phần tử còn trong DOM, kể cả nằm trong pane `v-show` ẩn? Không: `display:none` dừng animation; nhưng pane hiện + window bị che thì vẫn chạy khi có cờ ở mục 1.
5. Browser pane là child webview riêng (`apps/shell/src/guest.rs`): mỗi site 1 renderer process thêm 50 đến 150 MB.

**Đã ổn, không phải nguồn chính**
- Timer: 11 `setInterval` ngoài test; đồng hồ 1s dừng khi `visibilityState === 'hidden'` (`core/lib/format.ts:12-21`); `useActiveInterval` (`core/composables/usePageActive.ts:29-60`) cũng dừng khi ẩn. Lưu ý: `visibilityState` chỉ thành `hidden` khi WebView2 được set không hiện; cửa sổ bị che (không minimize) vẫn là `visible`.
- `requestAnimationFrame`: 43 chỗ, các vòng lặp đều có điểm dừng (`useCountUp.ts:21`, `map/components/TreeEdge.vue:72`, `PeerEdge.vue:95`).
- Store: `activity` có max 1000 + 500 tool (`core/stores/activity.ts:5-6`); `toolSpans` prune 2 giờ (`core/stores/toolSpans.ts:6-7`); các store khác hoặc có max hoặc nhỏ.
- Listener: 233 `addEventListener` / 217 `removeEventListener`, lệch 16, phần lớn là listener toàn cục bind 1 lần (vd `usePageActive.ts:16`). Cần kiểm heap snapshot mới kết luận leak.

## 3. Phương án

Quy mô UI hiện tại: 381 file `.vue` (68.658 dòng) + 713 file `.ts` (75.493 dòng) trong `apps/web/src`. Phone (`apps/pwa`) là app Vue riêng, chỉ dùng chung `@ccm/shared` và `@ccm/mist-tokens`, không dùng trực tiếp `apps/web`.

### A. Giữ webview, tối ưu

| Việc | Lợi ước tính | Công sức |
|---|---|---|
| Bỏ 3 cờ chống throttling, thay bằng giữ kết nối remote phía Rust (core / shell đã giữ socket, webview không cần thức) | CPU nền giảm mạnh khi ẩn / bị che (ước 20 đến 35% 1 nhân về dưới 3%) | 2 đến 3 ngày, cần kiểm luồng remote nào đang dựa vào JS chạy nền |
| Twinkle: mặc định `off` hoặc chỉ animate 1 layer root, bỏ `background-attachment: fixed` trên panel, dừng khi `document.hidden` hoặc khi cửa sổ không focus lâu | CPU GPU process khi mở cửa sổ (ước 5 đến 15% 1 nhân) | 1 ngày |
| Pane ở tab ẩn: tạm dừng ghi xterm (đệm output, ghi khi hiện lại), giảm scrollback pane ẩn | RAM vài chục MB với 10+ terminal, CPU khi agent in nhiều | 3 đến 5 ngày |
| Shell gọi `ICoreWebView2Controller.IsVisible = false` khi ẩn tray (Tauri `hide()` + kiểm lại), `ICoreWebView2_3.TrySuspend` cho browser pane ẩn, `MemoryUsageTargetLevel = Low` khi ẩn | RAM renderer giảm 100 đến 300 MB khi ẩn, không huỷ webview | 3 đến 4 ngày (wry chưa expose: gọi COM qua `with_webview`) |
| Gom browser pane: đóng child webview khi pane ẩn quá N phút, lưu URL + scroll | 50 đến 150 MB mỗi pane | 2 ngày |

Tổng: **2 đến 3 tuần**. Rủi ro thấp: không mất tính năng nào (xterm, browser, editor, i18n, theme, IME tiếng Việt, phone remote giữ nguyên). Làm từng phần được, mỗi việc đo riêng.
Ràng buộc: chủ nhân đã chốt **không huỷ WebView khi ẩn tray** (02/12/2026); các việc trên chỉ giảm tải, không huỷ.

### B. Lai: phần luôn hiện làm native Rust, phần còn lại webview mở khi cần

- Làm native: tray menu (đã native), cửa sổ tray mini / board nhỏ (danh sách session + trạng thái + quota), toast. Framework: GPUI (như rustyfiles) hoặc egui / Slint nhẹ hơn cho vài cửa sổ nhỏ.
- Lợi: chỉ có ích nếu webview chính được **đóng** khi ẩn; chủ nhân đã chốt không huỷ. Giữ webview sống thì native mini chỉ cộng thêm RAM (GPUI 30 đến 50 MB).
- Công sức: **6 đến 10 tuần** (framework mới, theme token phải chép sang Rust, i18n en/vi bản thứ 2, IME tiếng Việt kiểm riêng, accessibility mất với GPUI, 2 nền tảng: rustyfiles phải viết Swift riêng cho Mac).
- Rủi ro: 2 bộ UI lệch nhau, mỗi thay đổi trạng thái phải sửa 2 chỗ. Làm từng phần được (1 cửa sổ trước).

### C. Viết lại toàn bộ UI native

- Lợi tối đa: RAM UI từ khoảng 725 MB về 80 đến 200 MB (tham chiếu rustyfiles 32 đến 103 MB, Zed 200 đến 400 MB với terminal + editor).
- Công sức: 144k dòng Vue/TS, ước **9 đến 15 tháng** 1 người; rustyfiles có 149k dòng Rust chỉ riêng UI Windows.
- Rủi ro cao: phải dựng lại terminal (alacritty_terminal), editor + diff + markdown, browser pane vẫn phải là webview, i18n, theme Galaxy / Mist, accessibility (GPUI chưa có), IME tiếng Việt, 2 nền tảng. Không làm từng phần được nếu mục tiêu là bỏ webview (browser pane vẫn cần).
- Không đề xuất.

## 4. Đề xuất: A, 3 bước đầu

**Cách đo chung (trước / sau mỗi bước):** script PowerShell lấy mẫu 2 lần cách 30 giây các process `Orrery`, `orrery-core`, và `msedgewebview2` có cha là Orrery (lọc theo `ParentProcessId` qua `Win32_Process`, không lẫn của SearchHost), ghi Working Set, Private, delta CPU giây / 30 giây. 3 trạng thái: (1) cửa sổ hiện, idle; (2) cửa sổ bị che; (3) ẩn tray. Cấu hình cố định: 4 tab, 8 terminal, 1 browser pane, remote on, theme Galaxy. Chạy bản riêng (`CCM_DATA_DIR` + port riêng). Ghi bảng vào `.planning/`.

1. **Đo nền + thử tắt cờ awake**: đo 3 trạng thái với remote on / off (không sửa code, chỉ bật tắt remote trong Settings rồi restart). Chênh CPU giữa on và off chính là giá của `awake.rs`. Nếu lớn: thiết kế lại để remote không cần JS chạy nền.
2. **Twinkle**: đo trạng thái (1) với `starsFx` = twinkle / off (đổi trong Settings, không sửa code). Chênh lớn thì đổi mặc định sang off hoặc 1 layer root, bỏ `background-attachment: fixed` trên `.ccm-panel::before`.
3. **WebView2 khi ẩn**: kiểm `document.visibilityState` khi ẩn tray (DevTools hoặc log); nếu vẫn `visible` thì shell set `IsVisible=false` + `MemoryUsageTargetLevel=Low` khi ẩn, `TrySuspend` browser pane ẩn. Đo lại trạng thái (3): mục tiêu CPU dưới 1% 1 nhân, RAM WebView2 giảm ít nhất 30%.

Sau 3 bước nếu WebView2 vẫn trên 500 MB private khi ẩn tray: xem lại B, bắt đầu bằng 1 cửa sổ mini native và đề xuất lại với chủ nhân việc đóng webview chính.
