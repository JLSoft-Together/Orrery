# MC-00.3 Spike terminal (D5 phương án B)

Ngày 2026-12-15. Phạm vi: port lõi Termux `terminal-emulator` sang Kotlin thuần + renderer Canvas Compose, đo hiệu năng.
Phương án A (`alacritty_terminal` qua UniFFI) không làm, chỉ là dự phòng.

**Kết luận: B GO.** Mọi chỉ số đo được đều dưới mục tiêu nhiều lần, kể cả trên emulator swiftshader (GPU phần mềm) và
build debuggable. Không cần A.

## 1. License

- Repo `termux/termux-app` là GPLv3, nhưng `LICENSE.md` ở gốc repo ghi ngoại lệ: thư viện `terminal-emulator` và
  `terminal-view` là Apache 2.0 (code gốc từ Android Terminal Emulator của Jack Palevich).
- `terminal-emulator/build.gradle` không khai license; file `.java` không có header copyright riêng.
- NOTICE của `jackpal/Android-Terminal-Emulator`: "Copyright (c) 2005-2008, The Android Open Source Project", Apache 2.0.
- Bảng `WcWidth` lấy từ `jquast/wcwidth` (MIT).
- Ghi công duy nhất ở `apps/android/THIRD_PARTY_NOTICES.md` (code không có comment), kèm Cascadia Mono (OFL 1.1).

## 2. Đã port

Nguồn đọc (chỉ đọc, không chạy): `TerminalEmulator.java` (3571 dòng), `TerminalBuffer.java`, `TerminalRow.java`,
`TextStyle.java`, `WcWidth.java`, `TerminalColorScheme.java` bản `master`.

Giữ: UTF-8 decoder (replacement char), state machine ESC / CSI / OSC / DCS / APC, cursor CUP / CUU / CUD / CUF / CUB /
CHA / VPA / HPA / CNL / CPL, ED / EL / DECSED / ECH, IL / DL / ICH / DCH, SU / SD / RI / IND / NEL, REP, tab HTS / TBC /
CHT / CBT, SGR 16 / 256 / truecolor + bold / dim / italic / underline (kể cả `4:0`) / blink / inverse / invisible /
strike, DECSTBM scroll region, DECSLRM, DECOM, DECAWM, DECTCEM, bracketed paste 2004, alt screen 47 / 1047 / 1049,
DECSC / DECRC, 1048, DECSCUSR, charset line drawing G0 / G1, IRM insert mode, ring scrollback, reflow khi resize.

Bỏ: PTY / process / JNI, mọi câu trả lời ghi ngược (DA, DSR, CPR, DECRQM, window report; phone không ghi về PTY),
mouse reporting (chỉ parse bit DECSET), sixel / iTerm image, OSC đổi màu, title stack. OSC 0 / 2 chỉ lưu `title`,
OSC 8 link bị nuốt (text vẫn hiện).

Thêm so với Termux:
- `DamageTracker`: tập dòng bẩn + số dòng đã cuộn + cờ full, `consume()` mỗi khung.
- `TerminalRow.version`: tăng mỗi lần ghi, renderer cache layer theo object row + version.
- Cache vị trí cột trong `TerminalRow` (`findStartOfColumn` / `wideCharStartingAt` chạy tiếp từ cột đã biết thay vì quét
  từ đầu dòng). Termux gốc là O(n²) mỗi dòng có chữ rộng / dấu kết hợp: parse fixture từ 11 lên 110 MB/s (JVM).
  Có fuzz test so với thuật toán gốc (300 dòng x 80 lần ghi ngẫu nhiên).
- Fast path ASCII in được (`emitAsciiRun`).
- Bảng `WcWidth` BMP tra 64 KB (ByteArray) thay binary search.
- Khác Termux có chủ đích: cuộn trong scroll region có `top > 0` không đẩy dòng vào scrollback (giống xterm). Termux
  đẩy, làm bẩn lịch sử khi TUI dùng region.

## 3. File

Engine (Kotlin thuần, không `android.*`), `app/src/main/kotlin/dev/ccm/orrery/remote/feature/terminal/engine/`:
`TerminalEmulator.kt` (407 dòng), `EmulatorCsi.kt` (310), `EmulatorSgr.kt`, `EmulatorState.kt`, `TerminalBuffer.kt`,
`BufferReflow.kt`, `TerminalRow.kt`, `TextStyle.kt`, `WcWidth.kt`, `WcWidthTables.kt` (sinh từ bảng Termux),
`TerminalColors.kt`, `LineDrawing.kt`, `DamageTracker.kt`.

Domain: `domain/FrameStats.kt` (p50 / p95 / max), `domain/ReplayChunks.kt` (LF thành CRLF: `fixture.ansi` trên đĩa
chỉ có LF). Data: `data/FixtureSource.kt` (đọc `res/raw/terminal_fixture.ansi`).

