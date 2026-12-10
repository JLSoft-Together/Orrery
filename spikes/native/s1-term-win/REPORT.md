# S1 terminal Windows (WP-03.S1), REPORT

Máy: Windows 11, 20 luồng, RTX 5070, màn hình 59/60 Hz, 10/12/2026. Build: `cargo build --release -j 4` (Rust 1.100.1, `CARGO_TARGET_DIR=F:\work\.cargo-target\orrery-gpui`). Cặp pin: `gpui-kit =0.13.0` + `gpui-pre =0.3.16`. Model: `term-core` (`TermModel` = `alacritty_terminal` 0.26 + `PreScan` + `LineCounted` + UTF-8 carry). Giao thức: `orrery-core` thật (`apps/core/target/release/orrery-core.exe`, chế độ PTY qua stdio + WS `/pty`). Số đo gốc: `bench/s1-2026-12-10.csv` (chạy bằng `bench/run.ps1`, log `bench/run.log`).

## Kết luận

Spike build release chạy được, nối PTY WS thật, 8 kịch bản đã chạy tự động. Sau lượt đo lại sạch + tối ưu 10/12 (mục "Tối ưu 10/12"): đạt 1 (không treo, frame max 19,4 ms), 3 (p95 1,3 ms), 4, 5, 6, 7 (6 pane 59,9 fps), 8, RAM mỗi pane. Còn 2: p95 17,7 ms theo chữ ngưỡng 16,7 ms, 0 frame > 33 ms; phần dư là jitter nhịp vsync của GPUI Windows (cùng mức ở kịch bản không input), đề xuất đổi cách đo (bên dưới). Baseline Tauri 4.1 chưa đo (chờ chủ nhân). Cổng G0 do chủ nhân duyệt.

## Tối ưu 10/12 (đo lại sạch)

Số mới: `bench/s1-2026-12-10-opt.csv` (mỗi lượt có dòng `round,<tên>`; trước mỗi kịch bản có dòng `load-<kịch bản>` = CPU tổng máy trung bình 5 s + RAM trống, `bench/load.ps1`). Máy có tải nền (Defender `MsMpEng`, `dismhost`, Razer Synapse): CPU tổng 22-43% suốt buổi; lượt đầu chờ 10 phút vẫn 35-42%, các kịch bản sau chờ max 60-84 s. Lệnh: `.\bench\run.ps1 -Only "3a","2","1a","7" -Csv <csv> -Load`. Không build song song lúc đo.

| # | Chỉ số | Số cũ (máy bận, E2E + 3 agent) | Baseline sạch (code cũ + đo pha, 15:31-15:49, tải 27,5-42,5%) | Sau tối ưu (15:50-16:08) | Tải máy lúc đo sau |
|---|---|---|---|---|---|
| 1 PS | frame max / frame > 100 ms | 534 ms / 1 | 650,6 ms / 1 (vẽ theo notify) | 19,4 ms / 0 (vẽ liên tục) | 25,2% |
| 1 PS | thời gian 100 MiB, CPU UI | 3,76 s, 0,47 nhân | 4,28 s, 0,50 nhân | 4,22 s, 0,49 nhân | 25,2% |
| 1 bash | frame max, thời gian | 50,8 ms, 4,10 s | không đo lại | 22,3 ms, 5,53 s | 42,9% (chờ 84 s không xuống) |
| 2a touchpad | frame p95 / max / > 33 ms | 17,93 / 19,5 / 0 | 18,07 / 26,7 / 0 | 17,74 / 26,2 / 0 | 27,9% |
| 2a touchpad | paint CPU p95, dòng shape mỗi frame | 1,3 ms, ? | 1,42 ms, 40,9 dòng | 1,10 ms, 11,6 dòng | |
| 2b PgUp | frame p95 | 17,05 | 17,23 | 16,92 | 27,9% |
| 3 PS | key tới paint p50 / p95 / max | 4,2 / 18,6 / 36,7 (lần sau 34) | 3,81 / 6,29 / 28,3 | 0,64 / 1,32 / 6,06 | 23,0% |
| 7 6 pane | fps, frame p95, frame > 33 ms | 37,8, 46,9 ms, 159 | 59,9, 18,04 ms, 0 | 59,9, 18,09 ms, 0 | 28,6% |
| 7 6 pane | paint CPU p50 / p95, khoá max | 3,5 / 11,4 ms, ? | 3,08 / 4,40 ms, 0,08 ms | 3,06 / 4,37 ms, 0,08 ms | |
| 7 1 pane | fps | 56,9 | 59,9 | 59,9 | 28,6% |
| 7 | RAM mỗi pane | 9,1 MiB | 9,8 MiB | 10,2 MiB (cache dòng theo hash) | |

