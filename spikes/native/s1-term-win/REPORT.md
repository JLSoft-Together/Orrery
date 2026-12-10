# S1 terminal Windows (WP-03.S1), REPORT

Máy: Windows 11, 20 luồng, RTX 5070, màn hình 59/60 Hz, 10/12/2026. Build: `cargo build --release -j 4` (Rust 1.100.1, `CARGO_TARGET_DIR=F:\work\.cargo-target\orrery-gpui`). Cặp pin: `gpui-kit =0.13.0` + `gpui-pre =0.3.16`. Model: `term-core` (`TermModel` = `alacritty_terminal` 0.26 + `PreScan` + `LineCounted` + UTF-8 carry). Giao thức: `orrery-core` thật (`apps/core/target/release/orrery-core.exe`, chế độ PTY qua stdio + WS `/pty`). Số đo gốc: `bench/s1-2026-12-10.csv` (chạy bằng `bench/run.ps1`, log `bench/run.log`).

## Kết luận

Spike build release chạy được, nối PTY WS thật, 8 kịch bản đã chạy tự động. Đạt: 1 (CPU, input), 4 (render), 5 (chọn text), 6, 8, RAM mỗi pane. Chưa đạt ngưỡng spec: 2 và 3 (p95 vượt 16,7 ms / 16 ms vài ms, do nhịp vsync, chưa có PresentMon), 7 (6 pane stream chỉ 38 fps, ngưỡng 50). Baseline Tauri 4.1 chưa đo (chờ chủ nhân). Cổng G0 do chủ nhân duyệt.

## Bảng 8 kịch bản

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

## Điểm cần xử lý trước G0

1. S7 6 pane 38 fps: đo thời gian `draw` + Present của GPUI, thử giảm số quad / shaped line mỗi frame, gộp wake của 6 pane. 1 pane đạt 57 fps nên giới hạn nằm ở chi phí theo số pane.
2. S2 và S3 p95: cần PresentMon để có `MsBetweenPresents`. Script hỗ trợ: `bench\run.ps1 -PresentMon <đường dẫn PresentMon.exe>`.
3. S1 PowerShell có 1 frame 534 ms: chưa rõ là lần vẽ glyph đầu hay nghẽn lock model.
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