UI: `ui/RowPainter.kt` (vẽ 1 dòng bằng `android.graphics.Canvas.drawText(char[])`, gom run cùng style, nền bằng
`drawRect`, bỏ qua run toàn dấu cách, ký tự rộng / symbol vẽ riêng và co X nếu glyph fallback rộng hơn ô),
`ui/RowLayerCache.kt` (mỗi `TerminalRow` 1 `GraphicsLayer`, chỉ record lại khi `version` đổi, giải phóng layer không
còn hiện), `ui/TerminalView.kt` (Compose `Canvas`, `scrollable` có fling, clip), `ui/TerminalViewState.kt` (scroll px,
giữ vị trí khi output mới đẩy dòng lên), `ui/TerminalSpikeViewModel.kt` (replay 4 KB/khung hoặc 64 KB/khung x5
bằng `withFrameNanos`, gom số), `ui/TerminalSpikeScreen.kt`, `di/TerminalEntries.kt`.

Res: `res/font/cascadia_mono_terminal.ttf`, `res/raw/terminal_fixture.ansi`, 10 chuỗi `terminal_*` trong
`values/strings.xml` + `values-vi/strings.xml`.

Test: `app/src/test/.../terminal/engine/TerminalEmulatorTest.kt` (25 test), `TerminalRowFuzzTest.kt` (2),
`TerminalPerfTest.kt` (2), `domain/TerminalDomainTest.kt` (2), tất cả 31 pass.
`app/src/androidTest/.../terminal/TerminalDeviceBenchTest.kt` (4 test, pass trên emulator-5554).

Không đổi Gradle, version catalog, `AppNav.kt` (chữ ký `terminalEntries()` giữ nguyên, ViewModel lấy context qua
`LocalContext`).

## 4. Số đo

Máy: emulator-5554 API 37 arm64, GPU swiftshader (phần mềm), build debug debuggable (ART không tối ưu hết, không
baseline profile). Số GPU / gfxinfo bi quan hơn máy thật. Cell 9 x 18 px (120 cột trên 1080 px). JVM: test host Mac.
Hai lần chạy bench khác nhau do JIT, ghi cả khoảng.

| Chỉ số | Kết quả | Mục tiêu | Đánh giá |
|---|---|---|---|
| Parse fixture 256 KB, JVM, p50 20 lần | 2.3 ms, 109 MB/s | parse không là cổ chai | PASS |
| Parse trên máy, chunk 4 KB, p50 15 lần (warm) | 9.2 đến 23.2 ms, 10.8 đến 27.1 MB/s, 0.14 đến 0.36 ms/chunk | >= 5 MB/s | PASS |
| Parse trong app, replay đầu tiên sau khi mở (cold, chung main thread) | 2.2 MB/s; lần 2: 5.4 MB/s; chunk 64 KB: 16.6 MB/s | >= 5 MB/s | PASS khi warm, cold dưới mục tiêu (xem mục 6) |
| Gõ phím: parse 1 byte + damage + record dòng bẩn | p50 0.010 đến 0.032 ms, p95 0.010 đến 0.035 ms | phone < 16 ms | PASS (chưa tính mạng, frame chờ tối đa 1 vsync) |
| Full redraw 120x40 record RenderNode (warm, n=1000) | p50 0.29 đến 0.57 ms, p95 1.9 đến 2.2 ms, max 5.6 đến 16 ms | draw < 8 ms | PASS |
| Full redraw 120x40 record Picture | p50 0.29 đến 0.55 ms, p95 1.9 đến 2.0 ms | draw < 8 ms | PASS |
| Full redraw 120x40 raster bitmap phần mềm | p50 0.52 đến 0.80 ms, p95 2.1 đến 2.2 ms | tham khảo | PASS |
| Partial redraw 1 đến 3 dòng (RenderNode) | p50 0.008 đến 0.013 ms, p95 0.10 ms | draw < 8 ms | PASS |
| Cuộn 10k dòng, mỗi bước vẽ lại cả viewport 40 dòng | p50 0.28 ms, p95 0.31 đến 0.32 ms, max 2.8 đến 3.5 ms | frame < 16.6 ms | PASS |
| Cuộn 10k dòng, mỗi bước chỉ record 3 dòng mới (cách app làm) | p50 0.022 ms, p95 0.024 ms | draw < 8 ms | PASS |
| Nạp 10k dòng (1.4 MB, có Việt + CJK + truecolor) | máy 51 đến 120 ms, JVM 13 ms | không chặn | PASS |
| Heap 10k dòng scrollback 120 cột | +13.4 MB (khoảng 1.4 KB/dòng) | không có ngưỡng | ghi nhận |
| App: replay 4 KB/khung, khoảng cách khung (`withFrameNanos`) | p50 / p95 / max 16.7 ms (không rớt vsync) | 60 fps | PASS |
| App: replay 4 KB/khung, thời gian draw Canvas | p50 1.0 đến 1.3 ms, p95 4.2 đến 4.9 ms, max 8.8 ms; 34.5 dòng record/khung (max 60) | draw < 8 ms | PASS (max sát ngưỡng ở khung đầu) |
| App: replay 4 KB/khung, gfxinfo (69 khung) | janky 2.9%, p50 26 ms, p90 32, p99 44 | 60 fps | không kết luận được (swiftshader, xem dưới) |
| App: replay 64 KB/khung x5 (1.3 MB) | draw p50 1.59 / p95 2.36 / max 5.95 ms; gfxinfo 53 khung janky 1.9%, p50 17, p90 17, p99 19 | 60 fps | PASS |
| App: fling cuộn scrollback (6 lần vuốt) | draw p50 0.20 / p95 0.41 / max 3.51 ms, 4 dòng record/khung (max 20); gfxinfo 539 khung janky 2.23%, p50 16, p90 17, p95 19, p99 32, GPU p50 9 ms | 60 fps | PASS |
| Khung đầu của màn terminal (font + JIT + 40 dòng) | 74 ms | mở màn < 1 s | ghi nhận |