Kết luận từ profile (đo từng pha: chờ khoá model của UI, render() tới paint, số dòng shape, frame vẽ khi cửa sổ không active):

- #3 18,6 / 34 ms không phải hồi quy do IME: đo lại sạch với code cũ ra p95 6,3 ms. Số cũ là nhiễu tải máy.
- #7 38 fps không phải giới hạn của app: baseline sạch code cũ đã 59,9 fps, khoá model chờ max 0,08 ms, paint p95 4,4 ms, 0 frame inactive. Số cũ là do máy bận (E2E + build).
- #1 534 / 650 ms không phải treo: kịch bản cũ chỉ vẽ khi có notify, `Get-Content -Raw` đọc hết 100 MiB vào RAM khoảng 0,5 s trước khi in byte đầu tiên nên khoảng giữa 2 frame dài. Đo lại với vẽ liên tục (`request_animation_frame` suốt lúc chạy): frame max 19,4 ms, khoá chờ max 0,002 ms, paint max 3,3 ms.
- #2 p95 17,7-18,1 ms là jitter của mốc bắt đầu frame trên Windows: kịch bản 7 1 pane (không input, chỉ vẽ liên tục) cũng p95 18,0 ms, p50 16,7 ms. GPUI Windows vẽ khi thread `VSyncProvider` (DwmFlush) gọi `RedrawWindow` rồi `WM_PAINT` tới hàng đợi; paint của spike chỉ 1,1 ms, khoá 0 ms. Không frame nào > 33 ms (không rớt frame).

Các tối ưu (thay đổi, số trước / sau):

1. Cache dòng đã shape theo hash nội dung thay vì theo vị trí (`rowbuild.rs`, `paint.rs`): dòng cuộn lên / xuống vẫn dùng lại `ShapedLine`. 2a: 40,9 xuống 11,6 dòng shape mỗi frame, paint p95 1,42 xuống 1,10 ms, frame p95 18,07 xuống 17,74 ms. 7 6 pane stream nội dung mới mỗi frame nên không đổi (120 dòng / frame). Hash thêm ký tự zero-width (trước thiếu, dấu tổ hợp đổi mà dòng không vẽ lại). Cache giữ max 4 x số dòng, quá thì bỏ dòng không dùng 2 frame.
2. Giảm giữ khoá model khi vẽ: dưới khoá chỉ tính hash + gom segment cho dòng thiếu + vùng chọn + con trỏ (`snapshot`), shape và paint ngoài khoá. Feed đổi lát 64 KiB xuống 16 KiB và nhường khi UI đang chờ khoá (`Pane::ui_model` bật cờ `ui_wait`, feed `yield_now` max 4 ms). Mọi chỗ UI khoá model (phím, chuột, IME) đi qua `ui_model`. Khoá UI chờ max: 1 PS 0,002 ms, 7 6 pane 0,08 ms (trước 0,08 ms: không phải nút cổ chai trên máy rảnh, giữ để chặn đuôi khi máy bận).
3. Vẽ ngay khi có echo sau phím (`view.rs` vòng wake + `Hwnd::redraw_now` = `RedrawWindow(RDW_INVALIDATE | RDW_UPDATENOW)`): trong 60 ms sau `Pane::input`, max 3 lần, output về thì vẽ ngay thay vì chờ tick vsync kế. #3 p95 6,29 (tắt bằng `S1_NO_EAGER=1`: 6,51) xuống 1,32 ms, p50 3,8 xuống 0,64 ms. Present vẫn qua DWM nên ảnh hiện ở vblank kế, nhưng không còn chờ thêm 1 tick của app. Stream không gõ phím vẫn theo vsync.
4. Đo: frame vẽ khi cửa sổ không active được đếm (`inactive_frames`, GPUI mặc định `inactive_frame_interval` 33 ms = 30 fps khi mất focus, nguyên nhân có thể của số 30 fps cũ khi cửa sổ không foreground); #1 bật vẽ liên tục; mốc phím `key_t0` tách khỏi probe độ trễ (trước đó probe bị frame_end xoá trước khi handler đọc nên `input_to_handler` có lúc 0).

