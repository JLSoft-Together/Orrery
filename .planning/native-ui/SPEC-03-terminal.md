# SPEC-03: Terminal native (term-core, GPUI Windows, SwiftTerm macOS)

Bản 2 (sau R1), 09/12/2026. Thuộc `PLAN-native-ui.md` (P0 spike S1 đến S3 và S8, P2 `term-core`, P5 terminal). Bảng phụ thuộc chuẩn: SPEC-00 mục 3.1; chốt R1: `reviews/RESOLUTIONS-R1.md`. Quyết định nền: C7 (SwiftTerm trên mac), V1-1 (GPUI Windows), C15 (ngưỡng hiệu năng). Số liệu thư viện ngoài tra ngày 09/12/2026, nguồn ghi ở mục 10.

Viết tắt đường dẫn:
- `PTY/` = `apps/core/crates/core-pty/src/`
- `WS/` = `apps/web/src/features/workspace/`, `TP` = `WS/components/TermPane.vue`
- `CM/` = `apps/web/src/features/click-menu/`, `TSR/` = `apps/web/src/features/termSearch/`
- `FL` = `apps/web/src/features/files/lib/fileLinks.ts`
- `RM/` = `apps/shell/src/remote/`

Câu chốt: **một bộ phân tích (`term-core`, Rust) chạy trên stream byte PTY, 2 renderer chỉ vẽ và nhận input**. Windows dùng chung 1 `alacritty_terminal::Term` cho cả vẽ lẫn phân tích; macOS có `Term` headless trong Rust để phân tích, SwiftTerm chỉ vẽ. Không dùng detector link, find, OSC 52 của SwiftTerm để 2 nền tảng ra cùng kết quả.

---

## 1. Hiện trạng (bản 4.1.x)

### 1.1 Luồng byte và framing

```
PTY (ConPTY / openpty) ─read 64 KiB─▶ Gate.acquire (credit) ─▶ Hub (1 thread tokio current_thread)
   ├─ Marks.feed (OSC 633/133, cmd start/end)        ├─ Ring 256 KiB (replay)
   └─ fanout Binary tới mọi viewer ─▶ ws.rs write_loop (gộp max 1 MiB) ─▶ WS client (xterm.js)
```

- Đọc PTY theo khối `READ_CHUNK = 64 KiB` (`PTY/session.rs:14`, `PTY/session.rs:112`). Windows tạo ConPTY với `PSEUDOCONSOLE_RESIZE_QUIRK | PSEUDOCONSOLE_WIN32_INPUT_MODE` (`PTY/pty_win.rs:21-22`, `PTY/pty_win.rs:158`).
- Mỗi khối đọc lấy credit trước khi vào hub: `reader_gate.acquire(d.len())` (`PTY/hub/spawn.rs:46`); credit thả khi hub xử lý xong event (`PTY/hub/mod.rs:259-262`). `INFLIGHT_MAX = 256 KiB` mỗi pane (`PTY/flow.rs:5`).
- Hub nhận data: `marks.feed` → `ring.push` → `fanout(Out::Binary)` → gửi `cmd` text (`PTY/hub/from_main.rs:148-162`).
- WS: path `/pty`, token là subprotocol `ccm.pty.<token>` so sánh constant-time (`PTY/ws.rs:16`, `PTY/ws.rs:31-34`); Host phải là `127.0.0.1:<port>` (`PTY/ws.rs:66-68`); **Origin phải nằm trong danh sách `origins` của `init`** (`PTY/ws.rs:40`). Shell gửi `origins: [origin trang, "orrery-remote://gateway"]` (`apps/shell/src/pty.rs:311`, `RM/pty_bridge.rs:19`). Client native cần một origin riêng được thêm vào danh sách này.
- Frame max 1 MiB vào và ra (`PTY/ws.rs:17-18`, `PTY/ws.rs:76-78`); `write_loop` gộp các `Out::Binary` liền nhau tới 1 MiB rồi mới gửi (`PTY/ws.rs:132-146`).
- Binary = byte PTY thô cả 2 chiều; text = JSON điều khiển. Hợp đồng: `packages/shared/src/pty.ts:15-58` (client: `spawn`, `attach {id, mode?, cols?, rows?}`, `claim`, `resize`, `cwd`, `kill`, `owners`, `wt.*`; server: `ready`, `pid`, `exit`, `gone`, `resized`, `error`, `owners`, `branch`, `cwd`, `cmd`, `wt.*`).
- Endpoint cấp bởi `PtyHost::endpoint` (`apps/shell/src/pty.rs:273-287`): `ws://127.0.0.1:{port}/pty` + protocol (`apps/shell/src/pty.rs:360`).

### 1.2 Backpressure

| Tầng | Ngưỡng | Nơi |
|---|---|---|
| Credit PTY đọc | 256 KiB đang xử lý mỗi pane | `PTY/flow.rs:5`, `Gate::acquire` `PTY/flow.rs:49-61` |
| Socket chậm | `unsent` > 512 KiB thì giữ gate, < 128 KiB thì thả (hysteresis) | `PTY/flow.rs:3-4`, `Meter::queued/sent` `PTY/flow.rs:128-152` |
| Backlog mỗi kết nối | > 8 MiB output thì đóng `4001 overflow` | `PTY/flow.rs:7`, `PTY/hub/mod.rs:228-234` |
| Input vào | 2 MiB đang chờ (semaphore) | `PTY/flow.rs:8`, `PTY/ws.rs:92-105` |
| Input lúc đang spawn | queue 4 MiB, quá thì bỏ binary | `PTY/hub/mod.rs:24`, `PTY/hub/mod.rs:111-122` |
| Ghi PTY | queue 4 MiB, đầy thì bỏ input + log | `PTY/session.rs:13`, `PTY/hub/frames.rs:20-23` |

Chỉ kết nối `own` hoặc đang giữ quyền gõ mới gắn `Meter` vào `Gate` của pane (`PTY/hub/viewers.rs:118-129`). Viewer `view` chậm không làm chậm PTY, nó bị đóng 4001 khi backlog > 8 MiB.

Client web **không có credit / ack** (`WS/lib/ptyClient.ts`, không có kênh ack); xterm.js tự xếp hàng `write`. Input lớn cắt 64 KiB (`WS/lib/ptyClient.ts:15`).

### 1.3 Replay, reattach, multi-viewer

- Ring 256 KiB (`PTY/ring.rs:1`); snapshot bỏ byte UTF-8 nối tiếp dở dang ở đầu khi đã tràn (`PTY/ring.rs:57-66`).
- `attach` gửi theo thứ tự: `ready {replay}`, `resized` (chỉ `view`), `cwd`, **ring snapshot**, `branch`, `exit` (`PTY/hub/spawn.rs:92-135`). Attach `own` mới thay `own` cũ, cũ nhận close `4000 replaced` (`PTY/hub/spawn.rs:128-130`, `PTY/hub/viewers.rs:58-81`).
- Quyền gõ / cỡ PTY: owner hiện tại quyết định cỡ; viewer khác `resize` chỉ ghi nhớ (`PTY/hub/viewers.rs:93-105`); `claim` lấy quyền và fit theo cỡ của mình (`PTY/hub/viewers.rs:83-91`). Owner rời thì chuyển cho `own` còn sống khác (`PTY/hub/viewers.rs:47-54`).
- Client web: close `4001` thì `reattach()` max 5 lần trong 30 s, chèn `ESC c` vào output trước replay (`WS/lib/ptyClient.ts:16`, `WS/lib/ptyClient.ts:128-139`). Code khác: pane báo `disconnected`, user bấm reconnect. `resized` từ client khác đánh dấu `resizedByOther`, phím thật kế tiếp gửi `claim` (`WS/lib/ptyClient.ts:114`, `WS/lib/ptyClient.ts:161`).
- Max 16 session sống (`PTY/hub/mod.rs:26`), session đã exit giữ 30 phút (`PTY/hub/mod.rs:27`).
- Điện thoại: `RM/pty_bridge.rs` attach `mode:"view"` không cỡ (`RM/pty_bridge.rs:246`), gom output 30 ms / 256 KiB (`RM/pty_bridge.rs:21-22`), dựng terminal ảo `vt100` (scrollback 2000, snapshot max 512 KiB, `RM/pty_vt.rs:3-4`) để gửi `pty.snapshot` khi mới vào và sau mỗi `resized` (`RM/pty_bridge.rs:146-152`, `RM/pty_bridge.rs:201-216`).

### 1.4 Tính năng terminal user đang có