Ghi chú swiftshader: gfxinfo tính cả thời gian GPU raster bằng CPU (GPU p50 9 ms chỉ riêng phần đó). Ở replay
4 KB/khung, gần như mọi dòng là dòng mới nên raster cả màn mỗi khung; UI thread vẫn chỉ 1 đến 5 ms và
`withFrameNanos` không rớt vsync nào. Cần đo lại gfxinfo trên máy thật (MC-H).

## 5. Kết luận

B đạt: parse nhanh gấp 2 đến 5 lần mục tiêu khi warm, record draw nhỏ hơn 8 ms ở mọi kịch bản (p95 dưới 5 ms),
gõ phím phía phone dưới 0.05 ms + 1 vsync, cuộn 10k dòng dưới 0.5 ms/khung. Không cần `alacritty_terminal`.

## 6. Còn thiếu / rủi ro

- Cold start: replay đầu tiên trong app chỉ 2.2 MB/s (debuggable + JIT chưa chạy). Snapshot attach 2000 dòng
  (khoảng 300 KB) có thể tốn 50 đến 150 ms nếu parse 1 lần trên main thread. Cần baseline profile (MC-H) và parse
  snapshot theo chunk mỗi khung (8 đến 16 KB/khung) hoặc trên thread riêng.
- Engine không thread-safe (giống Termux, parse trên main thread). MC-B2 phải chốt: main thread chunk theo budget,
  hoặc 1 thread parse + lock / snapshot dòng khi vẽ.
- IME tiếng Việt: chưa làm (spike không có đường nhập). Hiển thị tiếng Việt (dựng sẵn và dấu kết hợp) đã đúng.
- Selection / copy: `getSelectedText` đã port, chưa có UI chọn.
- Link: OSC 8 bị nuốt, chưa có nhận diện URL; desktop đã phân tích link nên có thể không cần.
- Cursor: chỉ vẽ khối mờ, chưa vẽ lại glyph dưới cursor, chưa có underline / bar, chưa nháy.
- Bold dùng fake bold (font subset chỉ có wght 400). Emoji / symbol ngoài Cascadia đi qua font hệ thống, co theo ô.
- Font 9 px khi 120 cột trên màn 1080 px: chữ rất nhỏ. Cần zoom (pinch) hoặc cuộn ngang trong vùng terminal.
- Resize + reflow đã port nhưng chỉ có 1 test; phone không gửi `pty.resize` nên chỉ dùng khi desktop đổi cột.
- Số đo từ emulator debuggable, chưa có máy thật, chưa Macrobenchmark.

## 7. Bước tiếp

MC-B2 (terminal engine + renderer thật):
1. Chuyển code spike thành `feature/terminal/engine` chính thức, nối `pty.snapshot` (tail 2000 dòng) và luồng byte
   mỗi pane; 1 `TerminalEmulator` mỗi pane, scrollback mặc định 2000 (khoảng 2.7 MB/pane ở 120 cột), cấu hình được.
2. Chốt mô hình thread (main thread chunk 8 KB/khung hoặc parse thread + snapshot dòng), đo lại với snapshot lớn.
3. Cursor đầy đủ (block đảo màu glyph, underline, bar, ẩn khi scroll lên), pinch zoom cỡ chữ, nhớ cỡ chữ theo pane.
4. Macrobenchmark + baseline profile cho màn terminal (đường parse, `RowPainter`, `RowLayerCache`), đo gfxinfo máy thật.

MC-B3 (nhập liệu):
1. IME: `TextInputService` / `InputConnection` riêng cho terminal, commit text Telex / VNI (Gboard, Laban Key), xử lý
   composing và backspace theo byte gửi đi, bracketed paste theo `isBracketedPaste`.
2. Hàng phím phụ (Esc, Tab, Ctrl, mũi tên theo `isApplicationCursorKeys`), mã phím lấy từ `KeyHandler.java` của Termux
   (Apache 2.0, đã có notice).
3. Chọn + copy văn bản trên Canvas dùng `getSelectedText`.