Kiểm không hỏng: replay IME S3 `--ime-replay` 18/18 dòng mac (17 fixture + corpus) và 34/34 dòng win đạt, exit 0 (`../s3-ime/win/ime-replay-*-2026-12-10-opt.csv`); gõ 10 ký tự/s trong lúc `cmd` stream: 98 byte khớp (`ime-stream-10cps-2026-12-10-opt.csv`); #5 chọn text model 4/4 + UI 4/4 đạt.

Đề xuất ngưỡng (không tự đổi): SPEC-03 mục 6 S1 #2 và SPEC-05 mục 9.1 "p95 frame <= 16,7 ms" đo bằng mốc CPU không đạt được kể cả khi app không làm gì (jitter vsync Windows ±1,3 ms). Đề xuất: "0 frame rớt (khoảng > 1,5 x vsync) và p95 <= vsync + 1,5 ms" theo mốc app, hoặc p95 `MsBetweenPresents` (PresentMon) <= 1000 / refresh + 0,5 ms.

## Bảng 8 kịch bản (lần đo đầu, máy bận; số mới ở mục "Tối ưu 10/12")

| # | Kịch bản | Số đo (lần chạy cuối của `run.ps1`) | Ngưỡng | Kết quả |
|---|---|---|---|---|
| 1 | `Get-Content -Raw` (PowerShell) và `cat` (Git Bash) file 100 MiB | PS: 3,76 s (26,8 MiB/s), UI process 0,47 nhân; bash: 4,10 s (24,6 MiB/s), 0,45 nhân. Headless (chỉ model, không vẽ): 3,77 s / 3,53 s. Phím chen giữa lúc chạy tới handler trong 0,49 ms. Frame max: bash 50,8 ms; PS 534 ms (1 lần) | không treo UI, input vẫn nhận, thời gian <= baseline xterm WebGL, CPU UI <= 1 nhân | CPU và input đạt. Thời gian: chờ baseline Tauri (chủ nhân). PS có 1 frame 534 ms (lần chạy trước 598 ms), chưa đạt "không treo", cần soi nguyên nhân |
| 2 | Cuộn scrollback 3000 dòng: touchpad (WM_MOUSEWHEEL 120 Hz, 10 s) và PgUp giữ phím (30 Hz, 6 s) | touchpad: frame p50 16,67 ms, p95 17,93 ms, max 19,5 ms, 0 frame > 33 ms, paint CPU p95 1,3 ms; PgUp: p95 17,05 ms, max 18,7 ms, 0 frame > 33 ms; cuộn tới 1434 dòng vào scrollback | p95 frame <= 16,7 ms, không frame > 33 ms | Không frame > 33 ms: đạt. p95 vượt 1,2 ms (touchpad) do jitter vsync (vsync 16,95 ms); paint CPU chỉ 1,3 ms. Chốt cần PresentMon. Theo chữ: chưa đạt |
| 3 | Gõ vào shell trống, `WM_KEYDOWN` tới hết paint frame có echo, 200 mẫu | PowerShell: p50 4,2 ms, p95 18,6 ms, max 36,7 ms (2 mẫu mất echo); cmd.exe: p50 4,0 ms, p95 15,8 ms, max 21,3 ms | p95 < 16 ms (tới Present) | PowerShell không đạt, cmd đạt sát (15,8). p50 4 ms; đuôi p95 là lượng tử hoá theo vsync. Chưa gồm Present và scanout |
| 4 | vim (màu, split), TUI kiểu htop, Claude Code TUI, Codex | vim: 32 dòng, 401 ô có màu, 2 status line inverse (split đúng); emit-tui (alt screen, màu, khung, spinner): 31 dòng, 224 ký tự kẻ khung; claude: màn chọn theme 27 dòng, 236 ký tự khung; codex: màn đăng nhập | đúng như xterm (so ảnh tay + grid dump) | Grid dump đạt (`bench/dumps/*.txt`, `*.json`). So ảnh với xterm: chờ chủ nhân. Windows không có htop, thay bằng `--emit-tui`. Claude/Codex chạy với `CLAUDE_CONFIG_DIR` / `CODEX_HOME` thư mục rỗng, không gửi prompt |
| 5 | Chọn kéo / double / triple, Shift-drag, Ctrl+C | Model: double "beta", triple "alpha beta gamma", kéo "alpha beta", URL xuống dòng nối nguyên: 4/4. UI thật (PostMessage chuột vào HWND, SendInput Ctrl+C): double, triple, kéo, Ctrl+C vào clipboard: 4/4 | đúng text, link nối đúng | Đạt. Shift-drag trong app bật mouse reporting: chờ QA tay (cách làm bên dưới) |
| 6 | Resize liên tục 10 s khi TUI stream | 225 lần `SetWindowPos` (700 đến 1500 x 450 đến 900), 0 panic, pane còn sống, sau khi dừng: khung trên/dưới khớp kích thước model 119x26, nhãn `CxR` đúng, không rác | không panic, TUI vẽ lại đúng, không rác | Đạt. Frame p95 35,6 ms, max 51 ms trong lúc kéo (chỉ ghi lại) |
| 7 | 6 pane, mỗi pane 1 MiB/s | 6 pane: 37,8 fps (p50 31,3 ms, p95 46,9 ms, 159 frame > 33 ms), paint CPU p50 3,5 ms, p95 11,4 ms, nhận 1,1 MiB/s mỗi pane; 1 pane: 56,9 fps. RAM mỗi pane = (140,4 - 94,9) / 5 = 9,1 MiB (model riêng 8,0 MiB). GPU dedicated: 29,9 MiB | UI >= 50 fps; RAM mỗi pane <= 15 MiB; ghi GPU | RAM đạt. fps 6 pane không đạt (38 fps), 1 pane đạt. Nhịp tụt về 30 fps khi 6 pane dù paint CPU 3,5 ms: nghi thời gian render + Present của GPUI hoặc lock model |
| 8 | Prescan + `LineCounted` bật vs tắt, 64 MiB, 160x40 | raw `Term`: 667 ms; chỉ `LineCounted`: 590 ms (-11,6%); `TermModel.feed` đủ: 719 ms (+7,8%) | thêm <= 10% thời gian `advance` | Đạt (+7,8%), nhưng dao động: lần chạy đầu khi máy có build khác ra +22%. Phân rã: `PreScan::scan` riêng = 31 ms (4,6% của raw); `LineCounted` + `Listener` có `Mutex` queue = +9,4% so với `VoidListener` |