| # | Tính năng | Hành vi hiện tại | Nơi |
|---|---|---|---|
| F1 | Emulator | xterm.js 6.0.0, addon fit 0.11, search 0.16, unicode-graphemes 0.4, webgl 0.19 | `apps/web/package.json:57-61` |
| F2 | Option khởi tạo | scrollback 3000, `cursorStyle:'bar'`, blink chỉ khi focus, lineHeight 1.25, `minimumContrastRatio 4.5`, `macOptionClickForcesSelection`, smoothScroll 0 | `TP:190-215`, `WS/lib/termBuffer.ts:1`, blink `TP:242-248` |
| F3 | Unicode | grapheme 15 (sửa con trỏ lệch khi output tiếng Việt NFD) | `TP:218-220` |
| F4 | Theme | 16 ANSI = `--ccm-ansi-0..15`; bg `--ccm-well` (Galaxy trong suốt khi `skyWell`); fg `--ccm-well-ink`; cursor `--ccm-accent`; selection `--ccm-well-selection`; đổi theme áp ngay | `WS/composables/term/useTermView.ts:13`, `:42-64`, `:153-161` |
| F5 | Font | 14 họ code (`CODE_FONTS`), stack có Nerd Font; font và cỡ toàn cục, không theo pane; không ligature | `apps/web/src/core/lib/fonts.ts:23-37`, `:79`; `apps/web/src/style.css:569-572` |
| F6 | Zoom chữ | Ctrl+wheel trong vùng code, Ctrl/Cmd+Alt `=`/`-`/`0` | `WS/composables/useWheelZoom.ts:8-16`, `:31-37` |
| F7 | Link file / URL | `LINK_RE` (http, file://, path Windows / tuyệt đối / tương đối + `:line[:col]` hoặc `(line,col)`); nối dòng soft-wrap và URL bị CLI cắt cứng (slack 8 cột, max 64 hàng, bỏ viền box); Ctrl/Cmd+click; hover có preview + diff | `FL:14-47`, `FL:175-205`, `FL:271`, `FL:305-338`; `WS/composables/term/useTermLinks.ts:44-47`, `:96-106` |
| F8 | OSC 8 | Ctrl/Cmd+click mở http(s); nhớ 50 URI gần nhất để nối khi copy | `TP:207-214`, `useTermLinks.ts:10`, `:91` |
| F9 | Mở link | URL ngoài: trình duyệt hệ thống; loopback: tab browser trong workspace; `.html`: tab browser (Shift: mở source); path khác: `openFile(path, line)` | `WS/composables/view/useWorkspaceOpeners.ts:74-86` |
| F10 | Shell marks | OSC 633 / 133 (A, B, C, D, E có nonce `si`), chỉ normal buffer; max 500 lệnh; gutter tick / chéo; menu: copy lệnh, copy output, đưa vào agent (max 4000 ký tự, đã che secret), chạy lại; nhảy lệnh Ctrl/Cmd+Up/Down; replay 1 500 ms không báo | `WS/lib/shellMarks.ts:12`, `:27-50`, `:77-173`, `:194-212`; `WS/composables/useShellMarks.ts:36`, `:57-68`, `:147-192`, `:230-237` |
| F11 | Lệnh xong (server) | `cmd end` → toast / thông báo OS theo setting | `PTY/marks.rs`, `apps/web/src/features/shellDone/useShellDone.ts:41-78` |
| F12 | Lịch sử lệnh | lệnh tin cậy vào `addCmdHistory`; Ctrl+R mở picker | `WS/composables/term/useTermShell.ts:66-71`, `WS/lib/workspaceKeys.ts:162` |
| F13 | Bookmarks | manual / error / server, max 50; Ctrl+Alt+M bật tắt, Ctrl+Alt+Up/Down nhảy; dải màu 10% | `WS/lib/termBookmarks.ts:3`, `WS/lib/workspaceKeys.ts:154-161`, `WS/composables/useTermBookmarks.ts:51-69` |
| F14 | Problems | quét theo yêu cầu 5 000 dòng logic cuối, max 1 000 lỗi; tsc, ESLint, Dart, Kotlin, gcc, pytest, Vitest, Node stack | `WS/lib/terminalProblems.ts` (regex `PROMPT` dòng 10, Dart dòng 100-109) |
| F15 | Find trong pane | regex + phân biệt hoa thường, đếm kết quả, max 1 000 highlight; Cmd+F (mac), Ctrl+Shift+F (khác) | `WS/components/TermFind.vue:15-70`, `TP:254-256` |
| F16 | Tìm mọi pane | max 500 kết quả, 5 000 hàng mỗi pane, debounce 200 ms, chạy lúc idle | `TSR/search.ts:1-11`, `:64`, `:158`; `TSR/registry.ts` |
| F17 | Copy | Ctrl/Cmd+C khi có chọn: copy text đã nối link rồi bỏ chọn, không chọn thì gửi ^C; không copy-on-select | `WS/composables/term/useTermKeys.ts:78-82`, `useTermLinks.ts:58-70` |
| F18 | Paste | Ctrl/Cmd+V; pane agent có ảnh trong clipboard thì gửi phím paste ảnh của agent; bracketed paste theo mode | `useTermKeys.ts:72-87`, `WS/composables/term/useTermAttach.ts:131-148` |
| F19 | Kéo thả | file OS / Explorer / ảnh web: pane agent vào khay đính kèm, shell gõ path | `useTermAttach.ts:79-129` |
| F20 | Chuột | mouse report qua `onBinary`; Shift-drag (Win) / Option-drag (mac) ép chọn trong app bắt chuột; chuột phải trên link copy cả link | `TP:202-203`, `TP:240`, `useTermLinks.ts:85-89` |
| F21 | OSC 52 | chỉ ghi clipboard, max 1 000 000 ký tự, bỏ yêu cầu đọc `?` | `useTermLinks.ts:73-83` |
| F22 | OSC cwd | OSC 7 và OSC 9 dạng Windows Terminal → gửi `cwd` lên host khi đổi | `TP:227-235`, `WS/lib/shellCwd.ts:24` |
| F23 | Bell, title | không xử lý (không `onBell`, không `onTitleChange`) | rg không thấy trong `apps/web/src` |
| F24 | IME | vá textarea: `insertReplacementText`, `insertText` bị rơi, đồng bộ textarea khi Backspace | `WS/lib/termIme.ts:6-92`, gắn `TP:223` |
| F25 | Phím | Shift+Enter / Ctrl+Enter gửi LF ở pane agent; pane ngủ chỉ nhận Enter; phím thật gửi `claim` | `WS/lib/termKeys.ts:7-10`, `useTermKeys.ts:29-90` |
| F26 | Click-menu | đọc các hàng màn hình (`translateToString(true)`) + con trỏ, throttle 100 ms (ẩn 1 000 ms), chỉ nhận menu `confident`; bấm hàng menu thành gửi phím | `CM/composables/useTermMenu.ts:37-38`, `:54-62`; `CM/lib/termMenu.ts:107-191`; `CM/lib/termMenuKeys.ts`; `CM/composables/useTermMenuMouse.ts` |
| F27 | Inbox | gộp menu đang chờ của mọi pane vào Inbox (menu severity 0) | `CM/lib/inbox.ts:6`, `WS/composables/term/useTermClickMenu.ts:24-28` |
| F28 | Snapshot text | đọc các hàng tới con trỏ, chỉ trong RAM; dùng cho `PaneOverview` (Ctrl+Tab; Mission Control không còn trong next, X20) và Telegram `tail` | `WS/lib/paneSnapshots.ts:1-22`, `WS/composables/term/useTermFind.ts:26-36` |
| F29 | Pane ẩn | gom output max 2 MiB, flush 1 s, flush sớm khi có câu hỏi cần trả lời (DA, DSR, DECRQM, OSC `?`, kitty) | `WS/lib/termBuffer.ts:1-8` |
| F30 | WebGL LRU | giữ max 4 context WebGL cho pane đang hiện, pane ẩn lâu nhất bị thả; lỗi thì DOM renderer | `WS/lib/webglLru.ts:1`, `useTermView.ts:70-76` |
| F31 | Resize | ResizeObserver debounce 150 ms; thu nhỏ normal buffer thì gửi `resize` trước, `fit` sau 100 ms | `useTermView.ts:103-141` |
| F32 | Quick shell | Ctrl+\` mở terminal phụ, cùng option, WebGL riêng | `WS/components/DropTerminal.vue:51-67`, `:196-208` |

---

## 2. `term-core` (Rust, dùng chung)

### 2.1 Vị trí và crate

```
apps/core/crates/term-proto   type serde cho giao thức PTY + OscScanner (dời từ core-pty/marks.rs)
apps/core/crates/term-core    client PTY WS + model headless + bộ phân tích
apps/core/crates/term-core/tests/fixtures/{bytes,expect}
```

`core-pty` và `term-core` cùng dùng `term-proto`, để 2 đầu không lệch type. `RM/pty_bridge.rs` giữ nguyên tới P12 (điện thoại không đổi hành vi, mục 9 câu hỏi Q4).

### 2.2 Client PTY WS

| Việc | Quy định |
|---|---|
| Kết nối | `tokio-tungstenite` 0.30 (đã dùng ở `apps/shell/Cargo.toml:49`), header `origin: orrery-native://app` (thêm vào `origins` của `init`, `apps/shell/src/pty.rs:311`), subprotocol từ `PtyHost::endpoint`. Một WS mỗi pane như web |
| spawn / attach | `spawn` với đủ field `PtyClientMessage` hiện có; `attach` mặc định `own`, có tham số `view` cho `PaneOverview` xem trước |
| resize | debounce 150 ms phía UI; term-core gửi ngay; khi `resized` từ client khác thì đặt `resized_by_other`, phím thật kế tiếp gửi `claim` trước |
| kill / cwd / owners / wt.* | giữ nguyên ngữ nghĩa; `owners`, `wt.*` dùng socket ngắn như `ptyClient.request` |
| Input | cắt khối 64 KiB; bounded channel 2 MiB phía client (khớp `INBOUND_MAX`) |
| Close 4001 | reattach max 5 lần / 30 s, trước replay đưa `ESC c` vào model và renderer (giống `ptyClient.ts:128-139`) |
| Close khác / mất mạng | trạng thái `Disconnected`, giữ màn cuối, user bấm reconnect hoặc host-core gọi `reattach` khi `orrery-core` khởi động lại. **Không** tự gắn lại terminal sau sleep / wake của máy (R3 C7): pane mất kết nối sau khi máy ngủ dậy thì ở `Disconnected`, user bấm reconnect |
| Gắn lại sau crash app (X1) `[chờ chủ nhân: C10/C22 mâu thuẫn, đã hỏi]` | Process app chết thì `orrery-core` vào `detached` và giữ session `CCM_PTY_GRACE` (SPEC-00 mục 2.4). App mở lại: `host-core` đọc **`pty-session.json`** (chỉ `orrery-core` ghi, 0600; `instance.json` là file của `core-instance`, không chứa token PTY; Y2), kiểm `proto` khớp `term-proto` và `channel` (**không gắn chéo kênh** Preview / bản chính, R3 C23: `channel` khác xử lý như `proto` lệch), `adopt` bằng token đó, rồi `term-core` mở WS mới cho từng pane đã lưu trong `ccm.workspace.panes` và gửi `attach {id, mode: own}`; server trả `ready {replay: true}` + ring 256 KiB; renderer reset (`ESC c`) trước replay như reattach 4001. Session đã mất (hết hạn), `proto` lệch hoặc `channel` khác (host gửi `stop` cho session cũ, đóng hết terminal cũ) thì pane khôi phục theo `ccm.workspace.restoreMode` (`claude --resume`) như hôm nay; `term-proto` có hằng `PROTO_VERSION` dùng cho `adopt {proto_version}` |
| Backpressure phía client | không cần ack mới: term-core ngừng đọc socket khi queue chờ renderer > 4 MiB; TCP đầy làm `Meter` của server giữ `Gate` (512 KiB) và PTY ngừng đọc. Với `view` thì không có đường này (server đóng 4001 sau 8 MiB), nên `view` phải đọc liên tục và bỏ khung vẽ chứ không bỏ byte |

### 2.3 Chọn parser cho model headless

| Tiêu chí | `vt100` 0.16 (đang dùng cho điện thoại) | `alacritty_terminal` 0.26 headless |
|---|---|---|
| Reflow khi đổi cỡ | Không: `set_size` cắt / thêm hàng (`RM/pty_vt.rs:29-44` phải tự đẩy hàng vào scrollback) | Có, giống xterm.js và gần SwiftTerm |
| OSC 8 hyperlink | Không giữ trong cell (chưa kiểm bản 0.16) | `Cell` có hyperlink |
| OSC 52, title, bell, câu trả lời DA/DSR | Không có event | `EventListener`: `ClipboardStore`, `Title`, `Bell`, `PtyWrite` |
| Tìm trong scrollback | Phải tự viết trên `contents()` | `RegexSearch` + `Term::search_next` có sẵn |
| Grapheme, wide char | Có cơ bản | Có, cùng engine với renderer Windows |
| Synchronized update (DEC 2026) | Không | `vte::ansi::Processor` có, kèm timeout |
| Bộ nhớ | Nhẹ | `Cell` khoảng 24 byte (ước lượng, đo ở S1) |
| Windows | Phải chạy 2 emulator | Dùng chung `Term` với renderer |

**Chọn `alacritty_terminal` 0.26.** Lý do chính: Windows chỉ cần 1 emulator cho mỗi pane (tiết kiệm RAM, không lệch giữa vẽ và phân tích), reflow cho đúng vị trí mark / link sau resize, và có sẵn search + event. `vt100` giữ cho điện thoại.

Scrollback mặc định 3 000 dòng (giữ như `TERM_SCROLLBACK`). Ngân sách RAM model: 3 000 dòng x 160 cột x 24 byte ≈ 11 MiB một pane khi đầy (ước lượng; `Grid` cấp hàng dần). 6 pane ≈ 66 MiB, là khoản lớn nhất trong ngân sách UI của C15, phải đo ở S1 / S2. Định nghĩa RAM C15 (process app gồm host + UI, cộng webview do app tạo, không tính `orrery-core`) và ngưỡng (R3 C11: A ≤ 350 MB) chỉ ghi ở SPEC-09 (X7); spec này chỉ cấp ngân sách terminal: Windows ≤ 15 MiB / pane, mac ≤ 20 MiB / pane.

### 2.4 Kiến trúc trong process

```
            ┌─ term-core::PaneHandle (1 mỗi pane) ─────────────────────────────┐
WS task ───▶│ io thread: bytes ─▶ OscPreScan ─▶ Processor.advance(LineCounted<Term>)│
(tokio)     │                    │ marks, cwd, OSC8 log, OSC52                     │
            │                    └─▶ ByteTap (chỉ mac): đẩy byte gốc cho SwiftTerm │
            │ analysis worker (1 thread chung, hàng đợi ưu tiên):                   │
            │   menu (100 ms / 1 s), links (hàng đang hiện), problems, search       │
            └──────────────────────────────▲───────────────────────────────────────┘
                     events (TermEvent) ───┘ tới core-vm / UI
```

- `Term` bọc trong `Arc<FairMutex<..>>`. IO thread giữ lock theo từng khối max 64 KiB rồi nhả, để renderer Windows và worker phân tích không đói.
- **`LineCounted<Term>`**: wrapper cài `vte::ansi::Handler`, chuyển mọi hàm sang `Term` và đếm số dòng bị đẩy khỏi màn (linefeed ở đáy vùng cuộn, `scroll_up`). Có bộ đếm này thì mọi neo (mark, bookmark, kết quả tìm) là "dòng tuyệt đối" ổn định khi scrollback bị cắt; neo nhỏ hơn `total_scrolled - history_size` là đã mất. `alacritty_terminal` không có marker như xterm (chưa kiểm phiên bản sau 0.26), nên đây là việc phải làm, đo chi phí ở WP-03.3.
- **OscPreScan**: `OscScanner` từ `PTY/marks.rs:27-112` mở rộng thêm OSC 7, OSC 9 dạng path, OSC 8, OSC 52. Khi gặp mark, cắt khối byte tại cuối chuỗi OSC, `advance` phần trước, đọc vị trí con trỏ rồi mới ghi neo; nhờ vậy mark nằm đúng dòng.
- Worker phân tích **không bao giờ giữ lock quá 1 ms**: lấy bản sao các hàng cần (màn hình hoặc 500 dòng mỗi lượt cho search / problems) rồi nhả lock, chạy regex ngoài lock.
- Side effect (clipboard OSC 52, gửi `cwd`, thông báo) chỉ phát từ term-core. Câu trả lời giao thức (DA, DSR, DECRQM...): Windows lấy từ `Event::PtyWrite` của `Term` dùng chung; mac lấy từ SwiftTerm (SwiftTerm tự gửi qua delegate `send`), `Term` headless trên mac **bỏ `PtyWrite`** để không trả lời 2 lần.

### 2.5 API Rust (phác thảo)

```rust
pub struct PaneId(pub u64);

pub enum Launch {
    Spawn(SpawnSpec),
    Attach { id: String, mode: AttachMode },
}

pub trait TermSink: Send + Sync {
    fn bytes(&self, pane: PaneId, data: &[u8]);
    fn event(&self, pane: PaneId, ev: TermEvent);
}

pub struct TermHub { }

impl TermHub {
    pub fn new(endpoint: Endpoint, sink: Arc<dyn TermSink>, cfg: TermConfig) -> Self { todo!() }
    pub fn open(&self, launch: Launch, cols: u16, rows: u16, opts: PaneOpts) -> PaneId { todo!() }
    pub fn input(&self, pane: PaneId, data: &[u8]) { todo!() }
    pub fn paste(&self, pane: PaneId, text: &str) { todo!() }
    pub fn resize(&self, pane: PaneId, cols: u16, rows: u16) { todo!() }
    pub fn set_visible(&self, pane: PaneId, visible: bool) { todo!() }
    pub fn kill(&self, pane: PaneId) { todo!() }
    pub fn detach(&self, pane: PaneId) { todo!() }
    pub fn term(&self, pane: PaneId) -> Option<Arc<FairMutex<Term<Listener>>>> { todo!() }
    pub fn link_at(&self, pane: PaneId, line: i64, col: u16) -> Option<Link> { todo!() }
    pub fn selection_text(&self, pane: PaneId, sel: SelRange) -> String { todo!() }
    pub fn snapshot_text(&self, pane: PaneId, rows: usize) -> String { todo!() }
    pub fn search(&self, q: SearchQuery, panes: &[PaneId]) -> SearchTicket { todo!() }
    pub fn scan_problems(&self, pane: PaneId, cwd: &Path) -> Vec<Problem> { todo!() }
    pub fn menu_keys(&self, pane: PaneId, pick: MenuPick) -> Vec<u8> { todo!() }
    pub fn command_output(&self, pane: PaneId, cmd: CmdId) -> Option<String> { todo!() }
}

pub enum TermEvent {
    Ready { id: String, preset: Preset, pid: u32, cwd: String, replay: bool, si: Option<String> },
    Resized { cols: u16, rows: u16, by_other: bool },
    Exit { code: Option<i64> },
    Gone,
    Disconnected { code: Option<u16> },
    Branch(Option<String>),
    Cwd(Option<String>),
    Cmd(CmdPhase),
    Menu(Option<TermMenu>),
    Marks(MarksDelta),
    Links { rows: Range<i64>, links: Vec<Link> },
    SearchResults(SearchTicket, Vec<SearchHit>, bool),
    Clipboard(String),
    Damage,
}
```

- `TermSink::bytes` chỉ có trên mac (đường nóng, mục 4.2). Windows không cần vì renderer đọc thẳng `Term`.
- `Damage` gộp: tối đa 1 event mỗi 4 ms mỗi pane, renderer tự đọc `Term::damage()`.
- `snapshot_text` thay `paneSnapshots.ts`: các hàng tới hàng con trỏ, bỏ hàng trống cuối (`WS/lib/paneSnapshots.ts:4-8`), dùng cho Telegram `tail`, `PaneOverview`, MCP (che secret ở host như hôm nay).

### 2.6 Bộ phân tích

| Module | Nguồn TS port | Đầu vào | Khi chạy | Ghi chú |
|---|---|---|---|---|
| `menu` | `CM/lib/termMenu.ts` (191 dòng), `termMenuQuestion.ts`, `termMenuKeys.ts`, `termMenuHit.ts` | hàng màn hình dạng `translateToString(true)` + con trỏ | damage + throttle 100 ms (ẩn 1 000 ms), chỉ khi ở đáy scrollback, preset claude / codex, setting `clickMenu` bật | chỉ phát menu `confident`; regex dùng crate `regex` (có Unicode); `menu_keys` thay `planMenuKeys` |
| `marks` | `WS/lib/shellMarks.ts` | OSC 633 / 133 từ prescan + neo dòng | mỗi khối byte | max 500 lệnh, nonce `si`, replay 1 500 ms không báo, `output_prompt` max 4 000 ký tự (che secret qua `ui-base::secret_mask`, bản Rust của `packages/shared/src/secretMask.ts`, X2) |
| `bookmarks` | `WS/lib/termBookmarks.ts` | neo dòng | lệnh user, lệnh lỗi, server dev | max 50, mất khi neo rời scrollback |
| `links` | `FL` | dòng logic (nối soft-wrap + URL cắt cứng) | hàng đang hiện, khi damage hoặc cuộn; cache theo hash dòng | giữ đúng `LINK_RE`, `fileTarget`, `KNOWN_EXT`, slack 8, max 64 hàng; OSC 8 lấy từ cell hyperlink + log 50 URI |
| `copy` | `FL:146`, `FL:237-248` | Windows: vùng chọn trên `Term` dùng chung; mac: chuỗi đã chọn từ SwiftTerm | khi copy | Windows `selection_text`; mac `join_wrapped_links(text)` thuần (mục 4.5) |
| `problems` | `WS/lib/terminalProblems.ts` | 5 000 dòng logic cuối | khi user bấm | max 1 000 |
| `search` | `TSR/search.ts`, find của `TermFind.vue` | scrollback | khi gõ, debounce 200 ms | 1 pane: `RegexSearch` của alacritty, max 1 000 highlight; mọi pane: max 500 kết quả, 5 000 hàng mỗi pane, chạy từng pane, huỷ khi query đổi |
| `cwd` | `WS/lib/shellCwd.ts` | OSC 7, OSC 9 | prescan | gửi `{t:"cwd"}` khi đổi |
| `hidden` | `WS/lib/termBuffer.ts` | byte | chỉ mac khi pane ẩn | gom max 2 MiB / 1 s, flush sớm khi gặp `REPLY_WANTED` (`termBuffer.ts:7`) |
| `keys` | `WS/lib/termKeys.ts` | phím | mỗi phím | `newline_for(preset, mods)`; Windows thêm bộ mã hoá phím và chuột (mục 3.6) |

Port theo L1 golden vector của `PLAN-native-ui.md` mục 7: script xuất input / output từ `termMenu.test.ts`, `shellMarks.test.ts`, `terminalProblems.test.ts`, `fileLinks.test.ts`, `search.test.ts`, `termBookmarks.test.ts`, `termBuffer.test.ts` ra JSON; test Rust đọc cùng JSON.

### 2.7 Không làm chậm đường vẽ

- IO thread mỗi pane chỉ làm: prescan (quét `0x1b` bằng `memchr`), `advance`, đếm dòng. Đo ở S1: thêm ≤ 10% thời gian so với `advance` thuần.
- Worker phân tích dùng 1 thread chung với hàng đợi ưu tiên: pane đang focus > pane hiện > pane ẩn. Mỗi job có ngân sách 2 ms; quá thì chia (search, problems) hoặc bỏ lượt (menu, link chạy lại ở damage sau).
- Thread phân tích chạy priority thấp hơn thread UI (Windows `THREAD_PRIORITY_BELOW_NORMAL`, mac QoS `.utility`).
- Khi cửa sổ ẩn: menu chạy 1 000 ms / lượt như hôm nay (vì Inbox cần), link và search dừng.

### 2.8 Test bằng fixture byte dùng chung

- `tests/fixtures/bytes/<case>.bin` + `<case>.json` (`cols`, `rows`, danh sách bước `feed` / `resize` theo offset, preset, `si`).
- Kỳ vọng `tests/fixtures/expect/<case>/`: `screen.txt` (màn cuối), `grid.json` (từng cell: chữ, fg, bg, cờ), `menu.json`, `marks.json`, `links.json`, `problems.json`, `snapshot.txt`.
- Ghi fixture: bin `term-record` nối vào PTY WS dưới dạng `view`, ghi byte + thời điểm, dùng cho Claude Code, Codex, vim, htop, `ls --color`, PowerShell + PSReadLine, tsc lỗi, OSC 8 / 52 / 633.
- 41 fixture click-menu dạng text (`CM/lib/__fixtures__/term-menu/*.txt` + `.cursor.json`) dùng thẳng cho `menu`; thêm bản `.bin` ghi lại cho 10 case chính để test cả đường byte tới hàng màn hình.

---

## 3. Renderer Windows (GPUI)

### 3.1 Vendor hay tự viết

| Cách | Đánh giá |
|---|---|
| `gpui-terminal` 0.1.0 / `gpui_xterm` 0.1.1 | Pin `gpui` 0.2.2 (crates.io, 22/10/2025), lệch với rev Zed ta pin; nhỏ, ít người dùng. License chưa kiểm |
| Copy `terminal_view` của Zed | Crate terminal của Zed theo GPL-3.0 (chưa kiểm lại ở rev pin); không copy code vào Orrery, chỉ đọc để hiểu cách làm |
| Tự viết `TerminalElement` trên GPUI | Khoảng 1 500 đến 2 500 dòng; kiểm soát được damage, IME, theme |

**Chọn tự viết**, đọc tham khảo kiến trúc Zed (element tự vẽ, `paint_quad` nền, `ShapedLine` theo hàng). Nếu license `gpui-terminal` cho phép thì lấy riêng phần mã hoá phím / chuột sau khi review.

### 3.2 Vẽ grid

- `TerminalElement` cài `gpui::Element`: `prepaint` đọc `Term` dưới lock (chỉ copy hàng đang hiện ra `Vec<RowCells>`, nhả lock ngay), `paint` vẽ:
  1. Nền: gộp cell liền nhau cùng màu nền thành 1 quad mỗi đoạn.
  2. Chữ: gộp cell cùng style (fg, bold, italic, underline) thành run, `window.text_system().shape_line` một lần mỗi hàng; cell wide (`Flags::WIDE_CHAR`) chiếm 2 cột, bỏ `WIDE_CHAR_SPACER`.
  3. Gạch chân, gạch ngang, link hover, highlight tìm, dải bookmark, gutter mark.
  4. Con trỏ, vùng chọn, chữ IME đang soạn.
- **Damage**: `Term::damage()` trả `Full` hoặc danh sách dòng; cache `ShapedLine` theo hàng, khoá bằng hash (nội dung + style + theme + font). Hàng không damage dùng lại cache; `reset_damage()` sau mỗi frame. Cuộn scrollback dịch chỉ số cache, không shape lại.
- Glyph: GPUI có atlas glyph chung theo cửa sổ (DirectWrite raster) nên không cần cache glyph riêng; ta chỉ cache dòng đã shape. Max 2 000 dòng cache mỗi pane, LRU.
- Synchronized update (DEC 2026): không vẽ khi `Processor` đang trong khối đồng bộ, tối đa theo timeout của `Processor`.
- Khung hình: chỉ `cx.notify()` khi có `Damage` hoặc thay đổi con trỏ / chọn; max 1 frame mỗi vsync; không timer vẽ khi đứng yên.

### 3.3 Font

- Font lấy từ setting code font (`fonts.ts:23-37`), bundle theo C5. Fallback: font user chọn → Nerd Font bundle → `Cascadia Mono` → `Consolas` → `Segoe UI Emoji` (emoji màu) → `Segoe UI Symbol`. Danh sách fallback để trong `term-core::font` để mac dùng cùng thứ tự (đổi tên font hệ thống).
- **Tắt ligature** (feature `calt`, `liga` = 0) để giống bản web (`style.css:569-572`).
- Cell size: đo advance của `M` + lineHeight 1.25, làm tròn theo pixel thiết bị; đổi DPI thì tính lại và gửi `resize`.
- Zoom chữ: giữ phím F6, cỡ toàn cục; đổi cỡ thì xoá cache dòng và gửi `resize`.

### 3.4 Con trỏ, chọn, cuộn, resize

- Con trỏ bar, nhấp nháy chỉ khi pane focus (F2); `Term` ẩn con trỏ (`?25l`) thì không vẽ. Pane mất focus: viền rỗng.
- Chọn: `alacritty_terminal::selection` (kéo: Simple, double click: Semantic, triple: Lines, Alt+kéo: Block). Shift-drag ép chọn khi app bắt chuột (F20). Copy qua `term-core::selection_text` (nối link).
- Cuộn: wheel → `scroll_display`; app bật mouse mode thì gửi report wheel; alt screen không mouse mode thì gửi mũi tên (alternate scroll). Ctrl+wheel là zoom (F6). Tốc độ: 3 dòng mỗi nấc, touchpad theo pixel cộng dồn.
- Resize: debounce 150 ms, thu nhỏ normal buffer thì `resize` ngay rồi vẽ lại sau 100 ms như F31; `Term::resize` chạy trên IO thread qua lệnh, không chạy trong `paint`.

### 3.5 IME và bộ gõ tiếng Việt

- GPUI Windows xử lý IME qua `WM_IME_*` (IMM32) trong `platform/windows/events.rs` theo source gpui 0.2.x (docs.rs); rev Zed đang pin có thể khác (chưa kiểm). TSF đầy đủ chưa có.
- `TerminalElement` cài `EntityInputHandler`: `replace_and_mark_text_in_range` lưu chữ đang soạn và vẽ tại con trỏ; `replace_text_in_range` gửi chữ chốt vào PTY; `bounds_for_range` trả hình chữ nhật cell con trỏ (để cửa sổ candidate nằm đúng chỗ); `unmark_text` khi mất focus thì **chốt** chữ đang soạn chứ không huỷ.
- Lỗi đã biết cần kiểm ở S3 (R0-digest mục 7): huỷ composition khi mất focus, cửa sổ candidate lệch, rect sai. Zed đã sửa thứ tự xử lý chuỗi kết quả (commit "Fix Windows IME composition string being displayed incorrectly (#46545)"), phải xác nhận rev pin có bản sửa.
- **Unikey / EVKey không phải IME**: chúng hook bàn phím và gửi Backspace + ký tự Unicode (`SendInput`), hoặc dùng clipboard tuỳ chế độ. Terminal phải: Backspace → `0x7f`; `WM_CHAR` Unicode (cả surrogate pair) → UTF-8; không gộp / bỏ phím gửi dồn nhanh. S3 thử cả 2 chế độ gửi phím của Unikey.
- Vá `termIme.ts` (textarea của trình duyệt) không cần trên native.

### 3.6 Phím và chuột

- Bộ mã hoá phím trong `term-core::keys` (dùng chung cho Windows; mac chỉ dùng phần policy): theo mode `Term` (app cursor, app keypad, bracketed paste, kitty keyboard nếu bật sau này). Ctrl+chữ → C0, Alt → tiền tố ESC, F1 đến F12, Home / End / PgUp / PgDn theo xterm.
- Policy giữ nguyên F25: LF cho Shift+Enter / Ctrl+Enter ở pane agent; Ctrl+C có chọn thì copy; Ctrl+V paste (ảnh cho agent); Ctrl+Shift+F find; Ctrl+Alt+M / Up / Down bookmark; Ctrl+Up/Down nhảy lệnh; Ctrl+R lịch sử; Ctrl+Shift+K để palette; pane ngủ chỉ nhận Enter; phím thật gọi `claim` khi cần.
- Chuột: mã hoá X10, normal, SGR 1006, chế độ 1000 / 1002 / 1003 theo `TermMode`; report không chạy khi đang ép chọn.
- `PSEUDOCONSOLE_WIN32_INPUT_MODE` (`PTY/pty_win.rs:158`): ConPTY sẽ hỏi chế độ `?9001`; `alacritty_terminal` không hỗ trợ nên ConPTY dùng VT input như hôm nay với xterm.js (chưa kiểm xterm.js 6 có trả lời `?9001` không). S1 kiểm Ctrl+Space, Ctrl+Backspace, Alt+chữ trong PowerShell.

### 3.7 Theme

`term-core::palette::TermPalette` dựng từ token theme của `ui-base::theme` (SPEC-04 xuất, 22 theme + 4 alias), dùng cho cả 2 nền tảng; `term-core` không đọc `core-vm` (X2):

| Trường | Token |
|---|---|
| `ansi[0..16]` | `--ccm-ansi-0` .. `--ccm-ansi-15` |
| `bg` | `--ccm-well` (alpha 0 khi Galaxy bật `skyWell`) |
| `fg` | `--ccm-well-ink` |
| `cursor`, `cursor_text` | `--ccm-accent`, `--ccm-well` |
| `selection`, `selection_inactive` | `--ccm-well-selection` |
| `find_match`, `find_active` | `--ccm-well-selection`, `--ccm-ansi-3` (`TermFind.vue:22-34`) |
| `mark_ok`, `mark_fail` | `--ccm-ansi-10`, `--ccm-ansi-9` |

- Màu 256 và truecolor đi thẳng; 16 màu đầu lấy từ palette. Bold không đổi sang màu sáng (giống xterm mặc định, chưa kiểm cấu hình hiện tại).
- `minimum_contrast(fg, bg, 4.5)` viết 1 lần trong `term-core` (Windows dùng khi vẽ); mac đặt `minimumContrastRatio = 4.5` của SwiftTerm và chấp nhận lệch nhỏ (mục 5.3).
- Đổi theme: tạo palette mới, xoá cache dòng, vẽ lại 1 frame.

### 3.8 Nhiều pane, GPU, pane ẩn

- GPUI dùng 1 swapchain DX11 mỗi cửa sổ và atlas chung, nên không có giới hạn context kiểu WebGL; bỏ LRU `webglLru`. Chi phí mỗi pane chủ yếu ở RAM CPU (grid + cache dòng).
- Ngân sách: mỗi pane ≤ 15 MiB (model đầy 3 000 dòng + cache), 6 pane + khung ≤ ngân sách nhóm Workspace trong bảng ngân sách SPEC-09 (định nghĩa C15 duy nhất, X7). GPU memory đo qua `IDXGIAdapter3::QueryVideoMemoryInfo` ở S1.
- Pane ẩn (tab khác, cửa sổ thu nhỏ): IO thread vẫn `advance` (cần để câu trả lời DA / DSR đi ngay và model đúng); không `cx.notify`, không shape; khi hiện lại vẽ `Full` 1 lần.

---

## 4. Renderer macOS (SwiftTerm)

### 4.1 Nhúng SwiftTerm

- Dùng `TerminalView` (AppKit, `NSView`), **không dùng `LocalProcessTerminalView`** để SwiftTerm không tự mở PTY. Bọc trong `NSViewRepresentable` (`TermPaneView`).
- Subclass `OrreryTerminalView: TerminalView` để chặn `keyDown`, chuột, menu chuột phải; `terminalDelegate` là `TermBridge` (Swift).
- Đặt: `linkReporting = .none`, `enableOsc8Hyperlinks = false`, `copyOnSelect = .off`, `allowMouseReporting = true`, `optionAsMetaKey` theo setting (hiện chưa có setting, mặc định `false` để Option gõ ký tự đặc biệt; chưa kiểm hành vi web), `backspaceSendsControlH = false`. Tên property theo source `MacTerminalView.swift` nhánh main ngày 09/12/2026; khoá version ở S2.

### 4.2 Đường byte Rust → Swift

| Hướng | Kênh | Lý do |
|---|---|---|
| Output PTY (nóng) | C ABI: `orrery_term_set_byte_cb(ctx, cb)`, `cb(ctx, pane_id, ptr, len)` gọi trên IO thread Rust | tránh copy + `RustBuffer` của UniFFI cho mỗi khối; S2 đo cả 2 |
| Event (`TermEvent`) | UniFFI callback interface `TermEventSink`, hop `@MainActor` | tần suất thấp, cần type |
| Input, resize, lệnh | UniFFI hàm đồng bộ (`term_input(pane, bytes)`) | ít, không nóng |

- Swift nhận byte trên IO thread, copy vào `PaneFeed` (ring theo pane, khoá nhẹ), đánh dấu dirty. Trên main thread, `CADisplayLink` của view (macOS 14+) mỗi frame lấy hết byte của pane đang hiện và gọi `feed(byteArray:)` 1 lần, max 512 KiB mỗi frame mỗi pane để không giật; còn dư để frame sau. Display link **chỉ bật khi `PaneFeed` có dữ liệu** (IO thread đặt dirty thì đánh thức), tắt sau 1 frame rỗng; pane đứng yên không có vòng lặp 60 đến 120 Hz (R1A-34, C15 CPU khi ẩn).
- `PaneFeed` > 4 MiB thì báo Rust ngừng đọc WS (backpressure mục 2.2). Pane ẩn: Rust bật `hidden` (gom 2 MiB / 1 s, flush sớm khi có câu hỏi cần trả lời), Swift vẫn `feed` khi flush để SwiftTerm trả lời DA / DSR.
- SwiftTerm `send(source:data:)` (phím, câu trả lời giao thức, mouse report) → `term_input`. Phím đi qua policy `term-core::keys` trước (LF cho Shift+Enter ở pane agent, copy / paste, phím tắt).
- `sizeChanged(source:newCols:newRows:)` → `term_resize` (debounce 150 ms ở Rust). Headless `Term` trong Rust resize theo cỡ PTY thật (`resized`), không theo view.
- Delegate `clipboardCopy`, `requestOpenLink`, `setTerminalTitle`, `hostCurrentDirectoryUpdate`, `bell`: để trống. Clipboard OSC 52, cwd, link đều đến từ `term-core` (mục 2.4). Tên hàm delegate theo README SwiftTerm, chưa kiểm ở version khoá.

### 4.3 Theme, font

- `TermPalette` → `installColors([Color])` cho 16 màu, `nativeForegroundColor`, `nativeBackgroundColor` (Galaxy `skyWell`: `backgroundOpacity = 0`), `caretColor`, `caretTextColor`, `selectedTextBackgroundColor`.
- Font: `NSFont` từ font bundle cùng họ với Windows; `fallbackFonts` theo thứ tự `term-core::font` (đổi tên: `SF Mono`, `Menlo`, `Apple Color Emoji`). Ligature tắt (SwiftTerm vẽ theo cell, chưa kiểm có ligature hay không).
- Zoom chữ: đổi `font`, SwiftTerm tự tính cell và gọi `sizeChanged`.

### 4.4 IME macOS

- `TerminalView` cài `NSTextInputClient` (`setMarkedText`, `insertText`, `firstRect(forCharacterRange:actualRange:)`...). Bộ gõ Telex / VNI của macOS và các bộ gõ bên thứ 3 (EVKey mac, OpenKey) đi qua đường này. S3 kiểm: chữ soạn hiện tại con trỏ, candidate đúng vị trí, Cmd+Tab giữa lúc soạn không mất chữ.
- Bộ gõ dùng cơ chế gửi Backspace (OpenKey chế độ "gửi phím") thì Backspace → `0x7f` qua SwiftTerm, kiểm cùng S3.

### 4.5 Chọn, copy, link, decoration

- Chọn: dùng selection của SwiftTerm (vẽ native). Copy (Cmd+C, menu Edit): lấy **chuỗi đã chọn từ SwiftTerm** (không quy đổi toạ độ sang dòng tuyệt đối của `term-core`, vì 2 engine reflow khác nhau, sau resize sẽ copy sai đoạn, R1A-18), rồi chạy hàm thuần `term_core::copy::join_wrapped_links(text, osc8_log)` trên chuỗi đó để nối link bị wrap như Windows. Option-drag ép chọn khi app bắt chuột (F20).
- Link: Cmd+hover → đổi điểm chuột sang (hàng, cột) bằng hàm của SwiftTerm, hỏi `link_at`; vẽ gạch chân bằng lớp overlay `CALayer` trên view (không sửa buffer SwiftTerm). Click mở theo F9 qua `ui-api`.
- Gutter mark, dải bookmark, highlight tìm: overlay layer, vị trí tính từ dòng tuyệt đối của `term-core` trừ offset cuộn của SwiftTerm. Vì SwiftTerm và `alacritty_terminal` reflow khác nhau, sau resize vị trí có thể lệch: overlay kiểm hash nội dung hàng (term-core gửi kèm) và dò ±5 hàng; không khớp thì ẩn decoration đó tới khi có lệnh mới (mục 5.3).
- Find: thanh find native (SwiftUI), dùng kết quả `term-core::search`; tắt `findBarProvider` và `highlightsAllSearchMatches` của SwiftTerm. Nhảy tới kết quả: cuộn SwiftTerm theo dòng.

### 4.6 Hiệu năng nhiều pane

- Thử 2 đường vẽ ở S2: CoreGraphics mặc định và `setUseMetal(true)`. Mặc định chọn đường đạt ngưỡng S2 với RAM thấp hơn.
- Nếu dùng Metal: giữ max 4 view Metal cho pane đang hiện (giống `WEBGL_KEEP = 4`), pane ẩn lâu nhất chuyển về CoreGraphics hoặc bỏ drawable.
- Pane ẩn: view `isHidden = true`, display link dừng, byte gom ở Rust (mục 4.2).
- Mỗi pane trên mac có 2 bản model (SwiftTerm + `Term` headless). Ngân sách mac: ≤ 20 MiB mỗi pane khi đầy scrollback (X7; bản 1 ghi 25 MiB làm tổng vượt ngưỡng C15); quá thì giảm scrollback headless xuống bằng số dòng cần cho problems / search (vẫn 3 000) chứ không giảm của SwiftTerm.

---

## 5. Đồng nhất hành vi 2 nền tảng

### 5.1 Bộ fixture

Cùng `tests/fixtures/bytes/*` của mục 2.8, thêm `ui/<case>.json` mô tả thao tác (resize, cuộn, chọn, hover link, bật find). 30 case tối thiểu:

| Nhóm | Case |
|---|---|
| Cơ bản | `ls --color`, 256 màu, truecolor, bold / italic / underline / strike, wide CJK, emoji ZWJ, tiếng Việt NFC và NFD |
| TUI | vim (alt screen), htop, Claude Code idle / đang chạy / menu permission / ask-multi, Codex approval, `/tui fullscreen` có mouse |
| Shell | PowerShell + PSReadLine, zsh có OSC 633, lệnh lỗi exit 2, `cd` có OSC 7 |
| Link | path Windows `C:\a\b.ts:12:3`, path tương đối, URL cắt cứng trong box Ink, OSC 8 thụt lề |
| Resize | thu hẹp 120 → 60 cột có soft-wrap, tăng hàng, resize trong alt screen |
| Stream | replay ring sau `ESC c`, khối 64 KiB cắt giữa chuỗi UTF-8 và giữa OSC |

### 5.2 Test

1. **Grid parity (chính)**: dump grid từng cell (chữ, fg, bg, cờ bold / italic / underline / inverse, wide) sau mỗi bước. Windows dump từ `Term`; mac dump từ buffer SwiftTerm (`getCharData` / `terminalStateSnapshot`, tên hàm chưa kiểm). So 2 dump với `expect/<case>/grid.json` sinh từ `alacritty_terminal` headless. Phải khớp 100% trừ danh sách 5.3.
2. **Phân tích**: `menu.json`, `marks.json`, `links.json`, `problems.json`, `snapshot.txt` chạy trong `cargo test`, không cần UI (2 nền tảng dùng cùng code nên chỉ chạy 1 lần mỗi OS).
3. **Ảnh**: mỗi nền tảng so với ảnh chuẩn của chính nó (font DirectWrite và CoreText khác nhau nên không so ảnh chéo), ngưỡng lệch pixel ≤ 0,5% qua `ui-compare` (Windows) và swift-snapshot-testing (mac). Thêm trang HTML đặt 2 ảnh cạnh nhau để người duyệt mỗi cổng.
4. **E2E**: qua E2E bridge (SPEC-09): gõ, đọc text hàng, bấm menu, mở link, find; cùng script Node cho 2 app.

### 5.3 Khác biệt chấp nhận được

| Khác biệt | Lý do | Cách xử lý |
|---|---|---|
| Hình glyph, khoảng cách dòng lệch dưới 1 px | DirectWrite vs CoreText | không so ảnh chéo |
| Reflow sau resize khác ở hàng có wide char ở mép | 2 thuật toán reflow | grid parity bỏ qua case resize ở bước ngay sau resize; app vẽ lại thì phải khớp |
| Decoration (mark, bookmark) có thể ẩn trên mac sau resize | neo theo `term-core` | hiện lại ở lệnh kế tiếp |
| Tăng tương phản `minimumContrastRatio` | thuật toán SwiftTerm khác | lệch màu fg ≤ ΔE 3 |
| Màu chọn, con trỏ blink | API native | cùng token, khác cách vẽ |
| Emoji fallback | Segoe UI Emoji vs Apple Color Emoji | không kiểm |
| Mouse wheel trong alt screen | gia tốc cuộn mỗi OS | số dòng mỗi nấc giống nhau với chuột có nấc |

---

## 6. Spike P0 (S1, S2, S3)

Mỗi spike là repo con trong `spikes/native/<sN-tên>/` (`s1-term-win`, `s2-term-mac`, `s3-ime`; bảng tên đủ ở SPEC-00 mục 1.1), kết quả ở `REPORT.md` cùng thư mục, không chạm app; dùng `orrery-core` thật đã build (`apps/core`), endpoint lấy bằng một shell Tauri dev hoặc tool nhỏ gửi `init`. Baseline đo trên bản Tauri 4.1.x cùng máy, cùng kịch bản.

### S1 Terminal Windows (GPUI + `alacritty_terminal`)

| # | Kịch bản | Đạt |
|---|---|---|
| 1 | `type` file 100 MB (PowerShell `Get-Content -Raw`, và `cat` trong Git Bash) | không treo UI, input vẫn nhận trong lúc chạy; thời gian ≤ baseline xterm WebGL; CPU UI ≤ 1 nhân |
| 2 | Cuộn scrollback 3 000 dòng bằng touchpad và PgUp giữ phím | p95 frame ≤ 16,7 ms (60 fps), không frame > 33 ms |
| 3 | Gõ vào PowerShell trống, đo từ `WM_KEYDOWN` tới `Present` (ETW / PresentMon) | p95 < 16 ms |
| 4 | vim (màu, split), htop, Claude Code TUI (menu, spinner, box), Codex | đúng như xterm (so ảnh tay + grid dump) |
| 5 | Chọn kéo / double / triple, Shift-drag trong Claude `/tui fullscreen`, Ctrl+C copy | đúng text, link nối đúng |
| 6 | Resize liên tục 10 s khi Claude đang stream | không panic, TUI vẽ lại đúng, không rác |
| 7 | 6 pane, mỗi pane stream 1 MB/s | UI ≥ 50 fps; RAM mỗi pane (model + cache) ≤ 15 MiB; GPU memory ghi lại |
| 8 | Prescan + `LineCounted` bật vs tắt | thêm ≤ 10% thời gian `advance` |

### S2 Terminal macOS (SwiftTerm + Rust)

| # | Kịch bản | Đạt |
|---|---|---|
| 1 | Như S1 mục 1 đến 7 trên macOS 15 | cùng ngưỡng (gõ đo từ `keyDown` tới frame, Instruments) |
| 2 | Overhead FFI: Rust gửi khối 64 KiB qua C ABI và qua UniFFI `Vec<u8>`, 10 000 lần | C ABI < 1 ms / 64 KiB (mục tiêu < 0,1 ms); chọn đường nóng theo số đo |
| 3 | `feed` gom theo display link, 6 pane stream | main thread ≤ 50% khi 6 pane cùng stream; không frame > 33 ms |
| 4 | CoreGraphics vs Metal | ghi RAM, CPU, fps; chọn đường mặc định |
| 5 | Câu trả lời DA / DSR khi pane ẩn (vim mở trong pane ẩn) | vim không chờ quá 1 s; không trả lời 2 lần (đếm byte gửi về) |
| 6 | Grid dump SwiftTerm vs `alacritty_terminal` trên 10 fixture | khớp, trừ mục 5.3 |

### S3 IME

| # | Kịch bản | Đạt |
|---|---|---|
| 1 | Windows: Unikey Telex và VNI, chế độ gửi phím mặc định và chế độ clipboard; EVKey Telex | gõ "Tiếng Việt có dấu, người ở được" 20 lần vào terminal (PowerShell + Claude Code prompt), ô nhập GPUI, editor gpui-component: không mất / lặp ký tự |
| 2 | Windows: Microsoft IME tiếng Nhật / tiếng Trung (IME thật có candidate) | cửa sổ candidate nằm sát con trỏ; mất focus giữa lúc soạn thì chữ được chốt, không mất |
| 3 | macOS: bộ gõ Vietnamese Telex / VNI của hệ thống, OpenKey hoặc EVKey mac | như mục 1 trên SwiftTerm, TextField SwiftUI, editor (kết quả S7) |
| 4 | Gõ nhanh 10 ký tự/s trong lúc pane đang stream output | không lẫn thứ tự |
| 5 | Ghi lại chuỗi phím Unikey / EVKey (Windows: `VK_BACK` + `KEYEVENTF_UNICODE`, cả 2 chế độ) và kịch bản Telex mac (`setMarkedText` / `insertText`) thành fixture cho lệnh bridge `ime.replay` (SPEC-09) | fixture phát lại cho kết quả giống gõ tay; dùng làm hồi quy tự động ở mỗi lần nâng pin GPUI (05.U) và mỗi cổng có ô nhập mới (R1B-16) |

Hỏng: ghi rõ bản vá (file trong GPUI, PR upstream hoặc fork) vào `spikes/native/s3-ime/REPORT.md`; theo `PLAN-native-ui.md` mục 5, S1 hoặc S3 hỏng mà không có đường vá thì dừng và báo chủ nhân.

---

## 7. Gói việc WP-03.x

Kích thước: S (≤ 2 ngày), M (3 đến 6 ngày), L (> 6 ngày, cố chia); thang chung ở `EXECUTION.md`. Mọi WP: không comment trong code, cập nhật `.code_index/`. Cột "xong khi" tách **Agent:** (lệnh agent tự chạy: `cargo test --locked -j 4 -p <crate>`, bench trong spike, build debug / QA app, `xcodebuild test`, E2E nhóm của WP: agent tự chạy, R3 C31, trong giới hạn 90% CPU / RAM) và **Cổng:** (chạy bằng `node scripts/gate.mjs G<n> --os <win|mac>`, SPEC-09, Z7). Cột "máy": `win` / `mac` chỉ máy đó build được; `any` = Rust dùng chung.

Spike (Z3, R3-10): mỗi spike có **một chủ** và một thư mục `spikes/native/<sN-tên>/` với kết quả ở `REPORT.md` cùng thư mục. S1 chỉ thuộc WP-03.S1 (SPEC-05 không có WP S1 riêng); S2 thuộc WP-03.S2 (SPEC-06 WP-06.S2 chỉ trỏ về đây, gồm cả SPEC-06 mục 7.1 dòng 7 đến 9); S3 thuộc WP-03.S3.

| id | phase | máy | tên | file chạm | bước | test | xong khi (agent / cổng) | phụ thuộc | size |
|---|---|---|---|---|---|---|---|---|---|
| 03.S1 | P0 | win | Spike terminal Windows (S1). Chủ duy nhất của S1 | `spikes/native/s1-term-win/{Cargo.toml,src/*,bench/*}`, `spikes/native/s1-term-win/REPORT.md` | 1. Workspace riêng, pin GPUI theo cặp của WP-05.0 (`GPUI_PIN.md`: gpui-kit 0.13.0 + `gpui-pre =0.3.16`, X21). 2. Grid `alacritty_terminal` 0.26 + `LineCounted`, nối PTY WS thật của `orrery-core`. 3. Chạy 8 kịch bản mục 6 S1. 4. Đo: thời gian `cat` + CPU bằng `bench/run.ps1` (ghi CSV), frame time + độ trễ gõ bằng PresentMon (`WM_KEYDOWN` tới `Present`), RAM mỗi pane bằng private bytes. 5. Cùng kịch bản trên Tauri 4.1.x làm baseline | 8 kịch bản mục 6 S1; CSV `bench/s1-<ngày>.csv`; ảnh grid dump vim / htop / Claude Code TUI | **Agent:** `cargo build --release` spike chạy được; `REPORT.md` có bảng 8 dòng (số đo, ngưỡng, đạt / không) + CSV. **Cổng:** G0 chủ nhân ghi "duyệt" trong `REPORT.md`; hỏng không có đường vá thì dừng theo PLAN mục 5 | WP-05.0 | M |
| 03.S2 | P0 | mac | Spike terminal macOS (S2). Chủ duy nhất của S2 | `spikes/native/s2-term-mac/{Package.swift,Sources/*,rust/*}`, `spikes/native/s2-term-mac/REPORT.md` | 1. Spike tự dựng `ffi-swift` tối thiểu trong thư mục spike (UniFFI 0.33 + header C cho đường nóng), không chờ WP-02.0f / 06.0 (X8). 2. SwiftTerm `TerminalView` nhận byte từ Rust. 3. Chạy 6 kịch bản mục 6 S2 và SPEC-06 mục 7.1 dòng 7 đến 9. 4. Đo bằng Instruments (Time Profiler, Metal System Trace), file `.trace` tên cố định `s2-<kịch bản>.trace`. 5. Chọn C ABI hay UniFFI cho đường nóng, CoreGraphics hay Metal | 6 kịch bản mục 6 S2 + SPEC-06 7.1 dòng 7 đến 9; bench FFI 10 000 lần 64 KiB (`swift run -c release s2-bench`) | **Agent:** `swift build -c release` + bench chạy được; `REPORT.md` có bảng số đo, 2 lựa chọn (C ABI / UniFFI, CG / Metal) kèm lý do. **Cổng:** G0 chủ nhân ghi "duyệt" trong `REPORT.md` | không | M |
| 03.S3 | P0 | any | Spike IME (S3), chạy trên cả máy Windows và Mac | `spikes/native/s3-ime/*`, `spikes/native/s3-ime/REPORT.md`, `spikes/native/s3-ime/fixtures/*.ime.json` | 1. Dùng bản build của 03.S1 / 03.S2 nếu có, không thì tự dựng ô nhập tối thiểu (GPUI + SwiftUI, spike tự đủ, X8). 2. Chạy 5 kịch bản mục 6 S3. 3. Ghi video mỗi kịch bản. 4. Ghi chuỗi phím thành fixture `ime.replay` (mục 6 S3 dòng 5) | 5 kịch bản mục 6 S3; fixture phát lại cho kết quả giống gõ tay | **Agent:** fixture `ime.replay` phát lại khớp gõ tay; `REPORT.md` có bảng đạt / không cho từng kịch bản + đường dẫn video; nếu lỗi thì ghi bản vá (file trong GPUI, PR upstream hoặc fork). **Cổng:** G0 chủ nhân xem video, ghi "duyệt" trong `REPORT.md` | không | S |
| 03.1 | P2 | any | `term-proto` | crate mới `apps/core/crates/term-proto/*`; `core-pty/src/marks.rs`, `core-pty/src/hub/from_main.rs`, `core-pty/src/hub/frames.rs` dùng type mới | Dời `OscScanner`, type message serde, `PROTO_VERSION`; thêm OSC 7 / 9 / 8 / 52 vào scanner | Test cũ của `core-pty` + `pty-control.json` | **Agent:** `cargo test --locked -j 4 -p term-proto -p core-pty` xanh; `core-pty` không đổi hành vi. **Cổng:** G2 | không | S |
| 03.2 | P2 | any | Client PTY WS | `term-core/src/{client,reattach,flow}.rs`, `term-core/tests/client_hub.rs`; `host-core/src/pty/*` thêm origin native | Kết nối, spawn / attach / resize / claim / kill / cwd, reattach 4001, ESC c, backpressure; gắn lại mọi pane sau `adopt` (mục 2.2 dòng "Gắn lại sau crash app") | `term-core/tests/client_hub.rs` với `Hub` thật trong process (như `core-pty/src/hub/tests_viewers.rs`), 4 case đặt tên: `reattach_after_4001`, `close_4000_ends_session`, `gone_session_reports_exit`, `detached_hub_replays_ring_on_attach` `[chờ chủ nhân: C10/C22 mâu thuẫn, đã hỏi]` | **Agent:** `cargo test --locked -j 4 -p term-core --test client_hub` xanh (4 case). **Cổng:** G2 | 03.1, WP-01.17 | M |
| 03.3 | P2 | any | Model headless | `term-core/src/{model,line_counted,prescan,snapshot}.rs` | `Term` + `LineCounted`, neo dòng, `snapshot_text`, bỏ `PtyWrite` theo nền tảng | Fixture byte → `screen.txt`, `grid.json`, `snapshot.txt` | **Agent:** `cargo test --locked -j 4 -p term-core` xanh 30 fixture; bench chi phí `LineCounted` ≤ 10%. **Cổng:** G2 | 03.1 | M |
| 03.4 | P2 | any | Click-menu | `term-core/src/menu/*` | Port `termMenu.ts`, `termMenuQuestion.ts`, `termMenuKeys.ts`, `termMenuHit.ts`; throttle | Golden 41 fixture + 10 `.bin` | **Agent:** golden xanh, khớp 100% output vitest. **Cổng:** G2 | 03.3, WP-02.6 | M |
| 03.5 | P2 | any | Marks + bookmarks + lịch sử | `term-core/src/{marks,bookmarks}.rs` | `CommandTracker`, `output_prompt` (che secret), bookmark 3 loại | Golden từ `shellMarks.test.ts`, `termBookmarks.test.ts` + fixture zsh / PowerShell | **Agent:** golden xanh, neo đúng sau cắt scrollback. **Cổng:** G2 | 03.3, WP-02.15 | M |
| 03.6 | P2 | any | Link + copy | `term-core/src/{links,copy}.rs` | Port `fileLinks.ts` (logical line, `LINK_RE`, `fileTarget`, nối URL), OSC 8, `selection_text` | Golden `fileLinks.test.ts` + fixture link; bench hover | **Agent:** golden xanh; hover 1 hàng ≤ 0,2 ms. **Cổng:** G2 | 03.3 | M |
| 03.7 | P2 | any | Problems + search | `term-core/src/{problems,search}.rs` | Port `terminalProblems.ts`, `search.ts`; worker ưu tiên, ngân sách 2 ms, huỷ | Golden + bench 6 pane x 3 000 dòng | **Agent:** golden xanh; tìm mọi pane ≤ 150 ms. **Cổng:** G5 (UI không giật khi tìm, đo trên app) | 03.3 | M |
| 03.8 | P2 | any | Fixture + `term-record` | `term-core/src/bin/term-record.rs`, `term-core/tests/fixtures/*` | Ghi 30 case mục 5.1, format bin + json | Test đọc lại fixture | **Agent:** đủ 30 case, test đọc lại xanh; README format trong `.code_index/`. **Cổng:** G2 | 03.2 | M |
| 03.9 | P3 | mac | FFI mac | `ffi-swift/src/term.rs`, `term.udl` hoặc proc-macro; header C cho đường nóng | `TermHub` qua UniFFI, `orrery_term_set_byte_cb` (đường chọn ở REPORT S2) | XCTest gọi qua FFI; bench S2 mục 2 lặp lại trên crate thật | **Agent:** `cargo test --locked -j 4 -p ffi-swift` + `xcodebuild test` (R3 C31); đạt ngưỡng S2 mục 2. **Cổng:** G5 | 03.2, 03.S2, WP-02.0f | M |
| 03.10W-a | P5 | win | Vẽ GPUI | `apps/win/src/term/{element,paint,cache,font}.rs` | Grid, damage, cache dòng, font fallback, con trỏ, theme | `#[gpui::test]` + ảnh chuẩn 30 case | **Agent:** `cargo test -j 4` ở `apps/win` xanh; grid parity 30 case. **Cổng:** G5 ảnh chuẩn chủ nhân duyệt từng màn khi xong (R3 C32); S1 mục 2, 7 đo trên app | 03.3, 03.11, WP-05.3, WP-05.5 | L |
| 03.10W-b | P5 | win | Input GPUI | `apps/win/src/term/{input,ime,mouse,select}.rs`, `term-core/src/keys.rs` | Phím, chuột, chọn, cuộn, IME `EntityInputHandler`, policy F25 | Test mã hoá phím / chuột; E2E gõ, chọn, copy; `ime.replay` | **Agent:** `cargo test -j 4` ở `apps/win` + `-p term-core` xanh; `ime.replay` xanh. **Cổng:** G5 E2E `e2e/terminal/*`; S1 mục 3, 5 và S3 Windows đạt trên app | 03.10W-a, 03.S3 | L |
| 03.10M-a | P5 | mac | Vẽ SwiftTerm | `apps/mac/Sources/FeatureTerminal/{TermPaneView,OrreryTerminalView,PaneFeed,TermTheme}.swift` (đường dẫn theo SPEC-06 mục 1.2, X17) | Nhúng `TerminalView`, byte pump display link, theme / font, ẩn / hiện, LRU Metal nếu dùng | XCTest + snapshot 30 case | **Agent:** `xcodebuild test` (R3 C31); grid parity 30 case. **Cổng:** G5 ảnh chuẩn chủ nhân duyệt từng màn khi xong (R3 C32) | 03.9, 03.11, WP-06.1, WP-06.2 | L |
| 03.10M-b | P5 | mac | Input + overlay mac | `apps/mac/Sources/FeatureTerminal/{TermKeys,TermOverlay,TermFindBar}.swift` | Policy phím, copy qua `join_wrapped_links` trên chuỗi SwiftTerm, link hover / click, gutter, bookmark, find | XCTest + E2E; `ime.replay` | **Agent:** `xcodebuild test` (R3 C31). **Cổng:** G5 E2E `e2e/terminal/*` chung với Windows xanh; S3 mac đạt trên app | 03.10M-a, 03.4, 03.5, 03.6, 03.7 | L |
| 03.11 | P3 | any | Palette terminal | `term-core/src/palette.rs`, đọc token từ `ui-base::theme` | `TermPalette` 22 theme + 4 alias, `minimum_contrast` | Test đủ mọi theme đọc từ `themes.json`, contrast fg / bg ≥ 4,5 sau chỉnh | **Agent:** `cargo test --locked -j 4 -p term-core palette` xanh, mọi theme ra palette. **Cổng:** G3 | WP-04.2 | S |
| 03.12 | P5 | any | Parity harness | `scripts/term-parity.mjs`, dump grid ở 2 app qua E2E bridge | Chạy fixture trên 2 app, so `grid.json`, trang so ảnh | Chính nó, chạy `--dry` trên fixture có sẵn | **Agent:** `node scripts/term-parity.mjs --dry` xanh trên fixture. **Cổng:** G5 báo cáo xanh trên cả 2 app | 03.8, 03.10W-a, 03.10M-a, WP-09.4, WP-09.5 | M |
| 03.13 | P5 | any | Hiệu năng terminal nhiều pane: phần riêng terminal. Soak + script đo thuộc SPEC-09 WP-09.8b (một chủ, Z3) | `term-core/src/*` (chỗ sửa sau khi đo), `apps/win/src/term/*`, `apps/mac/Sources/FeatureTerminal/*`, báo cáo `docs/perf/native/terminal-<os>.md` | 1. Chạy WP-09.8b với nhóm terminal (6 pane stream 1 MB/s, ẩn cửa sổ). 2. Đo RAM mỗi pane (Windows ≤ 15 MiB, mac ≤ 20 MiB), CPU khi ẩn, độ trễ gõ. 3. Sửa chỗ vượt trong code terminal | Script của WP-09.8b; `budget.mjs --group terminal` | **Agent:** `budget.mjs --group terminal` (lượt ngắn 10 phút) đạt trên máy đang chạy. **Cổng:** G5 soak 8 giờ 2 lượt QA / release theo SPEC-09 (A ≤ 350, A1 ≤ 250, câu `ram`), phần terminal đạt | 03.10W-b, 03.10M-b, 03.12, WP-09.8b | M |

Thứ tự: 03.S1, 03.S2, 03.S3 song song (mỗi spike tự đủ) → (G0) → 03.1 → 03.2, 03.3 → 03.4 đến 03.8 song song (P2) → 03.9, 03.11 (P3) → 03.10W, 03.10M song song (2 nửa, P5) → 03.12 → 03.13 (G5).

---

## 8. Rủi ro

| Rủi ro | Mức | Cách giảm |
|---|---|---|
| IME Windows trong GPUI lỗi (IMM32, candidate, mất focus) | Cao | S3 đầu tiên; sẵn fork vá `events.rs`; test Unikey cả 2 chế độ |
| Neo dòng cần `LineCounted` (bọc `Handler`), API `vte` đổi theo version | TB | pin `alacritty_terminal` 0.26; test neo trên fixture; nếu quá khó thì patch nhỏ thêm bộ đếm vào fork |
| Lệch reflow SwiftTerm vs `alacritty_terminal` làm link / decoration trên mac sai chỗ | TB | dò hash hàng ±5; link chỉ tính trên màn hình hiện tại (cùng cỡ, ít lệch) |
| RAM mac gấp đôi model mỗi pane | TB | đo S2; nếu vượt thì giảm scrollback headless theo nhu cầu phân tích |
| Câu trả lời giao thức bị gửi 2 lần hoặc không gửi khi pane ẩn | Cao | quy tắc mục 2.4 + case S2 mục 5 |
| License: Zed terminal GPL, `gpui-terminal` chưa rõ | TB | tự viết; review license trước khi lấy code ngoài |
| Throughput `feed` của SwiftTerm thấp hơn xterm WebGL | TB | gom theo frame, max 512 KiB / frame; đo S2 |
| `PSEUDOCONSOLE_WIN32_INPUT_MODE` làm phím đặc biệt sai trên renderer mới | Thấp | S1 kiểm; nếu cần thì bỏ cờ ở `pty_win.rs` (đổi hành vi, phải chủ nhân duyệt) |
| Origin mới cho client native mở thêm đường vào PTY WS | Thấp | vẫn cần token 32 byte; origin cố định, chỉ thêm vào `init` |
| App crash làm mất terminal và agent đang chạy (cùng process với host) | Cao | Chế độ giữ session của `orrery-core` + spike S8 + gắn lại ở WP-03.2 (X1) `[chờ chủ nhân: C10/C22 mâu thuẫn, đã hỏi]`; hết hạn thì khôi phục bằng `--resume` như hôm nay |
| IME hỏng lại sau khi nâng pin GPUI | TB | Fixture `ime.replay` (S3 mục 5) chạy tự động ở 05.U và mỗi cổng có ô nhập mới (R1B-16) |

## Lịch sử sửa

- R1, 09/12/2026: áp X1 (gắn lại sau crash, WP-03.2, rủi ro), X2 (`secret_mask` và token theme từ `ui-base`, `term-core` không phụ thuộc `core-vm`), X7 (ngân sách pane mac 20 MiB, định nghĩa C15 trỏ SPEC-09), X17 (đường dẫn Swift theo SPEC-06 mục 1.2), X20 (Mission Control thành `PaneOverview`), X26 (22 theme + 4 alias); R1A-18 (copy mac lấy chuỗi SwiftTerm), R1A-34 (display link chỉ bật khi có dữ liệu), R1A-36; R1B-16 (fixture `ime.replay`); R1A-08 (spike S3 tự đủ).
- R2, 09/12/2026: áp Y2 (mục 2.2 dòng "Gắn lại sau crash app": token ở `pty-session.json` do `orrery-core` ghi, kiểm `proto` / `channel`, `crossAttach` chờ chủ nhân, `PROTO_VERSION` trong `term-proto`); R2A-03, R2B-05 (phần SPEC-03).
- R3, 09/12/2026: áp Z2 (cột "xong khi" tách Agent / Cổng), Z3 (S1 một chủ WP-03.S1, S2 một chủ WP-03.S2 gồm SPEC-06 mục 7.1 dòng 7 đến 9, S3 WP-03.S3; thư mục `s1-term-win`, `s2-term-mac`, `s3-ime`, kết quả `REPORT.md`; WP-03.13 chỉ còn phần riêng terminal, soak thuộc SPEC-09 WP-09.8b), Z4 (bảng WP cột chuẩn, phase / máy từng WP; 03.9, 03.11 xếp P3), Z9 (03.S1 phụ thuộc WP-05.0, bỏ "rev GPUI" theo X21, cách đo có tên công cụ và file; 03.S2 phụ thuộc "không", tự dựng `ffi-swift` tối thiểu, file `.trace` tên cố định; 03.S3 xong khi chủ nhân ghi "duyệt" trong REPORT; 03.2 tên 4 test `client_hub.rs`; 03.4 phụ thuộc WP-02.6; 03.10W-a phụ thuộc WP-05.3, 05.5; 03.10M-a phụ thuộc WP-06.1, 06.2; 03.11 phụ thuộc WP-04.2; 03.12 phụ thuộc WP-09.4, 09.5).

## 9. Câu hỏi mở

| # | Câu hỏi | Đề xuất |
|---|---|---|
| Q1 | Giữ scrollback 3 000 dòng hay cho chỉnh? | Giữ 3 000 cho G5, thêm setting sau |
| Q2 | Có bật bell, title OSC 0/2, thông báo OSC 9 / 777 không? | Không ở G5 (parity F23); ghi vào backlog |
| Q3 | Ligature: giữ tắt như web? | Giữ tắt |
| Q4 | Điện thoại có chuyển từ `vt100` sang `term-core` không? | Không trong P5; xét ở P12 khi gỡ shell Tauri |
| Q5 | Option as Meta trên mac: web không đặt `macOptionIsMeta` | Mặc định tắt, thêm setting |
| Q6 | Repo Orrery dùng license gì (ảnh hưởng việc đọc / lấy code GPL)? | Chủ nhân xác nhận |
| Q7 | Quick shell (F32) port ở P5 hay P8? | P5, dùng chung `TerminalElement` / `TermPaneView` |
| Q8 | Có cần kitty keyboard protocol cho Claude Code / Codex không? | Chưa; kiểm khi CLI yêu cầu |

## 10. Nguồn ngoài (tra 09/12/2026)

- SwiftTerm `Sources/SwiftTerm/Mac/MacTerminalView.swift` nhánh main (github.com/migueldeicaza/SwiftTerm): `TerminalView`, `terminalDelegate`, `linkReporting`, `enableOsc8Hyperlinks`, `copyOnSelect`, `setUseMetal`, `fallbackFonts`, `minimumContrastRatio`, `optionAsMetaKey`, `NSTextInputClient`. Version v1.99.6 (08/12/2026) theo `R0-digest.md` mục 7.
- docs.rs `alacritty_terminal` 0.26.0, `term::Term`: `new`, `damage`, `reset_damage`, `renderable_content`, `resize`, `scroll_display`, `search_next`, field `selection`.
- docs.rs `gpui` 0.2.x `src/platform/windows/events.rs` (xử lý `WM_IME_*`); commit Zed "Fix Windows IME composition string being displayed incorrectly (#46545)".
- `R0-digest.md` mục 7: `gpui` 0.2.2, `gpui-terminal` 0.1.0, `gpui_xterm` 0.1.1, UniFFI 0.33.0.
- Áp trả lời R3, 09/12/2026: `reviews/ANSWERS-R3.md` C7 (mục 2.2: không tự gắn lại terminal sau sleep / wake; SPEC-03 chưa có phần reattach sau wake nên chỉ ghi rõ), C23 (mục 2.2: không gắn chéo kênh, `channel` khác thì đóng terminal cũ, khôi phục `--resume`), C31 (cột "xong khi"); C10 / C22 ghi nhãn chờ ở mục 2.2, WP-03.2, mục rủi ro.
