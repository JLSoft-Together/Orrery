# PLAN: Orrery đổi engine UI sang native (GPUI Windows, SwiftUI macOS)

Bản 4 (sau review R3, sẵn sàng thực thi), 09/12/2026. Quyết định: `DECISIONS.md`. Chốt vòng sửa R1: `reviews/RESOLUTIONS-R1.md` (X1 đến X26); vòng sửa R2: `reviews/RESOLUTIONS-R2.md` (Y1 đến Y18); vòng sửa R3: `reviews/RESOLUTIONS-R3.md` (Z1 đến Z10). Số liệu khảo sát: `research/R0-digest.md`. Spec chi tiết: `SPEC-*.md` cùng thư mục. Danh sách WP máy đọc: `WP-INDEX.md` + `wp.json` (sinh bởi `node scripts/wp-index.mjs`, không sửa tay). Cách chạy WP, máy, quy trình agent: `EXECUTION.md`. Chủ nhân đã trả lời 34 câu vòng 3: `reviews/ANSWERS-R3.md` (C1 đến C34, chuẩn bắt buộc); chỉ còn C10 / C22 chờ chốt (mục 11).

## 1. Mục tiêu và tiêu chí xong

Thay toàn bộ UI Vue + WebView (Tauri 2) bằng UI native: **GPUI trên Windows**, **SwiftUI trên macOS 15+**. Mọi logic nghiệp vụ nằm trong Rust dùng chung; 2 app chỉ vẽ UI và gắn OS.

Xong khi đủ cả 5:
1. Mọi tính năng của bản 4.1.x có trên native (trừ Office 3D, Agent Map / Quỹ đạo, giao diện classic), đủ `en` + `vi`, đủ theme theo C3: 22 theme chọn được + 4 alias (R3 C1); 15 theme cũ áp cả màu và hình dáng (bo góc, mật độ, khoảng cách, viền) lên khung next (R3 C2, SPEC-04).
2. Webview lâu dài chỉ còn **Browser pane**, chỉ tạo khi user mở. Layout / Drawable / Flutter preview và Disk treemap / sunburst port native (R3 C3, C9: "làm native hết"). Webview fallback của strangler giữ tạm tới P12 (V1-2).
3. Ngưỡng hiệu năng (C15) trên máy chủ nhân, chạy 8 giờ, 6 pane terminal, cửa sổ ẩn. **Một định nghĩa duy nhất ở SPEC-09 mục 6.1** (X7): số chấm cổng là private bytes của **process app (host Rust + UI)** (số A); webview do app tạo đo và báo riêng khi đang mở, không cộng vào A; **không** tính `orrery-core` và CLI agent. Ngưỡng chốt (R3 C11): A ≤ 350 MB, phần UI (A1, A trừ host) ≤ 250 MB; terminal pane mac ≤ 20 MiB. Host nhàn đo ở P0 trên 4.1.x, đo lại ở G1 trên 4.2 (R2A-17). Thêm: CPU khi ẩn < 1% một nhân, gõ phím tới hiện chữ < 16 ms, mở app tới thấy Monitor < 1,5 s.
4. Không mất dữ liệu user: 190 key `ccm.*` trong localStorage, layout, prompt, account, pairing điện thoại, Telegram.
5. Tauri, `apps/web` (Browser pane không cần `apps/web`), shim, e2e CDP được gỡ khỏi repo; release 5.0.0 qua NSIS + cargo-packager-updater (Windows không ký code, R3 C17) và dmg ký ad-hoc + updater tự viết hiện tại (`update_host.rs`, không Sparkle, không notarize; R3 C18).