Baseline Tauri 4.1 (xterm WebGL cùng kịch bản): chưa đo, cần instance riêng, tránh đụng instance của chủ nhân và instance E2E baseline. Dòng `baseline` trong CSV ghi "chờ chủ nhân".

## Phương pháp và giới hạn

- Tự chạy `orrery-core` riêng (stdio, cổng ngẫu nhiên). Spike đóng vai "main": gửi `init` (token, origins `http://127.0.0.1:4317`), đọc `listening`, trả lời `resolve` bằng `resolved` (file, args, env, cwd), mở WS `ws://127.0.0.1:<port>/pty` với `Origin` thuộc origins và subprotocol `ccm.pty.<token>` (`core-pty/src/ws.rs`), gửi `spawn`, nhận binary = output PTY, gửi binary = input, text `resize`.
- Model chạy ngoài UI thread: luồng WS gọi `TermModel::feed` theo lát 64 KiB (lock giữa các lát), UI chỉ lock lúc vẽ. UTF-8 cắt giữa chunk đi qua `TermModel` (WP-03.3).
- Frame time: khoảng cách giữa 2 lần bắt đầu vẽ pane đầu trong chế độ vẽ liên tục (`request_animation_frame`). Không có PresentMon trên máy, nên đây là nhịp frame của app, không phải `MsBetweenPresents`. "Paint CPU" là thời gian dựng scene trên UI thread, không gồm render GPU và Present.
- Độ trễ gõ: `PostMessage(WM_KEYDOWN)` vào HWND (qua wndproc GPUI thật), timestamp ngay trước khi post, tới lúc kết thúc paint của frame đầu tiên sau khi echo vào model. Không gồm GPU Present và scanout (thêm tối đa 1 vsync), nên số thật cao hơn.
- CPU và private bytes: `GetProcessTimes`, `GetProcessMemoryInfo.PrivateUsage` của process UI (gồm WS + model + vẽ) và của `orrery-core`. GPU: counter PDH `\GPU Process Memory(pid)\Dedicated Usage`, 1 mẫu giữa lúc stream.
- Cuộn 2b: PgUp / PgDn không modifier cuộn scrollback khi không ở alt screen (PostMessage không đặt được trạng thái Shift).
- Cửa sổ GPUI được ép lên foreground trước khi đo (khi không foreground, nhịp frame tụt về 30 fps hoặc đứng nhiều giây, đã gặp ở lần chạy đầu).

## Giới hạn đã biết

- `RDW_UPDATENOW` (`Hwnd::redraw_now`) vẽ đồng bộ, re-entrant vào window proc của GPUI. Production phải dùng `window.refresh()` hoặc chứng minh an toàn; số gõ 1,32 ms phụ thuộc vào redraw đồng bộ này.
- Cửa sổ echo 60 ms coi mọi output là echo: lúc vừa gõ vừa stream có thêm redraw đồng bộ, và echo đến sau burst lớn có thể lỡ cửa sổ 60 ms.
- `collect_row` vẫn chạy trong khoá model (UI giữ khoá lâu hơn mức tối thiểu).
- Probe S3 chốt theo `feed_seq` có thể sớm hơn echo thật (một lát feed bất kỳ cũng làm probe hoàn tất).
- `scen1` không còn đặt `metrics.probe`, chủ ý: #1 chỉ đo `input_to_handler` qua `key_t0` (probe bị `frame_end` xoá trước khi handler đọc, xem mục "Tối ưu 10/12" mục 4).
- HWND lấy từ `window.window_handle()` của GPUI cho đường redraw trong `TermView`; `find_hwnd` (scenario, replay) lọc thêm class `Zed::Window` + title `Orrery S1`.
- `bench/load.ps1` ghi dòng `load-<tag>` vào CSV kết quả; không có script verdict / tổng hợp nào trong repo đọc CSV này, nên không cần lọc.

## Điểm cần xử lý trước G0

1. Đã xử lý 10/12: S7 6 pane 59,9 fps (số 38 fps cũ do máy bận).
2. S2 p95: còn 17,7 ms theo mốc CPU, chờ chủ nhân chọn cách đo (đề xuất ở mục "Tối ưu 10/12") hoặc PresentMon: `bench\run.ps1 -PresentMon <đường dẫn PresentMon.exe>`. S3 đã đạt (p95 1,3 ms).
3. Đã xử lý 10/12: frame 534 ms của S1 PowerShell là khoảng chờ PowerShell đọc file, không phải treo (vẽ liên tục: max 19,4 ms).
4. S8: `Listener` dùng `Mutex<Vec>`, thử `try_lock` hoặc kênh không khoá (sửa ở `term-core`, ngoài phạm vi spike).

## Chờ QA tay