**Tuyệt đối không được phá** trong suốt quá trình: nguyên tắc Observe, Normalize, Broadcast, Render và 10 ngoại lệ trong `docs/core-principle.md` (ngoại lệ #10: ô trả lời trên notification, R3 C6); app điện thoại (Orrery Remote) và relay; MCP `orrery` cho agent; PTY sống qua reload webview / đổi UI; secret không ra frontend / log. Khi chính process app crash: terminal được giữ theo chế độ giữ session (mục 2, X1), không phải "sống vô hạn" `[chờ chủ nhân: C10/C22 mâu thuẫn, đã hỏi]`.

## 2. Kiến trúc đích

```
                  ┌──────────────── app process ────────────────────────────┐
 Windows:         │  apps/win (GPUI)        │  macOS: apps/mac (SwiftUI)     │
 Orrery.exe       │  gọi Rust trực tiếp     │  Orrery.app + OrreryCore.xcframework (UniFFI)
                  ├─────────────────────────┴───────────────────────────────┤
                  │ ffi-swift (chỉ mac): façade UniFFI; chỉ gọi              │
                  │             host-core::facade, ui-api, core-vm, term-core│
                  │ ui-api    : API có type (serde) thay 404 kênh ccm:*      │
                  │ host-core : phần shell Tauri bỏ Tauri: PtyHost, serve    │
                  │             embedded, Desk, MCP, remote, disk, tray      │
                  │             state, update, pump monitor -> core-vm,      │
                  │             WorkspaceService (38 action), dịch vụ nền    │
                  │             P4.0; nói với UI qua HostUi + UiEffects      │
                  │ core-vm   : state UI thuần (reducer monitor, rail, inbox,│
                  │             usage, workspace model, palette search, diff,│
                  │             commit graph, remote summary); không thread  │
                  │ term-core : client PTY WS + phân tích stream (menu,      │
                  │             shell marks, problems, link); Win thêm       │
                  │             alacritty_terminal grid                      │
                  │ core-syntax: tree-sitter -> span màu cho editor / viewer │
                  │ core-prefs: prefs store (P1, cả bản Tauri dùng)          │
                  │ ui-base   : crate lá thuần: i18n Catalog, token theme +  │
                  │             tính màu, secretMask, type nhỏ dùng chung    │
                  │ core-* hiện có: core-serve, core-store, core-desk, ...   │
                  └──────────┬───────────────────────────┬──────────────────┘
                             │ stdin JSON + WS token      │ WS /ws (chỉ cho webview fallback
                    orrery-core (PTY server)              │ + Browser pane)
                    orrery-core disk                      └─ webview (wry WebView2 / WKWebView)
```

Nguyên tắc:
- **Một nguồn sự thật cho state UI dùng chung**: `core-vm` (Rust, thuần: không thread, không IO). GPUI đọc snapshot bất biến; SwiftUI nhận snapshot / diff qua UniFFI, giữ trong model `@Observable` chỉ để vẽ. Không viết lại reducer bằng Swift. Bảng phụ thuộc crate chuẩn: SPEC-00 mục 3.1 (X2).
- **Monitor stream trong process**: pump monitor nằm trong `host-core` (runtime `host-rt`), nhận `ServerMessage` có type từ `StoreTap` rồi đẩy vào reducer `core-vm`, không qua WS loopback. WS `/ws` chỉ còn cho webview fallback và client ngoài.
- **Desk trong process**: `ui-api` gọi `core_desk::Desk` + handler của `host-core` trực tiếp, kiểu có type. Kênh JSON cũ giữ cho webview fallback tới khi gỡ.
- **Workspace một bản cài** (X4): `WorkspaceService` Rust trong `host-core` thực thi 38 action (MCP, điện thoại, Telegram, deep link, tray) trên workspace model của `core-vm`, chung cho Windows và macOS. UI chỉ cài trait nhỏ `UiEffects` (focus cửa sổ, reveal pane, mở dialog native). Trước P5 page Vue vẫn là bên thực thi như hôm nay.
- **Dịch vụ nền không phụ thuộc page** (X3, X23): mọi dịch vụ `App.vue` đang chạy nền (notification, badge, tray waiting, Telegram inbound, summary + push điện thoại, MCP workspace, nhắc nghỉ, nhắc báo lỗi, check update...) chuyển sang `host-core` / `core-vm` ở nhóm **P4.0**, xong trước khi bỏ `embed=app` ở P5. **Suốt P4 instance fallback vẫn là `embed=app`** (mount `App.vue` đầy đủ, chạy dịch vụ chưa có bản Rust), chỉ ẩn chrome web bằng `chrome=none`; mỗi dịch vụ tắt riêng bằng cờ `__ccmShell.native.<id>` khi bản Rust nhận. `EmbedRoot` (không chạy dịch vụ) chỉ dùng từ P5, khi mọi dịch vụ nhóm A + B đã native (Y3). Danh sách duy nhất: SPEC-01 mục 13 (Y1). Không dùng webview ẩn làm chỗ chạy dịch vụ.
- **PTY giữ process riêng** (`orrery-core`): sống qua reload webview và đổi UI như hôm nay. Khi process app crash, `orrery-core` thấy stdin EOF; hôm nay nó thoát ngay (`apps/core/crates/core-pty/src/server.rs:47-64`, `:98`) và job object Windows giết session con (`core-pty/src/jobs/windows.rs:36`). Native thêm **chế độ giữ session** (X1): stdin EOF thì giữ session tối đa `CCM_PTY_GRACE` (mặc định 10 phút `[chờ chủ nhân: C10/C22 mâu thuẫn, đã hỏi]`), host mới gắn lại bằng token trong `pty-session.json` (quyền 0600, chỉ `orrery-core` ghi; `instance.json` là file khoá một bản của `core-instance`, chỉ app ghi; Y2); hết hạn không ai gắn thì thoát như cũ. **Không gắn chéo kênh** Preview / bản chính (R3 C23): bản kia mở lên thì đóng hết terminal cũ, khôi phục pane bằng `--resume`; không cần giao thức PTY chung giữa 2 kênh. Buộc thoát có chủ ý theo câu `forceQuit` `[chờ chủ nhân: C10/C22 mâu thuẫn, đã hỏi]`. Kiểm ở spike S8. Điện thoại xem chung qua cùng PTY server.
- **Terminal 2 renderer, 1 bộ phân tích** (C7): Windows vẽ grid `alacritty_terminal`; macOS dùng SwiftTerm. Mọi thứ "hiểu nội dung terminal" (nhận menu Claude / Codex, shell marks, problems, link file, tìm kiếm trong scrollback) chạy trong `term-core` trên cùng stream byte, trả kết quả có type cho cả 2 UI.
- **Webview là widget, không phải nền**: một `WebHost` mỗi nền tảng (wry child HWND / WKWebView), dùng cho Browser pane (chỗ giữ lâu dài duy nhất, R3 C9) và cho fallback tạm của strangler.
- **Prefs về Rust trước khi đổi UI**: P1 chuyển 190 key `ccm.*` sang crate `core-prefs` (file `prefs.json` trong data dir) và cho bản Tauri đọc / ghi qua đó. Lúc native chạy, setting đã sẵn ở Rust. Chỉ 1 bên ghi: prefs store Rust; chỉ 1 instance Vue fallback tại một thời điểm (X5).

## 3. Chiến lược strangler

1. **P1, P2 chạy trên bản Tauri hiện tại**: tách Rust, thêm API có type, chuyển prefs. Bản Tauri phát hành bình thường (4.2.x), user không thấy khác.
2. **P3 dựng app native "rỗng"**: cửa sổ, tray, menu, theme, `WebHost`. Toàn bộ nội dung là web app Vue chạy trong 1 webview ở **chế độ embed** (web bỏ chrome riêng, bridge `window.ccmDesktop` đi qua IPC của wry / WKScriptMessageHandler thay Tauri invoke). Kết quả: app native có đủ tính năng ngay, phát hành kênh **Orrery Preview** (C12).
3. **P4 đến P11 thay từng nhóm**: mỗi view / pane port xong thì router native vẽ bản native, route web tương ứng bị tắt trong embed. Webview fallback chỉ tạo khi user mở phần chưa port. **Chỉ 1 instance Vue fallback** (embed có router nội bộ, đổi view bên trong); không huỷ webview fallback khi còn editor dirty hoặc còn dịch vụ phụ thuộc (X5). Suốt P4 instance là `embed=app` với `chrome=none` (tham số cụ thể ở SPEC-07 mục 4.8): workspace web nằm trong khung native và **luôn mount** (kiểu `v-show`), đổi sang view chưa port không unmount workspace, nhiều vùng pane vẽ từ cùng instance (X6, Y3, Y4). Đầu P4 là nhóm **P4.0** dời dịch vụ nền sang Rust; mỗi composable trong webview tắt bằng cờ riêng `__ccmShell.native.<id>` khi bản Rust đã nhận (tránh 2 nguồn badge, 2 lần toast). Từ P5 instance đổi sang `EmbedRoot`.
4. **Sau P5** và đạt ngưỡng C15 thì Preview thay bản chính. Mốc chốt **G5** (Monitor + Workspace native; R3 C12). Sau G5 **dừng kênh Preview**: P6 đến P11 phát thẳng bản chính (R3 C13, SPEC-10).
5. **P12 gỡ fallback, gỡ Tauri, gỡ phần web không còn dùng.**

Preview và bản chính dùng chung app id / data dir (C13) nên **không được chạy cùng lúc**: một thiết kế khoá duy nhất `core-instance` (lock file + pipe / socket) của SPEC-10; trên Windows app native giữ thêm mutex `dev.ccm.monitor-sim` của plugin Tauri để 4.0 / 4.1 cũng bị chặn; 4.2.x Tauri cài thêm `core-instance`; test ma trận chéo 4.1, 4.2, Preview, 5.0 trên VM (X10). Đường nâng cấp 4.0 / 4.1 lên 5.0 **bắt buộc đi qua 4.2** (asset cầu, X11). Chi tiết `SPEC-10`.

## 4. Phase

Mỗi phase: gói việc (WP) chia nửa Windows / macOS khi có UI; cổng nghiệm thu G<n> phải đạt mới qua phase. Ước lượng tính bằng số WP, không tính ngày. Phụ thuộc giữa phase theo **WP thật** (X8), không chờ trọn cổng trước khi không cần.

Mọi bảng WP ở mọi spec dùng cùng cột chuẩn (Z4): `id | phase | máy | tên | file chạm | bước | test | xong khi (agent / cổng) | phụ thuộc | size`; `máy` ∈ `win`, `mac`, `any`; ô phụ thuộc chỉ chứa id WP. Cột "xong khi" tách 2 phần (Z2): **Agent** là lệnh agent code tự chạy và tự đóng WP được (unit, golden, typecheck, clippy, `cargo test -p`, `xcodebuild test`); **Cổng** là phần chạy ở cổng (E2E đầy đủ, app mở được, soak, QA tay). Mọi WP: agent tự build debug / QA và chạy E2E nhóm của WP mình (R3 C31, cho phép riêng dự án này, trong giới hạn 90% CPU / RAM, ghi ở `.jin/config.json`). Bản phát hành (Preview / stable, ký, notarize) và soak 8 giờ không do agent bật. Nền tảng xong phase trước được làm tiếp phase sau, lệch max 1 phase (R3 C34).

| Phase | Nội dung | Spec | Cổng |
|---|---|---|---|
| **P0 Spike + baseline** | 8 spike (mục 5, thêm S8 giữ session PTY, WP-01.S8); mỗi spike có 1 WP chủ và 1 thư mục (mục 5), tự đủ (tự dựng khung tối thiểu nó cần, không chờ spike khác), chạy song song thật. Baseline Tauri 4.1.x theo kịch bản C15 + sampler RAM / CPU (WP-09.8a, WP-09.9) dời vào P0. Mốc E2E 4.1 (WP-09.0) chạy ở P0 để làm mốc G1 | 01, 03, 05, 06, 07, 09 | G0 |
| **P1 Tách Rust khỏi Tauri** | Sửa vault (WP-01.V, X12) **trước mọi thay đổi chữ ký**; `host-core` + trait `HostUi`; Tauri shell thành 1 cài đặt của `HostUi`; `ui-api` khung + domain P3 đến P5; `core-prefs` + migrate localStorage; MCP `orrery` chạy trong Rust qua trait `WorkspaceHost`; `core-instance` cho 4.2.x; chế độ giữ session PTY (WP-01.17, `[chờ chủ nhân: C10/C22 mâu thuẫn, đã hỏi]`); cuối P1 khung `RoutedWorkspace` (WP-01.14a, để WP-02.0f đầu P2 dùng được; R3-17) | 01, 02, 10 | G1 |
| **P2 Rust dùng chung cho UI** | `ui-base` (i18n Catalog, token theme, `secretMask`); `core-vm` (reducer, model dẫn xuất, workspace model, palette, diff, commit graph); pump monitor trong `host-core`; `term-core` phân tích stream; xuất i18n + token theme sang JSON; khung `ffi-swift` + `host-core::facade` tối thiểu làm **sớm đầu P2** (WP-02.0f: boot, frame stream rỗng, `web_boot`; Y6), `ffi-swift` frame thật (WP-02.16) cuối P2 | 02, 03, 04 | G2 |
| **P3 Khung app native** | `apps/win`, `apps/mac`: cửa sổ (titlebar hệ thống), tray, menu, notification, badge, deep link, single instance, autostart, theme + font + motion, bộ widget nền, `WebHost`, web embed mode + bridge, router strangler, dùng khung `RoutedWorkspace` (WP-01.14a, mọi action qua page), E2E bridge, đóng gói + updater, kênh Preview. **Bắt đầu khi có** G1 + WP-01.14a + WP-02.7 (pump + reducer) + WP-02.14 (i18n) + WP-02.15 (`secret_mask`, `fold`) + WP-04.1 / 04.2 (theme runtime, một chủ) / 04.6; **mac thêm WP-02.0f** (WP-06.0, 06.3 chỉ phụ thuộc WP này và API nó thật sự gọi, không chờ WP-02.16 / trọn G2; R2A-08); không chờ rail, diff, graph, search, usage, recap (chỉ cần trước G4 / G5 / G6 / G7) | 04, 05, 06, 07, 09, 10 | G3 |
| **P4.0 Dịch vụ nền trong Rust** | Làm đầu P4, xong trước khi bỏ `embed=app` ở P5. **Nguồn duy nhất: SPEC-01 mục 13** (25 dịch vụ D1 đến D25, ứng 1-1 SVC-001 đến 025 của 08a: `id` cờ, chủ module, nhóm A / B, WP-01.14 đến 01.16, test; Y1): notification, badge, tray waiting, toast queue, menu toast sync + push choice, Inbox, share mode che nội dung, CI toast, turn checkpoint, nhắc nghỉ 45 phút, nhắc báo lỗi, away, check update, resources, start remote không cần page, summary + push điện thoại (`derive::remote_summary`), `ws.*` điện thoại, `session.*` Telegram, 12 tool MCP workspace (`run_*` đọc Desk run), checklist run, chip workflow, bảng action, handler crash, deep link. SPEC-08a P4.0 chỉ là bảng parity trỏ `D<n>`. `qa-remote` (0 test khớp = FAIL) + `remote-host-real` + `mcp-tools-matrix` (25 tool) chạy ở **mọi cổng từ G3** (Y8, Y10) | 01, 02, 08a, 09 | (thuộc G4) |
| **P4 Monitor + rail** | Monitor (board, card, compact), Live rail, header / footer, Inbox, toast, attention, sensitive. Workspace web chạy trong instance `embed=app` + `chrome=none`, luôn mount (Y3, Y4) | 08a | G4 |
| **P5 Workspace + terminal** | Canvas split / stage / grid, tab, pane header, terminal (GPUI grid / SwiftTerm), find, click-menu bar, shell marks, launch picker, project switcher, layouts; `WorkspaceService` thành bên thực thi 38 action và nhóm B của P4.0 đổi `Route::Native` (WP-01.18; code `WorkspaceService` một chủ WP-01.14, thư mục `apps/core/crates/host-core/src/workspace/`, Z3); instance fallback đổi từ `embed=app` sang `EmbedRoot` | 03, 08a | G5 (mốc thay bản chính, R3 C12) |
| **P6 Files** | Explorer (5 view), quick open, code viewer / editor (gpui-component editor trên Windows, TextKit 2 tự viết bằng Swift trên mac theo R3 C9, highlight `core-syntax`), markdown, JSON tree, outline, HTTP file | 08a | G6 |
| **P7 Git** | Changes, commit, diff inline / split, conflict 3 chiều, log + graph, PR, worktree, checkpoints, local history, so ảnh | 08a | G7 |
| **P8 Agent tools + palette** | Turn review, prompt picker / queue, attachments, notes, context meter, plan board, handoff / compact, palette Ctrl+K, prompts, chat, diff comments, secret guard, share mode | 08b | G8 |
| **P9 Run + Devices** | Run pane, log, history, dialog run (env, i18n scan, strings, release, libs, scripts), devices, emulators, file / app data / perf / capture; Layout / Drawable / Flutter preview port native (R3 C3); BuildClean dời lên đây (R3 C33) | 08b | G9 |
| **P10 Settings + Telegram + Remote** | Settings 10 trang, onboarding, quick setup, Telegram (UI cấu hình; phần nhận lệnh đã ở P4.0), remote (wizard, QR, relay, push), accounts, DeepSeek, extensions, update, shortcuts | 08b | G10 |
| **P11 Disk + Usage + History** | Disk (cả treemap / sunburst port native, R3 C9), usage, history, recap, resources, devtools, diagnostics | 08b | G11 |
| **P12 Gỡ và phát hành** | Gỡ fallback, Tauri, `apps/web` (treemap / preview đã native, R3 C9), shim, e2e CDP, Office, Map; migrate cuối; soak; release 5.0.0 | 09, 10 | G12 |

Điểm dễ trễ nhất: **P3** (2 vỏ + WebHost + bridge + overlay + E2E bridge + đóng gói 2 nền tảng: mac ký ad-hoc, Windows không ký) và **P5** (2 renderer terminal + canvas + `WorkspaceService` thành bên thực thi). Ước lượng tuần cho 2 phase này chốt sau G0 khi có số đo spike; trước đó chỉ đếm WP.

## 5. P0: spike và điều kiện qua

| Spike | Câu hỏi | Đạt khi |
|---|---|---|
| S1 Terminal Windows | GPUI vẽ grid `alacritty_terminal` từ PTY WS thật | `cat` file 100 MB không treo, 60 fps khi cuộn, gõ < 16 ms, vim / htop / Claude Code TUI hiển thị đúng, chọn + copy, resize đúng |
| S2 Terminal macOS | SwiftTerm nhận byte từ Rust qua UniFFI | Như S1; overhead FFI < 1 ms / 64 KB |
| S3 IME | Gõ Telex / VNI tiếng Việt (Unikey, EVKey, bộ gõ macOS) trong terminal + ô nhập + editor | Không mất / lặp ký tự, cửa sổ candidate đúng chỗ; nếu GPUI lỗi thì ghi rõ bản vá cần làm (fork / PR upstream) |
| S4 Tray + menu + notification Windows | `tray-icon` + `muda` chạy cùng vòng lặp GPUI; toast có nút | Menu động, đổi icon theo trạng thái chờ, toast bấm mở đúng pane |
| S5 Webview con | wry child HWND trong GPUI; WKWebView trong SwiftUI; overlay native nằm trên vùng webview | Resize / ẩn / hiện không nháy; đo **cả 2 cách** overlay trên Windows: (a) ẩn webview + ảnh chụp thay thế, (c) popup HWND riêng (owned) cho palette / popover chồng Browser pane. Fallback giữ (a); Browser pane dùng (c) nếu S5 chứng minh được (X9). Ngưỡng: Ctrl+K mở < 50 ms khi Browser pane đang hiện |
| S6 UniFFI stream | Đẩy 2 000 event/s từ `core-vm` sang SwiftUI | UI không giật, CPU < 5% khi 200 event/s |
| S7 Editor macOS (C8, R3 C9) | TextKit 2 tự viết bằng Swift (bỏ STTextView) | File 20k dòng: mở < 300 ms, gõ < 16 ms, highlight tree-sitter |
| S8 Giữ session PTY (X1) `[chờ chủ nhân: C10/C22 mâu thuẫn, đã hỏi]` | Process app chết (kill -9 / panic abort) thì `orrery-core` giữ session, app mở lại gắn lại được | 6 pane (shell + Claude Code đang chạy), kill app, mở lại trong 30 s: đủ 6 pane, nội dung replay từ ring, agent không chết; hết `CCM_PTY_GRACE` không ai gắn thì `orrery-core` thoát, không còn process mồ côi; token reattach chỉ đọc được bởi user (0600) |

Thêm: chốt cặp GPUI ghi vào `SPEC-05` (gpui-kit 0.13.0 + `gpui-pre =0.3.16`, vá qua `[patch.crates-io]`; R3 C8, đổi V1-1, X21); đo baseline bản Tauri 4.1.x theo đúng kịch bản C15 bằng sampler của P0; chạy mốc E2E 4.1 (131 file CDP, mỗi file 3 lần, ra pass / fail / flaky). Mỗi spike tự đủ: S2 / S6 tự dựng `ffi-swift` tối thiểu trong thư mục spike, S3 dùng bản build của S1 / S2 nếu có, không có thì tự dựng ô nhập tối thiểu.

Mỗi spike một WP chủ, một thư mục, kết quả `REPORT.md` cùng thư mục (Z3, R3-10); chủ nhân ghi "duyệt" trong `REPORT.md`:

| Spike | WP chủ | Máy | Thư mục |
|---|---|---|---|
| pin GPUI | WP-05.0 | win | `spikes/native/s0-pin/` |
| S1 | WP-03.S1 | win | `spikes/native/s1-term-win/` |
| S2 | WP-03.S2 | mac | `spikes/native/s2-term-mac/` |
| S3 | WP-03.S3 | win + mac | `spikes/native/s3-ime/` |
| S4 | WP-05.1 | win | `spikes/native/s4-tray-win/` |
| S5 | WP-07.0 | win + mac | `spikes/native/s5-webview/` |
| S6 | WP-06.S6 | mac | `spikes/native/s6-uniffi-mac/` |
| S7 | WP-06.S7 | mac | `spikes/native/s7-editor-mac/` |
| S8 `[chờ chủ nhân: C10/C22 mâu thuẫn, đã hỏi]` | WP-01.S8 | win + mac | `spikes/native/s8-pty-keep/` |

**G0**: cả 8 spike đạt hoặc có phương án thay thế chủ nhân duyệt (ghi trong từng `REPORT.md`, tổng hợp ở `docs/qa/native/gates/G0-<os>-<yyyymmdd>.md`); baseline Tauri và mốc E2E 4.1 đã ghi. Spike S1 hoặc S3 hỏng không có đường vá thì dừng, báo chủ nhân trước khi vào P1. S5 không đạt ngưỡng Ctrl+K thì ghi rõ hạn chế cho chủ nhân duyệt trước P3. S8 `[chờ chủ nhân: C10/C22 mâu thuẫn, đã hỏi]` hỏng thì quay về phương án "app crash thì pane đóng, mở lại khôi phục bằng `--resume`" và báo chủ nhân.

## 6. Cổng nghiệm thu

Chạy cổng (Z7, R3-11): một lệnh `node scripts/gate.mjs G<n> --os win|mac [--part fast|night|manual]` (WP thuộc SPEC-09) đọc `docs/qa/native/gates.json` (mỗi cổng: danh sách lệnh, ngưỡng, máy, ai chạy), chạy theo thứ tự, ghi `docs/qa/native/gates/G<n>-<os>-<yyyymmdd>.md` + `.json` (lệnh, exit code, số test, link CSV / ảnh diff), in OK / FAIL. Mẫu checklist QA tay ở `.planning/native-ui/qa/<nhóm>.md`, kết quả mỗi lần chạy ghi vào file cổng, không sửa mẫu (R3-20).

| Phần | Gồm | Ai chạy | Máy |
|---|---|---|---|
| `--part fast` | L0, L1, L2, `parity-ids-check`, `e2e-coverage`, `index-check` | agent | máy của WP |
| `--part night` | E2E đầy đủ, soak 8 giờ 2 lượt, ma trận instance trên VM, `remote-host-real` | agent chạy phần E2E nhóm của WP (R3 C31); E2E `--os-input` chạy theo lịch đêm (R3 C20); soak 8 giờ và ma trận VM chủ nhân bật | Windows + Mac + VM + 1 điện thoại (R3 C29) |
| `--part manual` | QA tay theo checklist, duyệt ảnh native đầu tiên (từng màn khi xong, gửi trang / Telegram, R3 C32) | chủ nhân ký trong file kết quả | máy thật |

| Cổng | Điều kiện |
|---|---|
| G0 | Mục 5 |
| G1 | Bản Tauri chạy trên `host-core` không đổi hành vi: `cargo test` shell + core xanh, vitest xanh; **E2E CDP so với mốc 4.1** chạy ở P0 trước khi tách (WP-09.0): mọi script pass ở mốc phải pass, script flaky / đỏ ở mốc ghi rõ, không thêm đỏ mới (X13); vault không tạo master key mới khi đọc Keychain lỗi (WP-01.V, X12); prefs migrate có test mọi key (190), flush khi quit, không đè giá trị mới hơn (X15); MCP server + tool phía Desk chạy không cần page; 12 tool phía workspace vẫn đi qua `WorkspaceHost` do page Vue cài (dữ liệu còn trong store Vue, `useMcpCalls.ts`), chuyển sang `WorkspaceService` ở P4.0 (phần không cần pane) và P5 (phần cần pane); chế độ giữ session PTY có test L0 + E2E (WP-01.17) |
| G2 | `core-vm` qua golden tầng `asserted` (ghi bằng spy trên test vitest gốc, có `env` TZ / now / locale, X14) + trace replay `core-store/tests/replay`; tầng `observed` chỉ để tham khảo, không làm cổng; `term-core` qua fixture click-menu + shell marks; i18n 8 452 key × 2 locale xuất đủ; token theme (22 + 4 alias) xuất đủ, test contrast |
| G3 | Cả 2 app mở, đủ tính năng qua fallback; **chạy lại bộ CDP cũ trên webview embed** của app native, chấm **theo tập**: mọi script pass ở mốc 4.1 và có `applies_embed=yes` trong CSV của WP-09.0 phải pass, script mới đỏ là fail cổng, không bù số (X13, R2B-08); E2E bridge chạy được bộ smoke; tray / menu / notification / deep link / single instance (ma trận chéo X10, ở G3 chỉ {4.0.11, 4.1.0, 4.2.N, Preview}) / autostart; cài + update thử từ bản Preview cũ lên bản mới (từ Preview thứ 2); RAM / CPU khi ẩn đo lần đầu theo định nghĩa SPEC-09; `qa-remote` (0 test khớp = FAIL) + `remote-host-real` + `mcp-tools-matrix` (đủ 25 tool) xanh (Y8, Y10) |
| G4 đến G11 | Parity checklist nhóm đó 100% (từng dòng trong `SPEC-08a` / `SPEC-08b`, mỗi dòng có id + ít nhất 1 cách kiểm máy chấm, cột "kiểm bằng" ghi tên kịch bản E2E `e2e/<nhóm>/<tên>`, dòng chỉ QA tay phải ghi lý do; Y14, Y17); E2E nhóm đó xanh trên cả 2 nền tảng; **không so pixel với web**: chủ nhân duyệt ảnh native đầu tiên của từng màn, sau đó snapshot native là chuẩn (X13); `qa-remote` + `remote-host-real` + `mcp-tools-matrix` xanh (X3); QA tay trên máy theo checklist; không tăng RAM quá ngân sách nhóm (SPEC-09 mục 6.6) |
| G4 | Thêm: P4.0 xong theo điều kiện cuối SPEC-01 mục 13: nhóm A chạy bằng bản Rust, nhóm B có code + golden xanh với `Route::Page` chờ bật ở P5; instance vẫn `embed=app` |
| G5 | Thêm: `WorkspaceService` là bên thực thi 38 action; `embed=app` bỏ, instance dùng `EmbedRoot`; đạt C15 theo định nghĩa duy nhất của SPEC-09 trên Windows và macOS; soak 8 giờ chạy **2 lượt**: bản **QA** (tối ưu như release + feature `e2e`) chấm độ trễ gõ, nội dung pane, A1; bản release chấm số A, báo cáo ghi chênh lệch QA / release (Y9); dùng thật 6 terminal + 2 pane web + Browser pane thấp hơn baseline Tauri; S8 lặp lại trên app thật `[chờ chủ nhân: C10/C22 mâu thuẫn, đã hỏi]` → Preview thay bản chính (R3 C12), sau đó dừng kênh Preview (R3 C13) |
| G12 | Soak 8 giờ 2 lượt QA / release như G5, đạt C15 (A ≤ 350 và A1 ≤ 250, R3 C11); migrate từ 4.1.x / 4.2.x sạch trên máy thật cả 2 nền tảng (qua điểm dừng 4.2, X11); không còn dependency Tauri / CodeMirror / xterm trong build native |

## 7. Chiến lược test (chạy trên máy, C16)

| Lớp | Cái gì | Công cụ |
|---|---|---|
| L0 Rust unit | `host-core`, `ui-api`, `ui-base`, `core-prefs`, `core-vm`, `term-core`, `core-syntax` | `cargo test -j 4`; giữ ~1 350 test hiện có |
| L1 Golden vector | Logic TS port sang Rust (reducer, diff, commit graph, fuzzy, palette, term menu, split layout, usage, recap, remote summary...) | Spy trên chính test vitest gốc ghi cặp input / output, kèm `env` (TZ, now, locale); 2 tầng `asserted` (cổng) / `observed` (tham khảo) (X14) |
| L2 Hợp đồng | `ui-api` có type khớp type TS (`packages/shared`) trong lúc 2 UI cùng sống; mọi kênh `ccm:*` có hàm typed tương ứng | Mở rộng kiểu `core-store/tests/shared_ts.rs`; test liệt kê kênh |
| L3 View model | Model Swift, view GPUI | XCTest; `#[gpui::test]` + `TestAppContext` |
| L4 Snapshot | Từng màn native so với ảnh chuẩn **native** (chủ nhân duyệt ảnh đầu tiên), không so pixel với web | swift-snapshot-testing (mac); ảnh chụp qua E2E bridge + `ui-compare` (Windows) |
| L5 E2E | Luồng user | **E2E bridge** trong build E2E (giao thức, test id, thư mục: SPEC-09 là nguồn duy nhất): query cây phần tử theo test id, click, gõ phím, đọc text, chụp cửa sổ. Mặc định event giả qua bridge; phím thật OS (`os:true`) chỉ chạy với cờ `--os-input` theo lịch đêm, máy bật mà không ai dùng, không chạy ban ngày (R3 C20, X16). Script Node dùng chung cho 2 app, thay `shell/e2e/*.cjs` (131 file, `run.cjs` liệt kê 58 tên) |
| L6 Hiệu năng | RAM, CPU ẩn, độ trễ gõ, throughput terminal, thời gian mở | Script soak 8 giờ + đo qua E2E bridge; so với baseline Tauri |
| L7 QA tay | Checklist mỗi nhóm + dogfood kênh Preview | `jin-qa`, chủ nhân dùng hằng ngày |

`npm run qa` mở rộng: map file đổi → crate / test Swift / E2E native tương ứng. Hai bộ có ngân sách thời gian (Y15, chi tiết và bảng theo cổng ở SPEC-09): bộ **nhanh** mỗi commit ≤ 10 phút (L0 crate đổi, L1, L2, khoảng 20 E2E smoke); bộ **đầy đủ** mỗi cổng chạy đêm, 2 đến 3,5 giờ mỗi nền tảng, runner giữ max 90% CPU / RAM.

## 8. Rủi ro chính

| Rủi ro | Mức | Cách giảm |
|---|---|---|
| GPUI không ổn định API, IME Windows còn lỗi; `gpui-pre` là snapshot bên thứ 3 | Cao | Pin cặp gpui-kit + `gpui-pre` (X21), vendor / mirror có checksum (SPEC-05); spike S3 đầu tiên; sẵn sàng fork vá IME; gói update pin riêng mỗi 1 đến 2 tháng, mỗi lần chạy lại hồi quy IME tự động |
| Terminal 2 engine lệch hành vi | Cao | Phân tích dồn vào `term-core`; bộ fixture byte dùng chung cho cả 2 renderer; test so ảnh trong từng nền tảng |
| Process app crash giết PTY, serve, remote, MCP, bot Telegram (cùng process) | Cao | Chế độ giữ session PTY + S8 (X1) `[chờ chủ nhân: C10/C22 mâu thuẫn, đã hỏi]`; serve / remote / MCP mở lại cùng app; E2E crash + mở lại (SPEC-09) |
| Vault tạo master key mới khi đọc Keychain lỗi, mất secret `o1:` khi đổi chữ ký mac (`apps/shell/src/vault.rs:176-182`) | Cao | WP-01.V đã sửa code (commit `41545980`, 09/12/2026), phát hành trong bản 4.1.x kế tiếp (R3 C21), còn test máy thật; phát hành trước mọi thay đổi chữ ký (X12) |
| Dịch vụ nền `App.vue` không có chủ giữa G3 và phase port (Telegram, điện thoại, MCP, badge) | Cao | P4.0 + bảng SPEC-01 mục 13 (nguồn duy nhất); instance `embed=app` chạy dịch vụ suốt P4; `qa-remote` + `remote-host-real` + `mcp-tools-matrix` mọi cổng từ G3 (X3, Y1, Y3, Y8, Y10) |
| 404 kênh JSON không type | Cao | `ui-api` theo domain, test hợp đồng; kênh chưa type chỉ dùng qua fallback |
| Overlay native không che được webview con | TB | Spike S5 đo (a) và (c); fallback giữ (a), Browser pane dùng (c) nếu đạt (X9) |
| Mất setting khi đổi UI | Cao | Prefs sang Rust ngay ở P1 (bản Tauri), có test migrate mọi key + backup trước khi migrate; flush đồng bộ khi quit / trước panic hook; so `rev` để không đè giá trị mới hơn (X15) |
| Nhiều instance Vue cùng localStorage ghi chồng | Cao | Chỉ 1 instance Vue fallback; prefs store Rust là bên ghi duy nhất (X5) |
| Preview và bản chính tranh data dir | TB | `core-instance` + mutex plugin Tauri, ma trận chéo (X10, SPEC-10) |
| MCP `orrery` phụ thuộc page | Cao | P1 dời vào Rust + trait `WorkspaceHost`; P4.0 / P5 `WorkspaceService` |
| Khối lượng 2 UI song song | Cao | Logic dùng chung tối đa trong Rust (`core-vm`, `ui-base`, `term-core`, `core-syntax`, `WorkspaceService`); mỗi WP có checklist parity chung cho cả 2 nửa |
| Đường găng dài (P3, P5) | Cao | Phụ thuộc theo WP thật, P3 không chờ trọn G2 (X8); baseline vào P0; ước lượng tuần sau G0 |
| Đánh giá RAM thực tế GPUI / SwiftUI | TB | Một định nghĩa C15 (X7), host nhàn đo ở P0 trên 4.1.x và đo lại ở G1 trên Tauri 4.2, đo ở mỗi cổng; chỉ một bảng ngân sách nhóm (SPEC-09 mục 6.6, có dòng host) |
| Hai process cùng ghi 1 file trạng thái làm mất token gắn lại PTY | TB | Tách `instance.json` (app) và `pty-session.json` (`orrery-core`) (Y2, SPEC-00 A15) |
| Không có đường quay lui sau khi Preview thay bản chính | TB | SPEC-10: native không đổi định dạng key cũ tới P12, bản Tauri 4.2.x đọc được prefs native ghi |

## 9. Danh sách spec

| Spec | Nội dung | Phase chính |
|---|---|---|
| `SPEC-00-architecture.md` | Crate, process, luồng dữ liệu, ranh giới, **bảng phụ thuộc chuẩn**, quy tắc tầng, thư mục | mọi phase |
| `SPEC-01-host-core.md` | Tách shell khỏi Tauri, trait `HostUi`, `UiEffects`, `WorkspaceHost`, `WorkspaceService`, MCP, vault, giữ session PTY, dịch vụ nền P4.0 (mục 13 là nguồn duy nhất) | P1, P3 (khung `RoutedWorkspace`), P4.0, P5 |
| `SPEC-02-ui-api-core-vm.md` | API có type, `core-vm`, pump monitor, `core-prefs`, golden vector | P1, P2, P4 đến P7 |
| `SPEC-03-terminal.md` | `term-core`, renderer GPUI, SwiftTerm, IME, phân tích stream | P0, P2, P5 |
| `SPEC-04-design-system.md` | Token 22 theme + 4 alias (màu + nhóm shape theo theme, R3 C2), font, motion, i18n pipeline, bộ widget 2 nền tảng | P2, P3 |
| `SPEC-05-win-gpui.md` | App Windows: cấu trúc, cửa sổ, tray, menu, notification, a11y, đóng gói | P0, P3 |
| `SPEC-06-mac-swiftui.md` | App macOS: Xcode / XcodeGen, UniFFI, model, menu, MenuBarExtra, editor | P0, P3 |
| `SPEC-07-webview-strangler.md` | `WebHost` (Browser pane + fallback tạm), web embed mode, bridge, router strangler, overlay | P0, P3, P4–P12 |
| `SPEC-08a-feature-port-p4-p7.md` | Ma trận parity Monitor, Workspace, Files, Git; dịch vụ nền phía feature | P4 đến P7 |
| `SPEC-08b-feature-port-p8-p11.md` | Ma trận parity Agent tools, Run, Devices, Settings, Telegram, Remote, Disk, Usage, History | P8 đến P11 |
| `SPEC-09-testing-qa.md` | 8 lớp test, E2E bridge, golden export, soak, `npm run qa` | mọi phase |
| `SPEC-10-release-migration.md` | Kênh Preview, single instance chung, migrate prefs, đóng gói, updater, cắt Tauri | P1, P3, P5, P12 |

## 10. Review

Spec viết xong → review vòng 1 bằng 3 agent độc lập (kiến trúc và rủi ro; test và migrate dữ liệu; độ phủ so với inventory UI) → sửa → review vòng 2 trên bản đã sửa → chủ nhân duyệt bản cuối. Kết quả review lưu `reviews/R<n>-<góc>.md`; bảng chốt vòng sửa `reviews/RESOLUTIONS-R<n>.md`; bảng áp finding `reviews/R<n>-applied-<A|B|C>.md`.

## 11. Chờ chủ nhân

Chủ nhân đã trả lời đủ 34 câu trang vòng 3 (`https://orrery.jinvu.vn/migrate-engine/r3/`) ngày 09/12/2026; bản chốt bắt buộc ở `reviews/ANSWERS-R3.md` (C1 đến C34), tóm tắt theo từng quyết định ở `DECISIONS.md` cột "Chốt R3". Chỉ còn 1 cặp chờ:

| Câu | `id` | Trả lời | Mâu thuẫn | Chỗ đang giữ theo đề xuất cũ |
|---|---|---|---|---|
| C10 | `grace` | Không giữ terminal sau khi app crash | C22 lại chọn "buộc thoát coi như crash, giữ terminal" | SPEC-00 mục 2.4, `CCM_PTY_GRACE`, S8 / WP-01.S8, SPEC-01 WP-01.17, SPEC-03 mục 2.2 |
| C22 | `forceQuit` | Coi như crash, giữ terminal | Ngược C10 | như trên |

Đã hỏi chủ nhân (Telegram). Tới khi chốt: không xoá S8, WP-01.S8, WP-01.17, `CCM_PTY_GRACE`; mọi chỗ ghi nhãn `[chờ chủ nhân: C10/C22 mâu thuẫn, đã hỏi]`. Nếu chốt "không giữ" thì quay về phương án dự phòng của G0: app crash thì pane đóng, mở lại khôi phục bằng `--resume`.

## Lịch sử sửa

- R1, 09/12/2026: áp X1, X2, X3, X4, X5, X6 (nhắc), X7, X8, X9, X10 (nhắc), X11 (nhắc), X12, X13, X14, X15, X16, X19, X21 (ghi chú), X23, X26; R1A-01, R1A-03, R1A-06, R1A-07, R1A-08, R1A-09, R1A-13, R1A-21 (rủi ro), R1A-24; R1B-02, R1B-04, R1B-06, R1B-07; R1C S1, S2, T8. Thêm mục 11.
- R2, 09/12/2026: áp Y1 (P4.0 trỏ SPEC-01 mục 13 là nguồn duy nhất, mục 2, 4), Y2 (`pty-session.json`, mục 2, 8), Y3 (`embed=app` suốt P4, `EmbedRoot` từ P5: mục 2, 3, 4, 6), Y4 (workspace web luôn mount, mục 3), Y6 (WP-02.0f đầu P2, điều kiện P3 mac), Y8 + Y10 (`qa-remote` 0 test = FAIL, `remote-host-real`, `mcp-tools-matrix` 25 tool từ G3), Y9 (soak 2 lượt QA / release ở G5, G12), Y14 + Y17 (G4 đến G11 cách kiểm mỗi dòng parity), Y15 (bộ nhanh / đầy đủ, mục 7); R2A-04, R2A-08, R2A-09 (khung `RoutedWorkspace` WP-01.14a ở P3), R2A-17 (định nghĩa RAM, host nhàn P0 / G1), R2A-24 (190 key, 22 theme + 4 alias), R2A-25 (`Orrery.exe`); R2B-04, R2B-08 (G3 chấm theo tập), R2B-13 (ma trận G3 không có 5.0), R2B-17. Mục 11 thay bằng 30 câu của trang r3.
- R3, 09/12/2026: áp Z1 (S8 có WP-01.S8, mục 4, 5), Z2 + Z4 (mục 4: cột chuẩn bảng WP, tách "xong khi" Agent / Cổng, câu `agentBuild`, `gateSplit`), Z3 (mục 5 bảng spike: WP chủ, máy, thư mục; mục 4 P5 `WorkspaceService` WP-01.14 + 01.18; theme runtime WP-04.2), Z6 (WP-01.14a cuối P1), Z7 (mục 6: `scripts/gate.mjs`, `docs/qa/native/gates.json`, nơi lưu kết quả, ai chạy theo phần fast / night / manual, G0 lưu kết quả), Z10 (mục 11 thành 34 câu, thêm `agentBuild`, `snapshotApprove`, `buildCleanPhase`, `gateSplit`); đầu file trỏ `RESOLUTIONS-R3.md`, `WP-INDEX.md`, `EXECUTION.md`; R3-11, R3-17, R3-20.
- Áp trả lời R3, 09/12/2026: áp `reviews/ANSWERS-R3.md` C1, C2, C3, C6 (10 ngoại lệ), C8, C9 (webview lâu dài chỉ còn Browser pane; treemap / sunburst, Layout / Drawable / Flutter preview port native; S7 chỉ TextKit 2), C11, C12, C13 (dừng Preview sau G5), C17, C18 (mac giữ updater tự viết, không Sparkle; Windows không ký), C20, C21, C23 (không gắn chéo kênh, đóng terminal cũ, khôi phục `--resume`), C29, C31 (agent tự build debug / QA + E2E nhóm WP), C32, C33, C34; mục 1 tiêu chí xong, mục 2, 4, 5, 6, 7, 8, 9; mục 11 chỉ còn C10 / C22 (nhãn chờ ở S8, WP-01.17, `CCM_PTY_GRACE`).