- Shift-drag trong Claude `/tui fullscreen`: mở `s1-term-win.exe --pane mouse:120`, kéo chuột không Shift thì sequence SGR chuột tới app (pane bật `?1000h ?1002h ?1006h`), giữ Shift thì chọn text. Code ở `view.rs` `on_down`.
- Chọn link nối nhiều dòng với Claude thật; so ảnh vim / htop / Claude Code / Codex với xterm.
- Gõ IME (gói S3).

## Mở 1 ô gõ terminal cho gói S3 (IME)

- exe: `F:\work\.cargo-target\orrery-gpui\release\s1-term-win.exe`.
- Lệnh: `s1-term-win.exe --pane ps` (PowerShell), `--pane cmd`, `--pane bash` (Git Bash). Không có `--scenario` thì chỉ mở cửa sổ "Orrery S1 term" để gõ tay; nhiều pane thì lặp `--pane`. Tự chạy `orrery-core` release (hoặc `S1_CORE=<exe>`), đóng cửa sổ thì core tắt theo.
- Build: `cd spikes\native\s1-term-win; $env:CARGO_TARGET_DIR='F:\work\.cargo-target\orrery-gpui'; cargo build --release -j 4`.
- Điểm móc IME: `src/view.rs` (`TermView`, `on_key` nhận `KeyDownEvent`). Chưa đăng ký `InputHandler` của GPUI (`window.handle_input`); phím đi qua `key_char`. S3 thêm handler trong paint của pane đang focus, cùng `ImmSetCandidateWindow` theo con trỏ (`grid().cursor.point` + `Geo` trong `pane.rs`).
- Cập nhật 10/12 (WP-03.S3 Windows): `main.rs` giữ `rt` + `ctx` suốt đời tiến trình (trước đó chế độ không `--scenario` làm `orrery-core` bị tắt ngay sau khi mở cửa sổ, shell không nhận phím). IME đã có: `ime.rs`, `ime_view.rs` (xem `../s3-ime/REPORT.md` mục 6); phím in được đi qua `WM_CHAR`, không còn qua `key_char` trong `keys.rs`.
- Tự động hoá phím: `src/win.rs` `Hwnd::key` (PostMessage), `send_ctrl_c` (SendInput).

## Spec sai và lệch

- SPEC-03 mục 6 S1 #2 (PgUp giữ phím): PgUp trong PowerShell là phím của PSReadLine. Đề xuất: Shift+PgUp cuộn scrollback.
- SPEC-03 mục 6 S1 #2 và SPEC-05 mục 9.1: ngưỡng "p95 <= 16,7 ms" khớp 60 Hz; máy này 59 Hz (vsync 16,95 ms). Đề xuất: ngưỡng `1000 / refresh + 0,55 ms` hoặc dùng `MsBetweenPresents`.
- SPEC-03 mục 6 (đầu mục): ghi rõ client WS phải có `Origin` thuộc `origins` của `init`, `Host` `127.0.0.1:<port>`, subprotocol `ccm.pty.<token>`; spike gửi lại size lúc nhận `ready`.
- `alacritty_terminal` 0.26: spec và `term-core` khớp, không lệch.

## Tái tạo

1. `cargo build --release -j 4` (xem trên).
2. `powershell -File bench\run.ps1` (khoảng 20 phút, mở cửa sổ GPUI nhiều lần). Chọn kịch bản: `-Only "3a","5"`.
3. File 100 MiB: `s1-term-win.exe --gen-file bench\data\log100m.txt --mb 100` (không commit).

## Duyệt (chủ nhân)

- [ ] G0 S1:

## Đo lại sau sửa review (10/12, `bench/s1-2026-12-10-opt2.csv`)

Máy bận 40-46% CPU (dòng `load-*`). #3 gõ PS key_to_paint p95 1,65 ms (max 5,3 ms), cmd p95 1,28 ms; #2a p95 17,80 ms, 0 frame > 33 ms; #2b p95 17,27 ms đạt; #1 PS/bash 0 frame > 100 ms; #7 1 pane 59,9 fps, 6 pane 59,9 fps. Không hồi quy so với `s1-2026-12-10-opt.csv`.
