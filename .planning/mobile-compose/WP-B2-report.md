# WP MC-B2 report: terminal engine (`feature/terminal`)

Ngày 2026-12-15. Worktree `.claude/worktrees/mc-b2`, nhánh `wp/mc-b2` (từ master b12b33e6). Port 1:1 từ
`apps/mobile/lib/remote/pty_stream.dart`, `ui/terminal/pty_snapshot.dart`, phần logic `anchored_terminal.dart` và
phần xử lý event của `terminal_pane.dart`. Chưa commit.

## File

Main, `app/src/main/kotlin/dev/ccm/orrery/remote/`:

| File | Vai trò |
|---|---|
| `feature/terminal/api/TerminalRoute.kt` | `TerminalRoute(machineId, paneKey, sessionId?)` (NavKey, chưa đăng ký entry, MC-B3 làm) |
| `feature/terminal/api/TerminalSession.kt` | `TerminalSession` (frames, status, history, input, sendQueued, dropQueued, close), `TerminalSessions.open(...)`, `TerminalLimits` (MAX_ATTACH 4, coalesce 30 ms, tail 64 KiB, queue 8 KiB, scrollback 5000) |
| `feature/terminal/domain/PtyEvents.kt` | `PtyItem` (Output / Event), `PtySnapshot.parse`, `PtyJson` |
| `feature/terminal/domain/TerminalStatus.kt` | Trạng thái pane thuần: desk cols / rows, exited + code, error, queued (giống `_onEvent` của `terminal_pane.dart`) |
| `feature/terminal/engine/RowCells.kt` | Interface `RowCells` (TerminalRow và FrozenRow cùng implement), `FrozenRow` bất biến |
| `feature/terminal/engine/RowFreezer.kt` | Đóng băng dòng: dòng không đổi (cùng object + version) dùng lại bản cũ; cache history LRU 512 dòng |
| `feature/terminal/engine/TerminalFrame.kt` | Ảnh chụp bất biến cho UI: screen rows, cursor, modes, transcriptRows, scrollCounter, damage |
| `feature/terminal/engine/TerminalModel.kt` | Bọc emulator + lock: `append` (chia lát 16 KiB), `resetForReady`, `fit`, `applySnapshot`, `frame()`, `history()` |
| `feature/terminal/engine/SnapshotApply.kt` | `SNAPSHOT_RESET`, `READY_RESET`, `fitTo`, `clearBuffers`, `applySnapshot` |
| `feature/terminal/data/PtyAttachment.kt` | 1 stream: feed (Channel UNLIMITED, đúng thứ tự byte + event), tail 64 KiB, queue 8 KiB |
| `feature/terminal/data/PtyStreams.kt` | Port `PtyStreams` mỗi máy, implement `MachinePty` |
| `feature/terminal/data/PaneTerminal.kt` | `TerminalSession` thật: bơm feed vào `TerminalModel` trên dispatcher parse riêng, publish `TerminalFrame` |
| `feature/terminal/data/TerminalHub.kt` | `TerminalSessions`: lấy `MachineBundle`, attach với tail cache, tạo `PaneTerminal` |
| `feature/terminal/di/TerminalModule.kt` | Module lazy: `ptyFactory` cho RemoteHost, `sessions` |
| `remote/host/MachinePty.kt` | Interface `MachinePty` (tails, suspendAll, resumeAll, dispose), `NoPty`, `PtyFactory` |
| `remote/wire/PtyFeed.kt` | `PtyFeed.Output` / `PtyFeed.Event` (event có `t` bắt đầu `pty.`) |

Sửa trong feature terminal: `engine/TerminalRow.kt` (implement `RowCells`, đổi `lineWrap` thì tăng `version`),
`engine/TerminalBuffer.kt` + `BufferReflow.kt` (anchored grow), `engine/TerminalEmulator.kt` (cờ `anchorOnGrow`,
sửa bug fast path), `ui/RowPainter.kt` + `RowLayerCache.kt` (nhận `RowCells`), `ui/TerminalViewState.kt` +
`TerminalView.kt` + `TerminalSpikeViewModel.kt` (màn spike chạy trên engine mới, parse ngoài main thread).

Test, `app/src/test/kotlin/dev/ccm/orrery/remote/feature/terminal/`:
`data/PtyBed.kt`, `data/PtyStreamsTest.kt` (9), `data/PtyStreamsLifecycleTest.kt` (8),
`data/TerminalHostWiringTest.kt` (1), `domain/TerminalStatusTest.kt` (1), `engine/SnapshotAndAnchorTest.kt` (8),
`engine/TerminalModelTest.kt` (6), `engine/TerminalThreadPerfTest.kt` (2). Sửa `remote/connection/Fakes.kt`
(FakeServer: `pushPty`, `ptyClaims`, `hub`, `hubOverflow`, trả `pty.attach` / `pty.detach` kiểu hub như Flutter).

## Hành vi (giữ nguyên Flutter)

- Max 4 attach mỗi máy; attach thứ 5 ném `RemoteCommandException("limit")` (Flutter cũng chỉ từ chối, không LRU;
  workspace Flutter tự lấy 4 pane đầu `take(maxAttach)`, MC-B1 làm giống thế qua `TerminalLimits.MAX_ATTACH`).
- `pty.attach` gửi `stream`, `sessionId`, `cols`, `rows`, `caps: ["pty.snapshot"]`. Không bao giờ gửi `pty.resize`.
- Input: lần đầu gửi ngay (frame kind 2), sau đó gom trong 30 ms; `claim` OR qua cả lô.
- Mất kết nối: input vào queue max 8 KiB, phát `pty.queued` (bytes); chủ nhân bấm gửi (`sendQueued`) hoặc bỏ
  (`dropQueued`, `pty.flushed` bytes 0). Không tự gửi khi nối lại.
- Suspend: `pty.detach` từng stream, xoá input đang gom, input sau đó bị bỏ (không queue). Resume: attach lại.
- Nối lại (session ready mới): attach lại mọi stream không suspend; lỗi thì phát `pty.error`.
- `pty.ready` xoá tail và reset emulator (`ESC[0m ESC[3J ESC[2J ESC[H`) rồi fit theo cols / rows desktop.
- `pty.snapshot` thay tail bằng `data`; emulator: reset mode, xoá 2 buffer, home, fit, ghi data (như `applySnapshot`).
- `pty.overflow`: detach (bỏ qua `notFound`) rồi attach lại; desktop gửi `pty.ready` + ring nên mỗi dòng hiện 1 lần.
- Tail 64 KiB mỗi pane đi vào `MachineStore.tailsSource` (cache A5 qua `CacheBlobStore`, không thêm bảng Room,
  không đổi schema).
- Anchored grow: desktop tăng số dòng mà cột giữ nguyên thì không kéo scrollback xuống, dòng mới thêm ở dưới,
  cursor giữ chỗ (ConPTY repaint không mất dòng). Co lại / đổi cột giống Termux.

## Mô hình thread (sửa cold-parse của spike)

- Mỗi `PaneTerminal` có 1 dispatcher `Dispatchers.Default.limitedParallelism(1)`; mọi parse chạy ở đó, main thread
  không bao giờ parse.
- `TerminalModel` khoá bằng `synchronized`, `append` chia lát 16 KiB nên lock chỉ giữ khoảng 0.2 ms (warm) mỗi lát.
- Sau mỗi lô (max 256 KiB hoặc hết item đang có), parse thread dựng `TerminalFrame` bất biến và đẩy vào `StateFlow`
  (conflated). UI chỉ đọc frame, không chạm emulator. Dòng không đổi dùng lại cùng `FrozenRow` nên
  `RowLayerCache` (khoá theo identity) không record lại.
- Scrollback: UI gọi `history(from, to)` (lock ngắn, copy vài chục dòng). Nếu output đang chạy, history có thể lệch
  1 frame so với `frame.screen`; `followOutput` vẫn bù theo `scrollCounter` như spike.

## Số đo (JVM, Mac host, `TerminalThreadPerfTest` + `TerminalPerfTest`)

| Chỉ số | Kết quả |
|---|---|
| Snapshot 2000 dòng (214 KiB, SGR + truecolor + tiếng Việt + CJK), JVM mới (process riêng, cold) | 21.9 ms, 9.5 MB/s |
| Cùng snapshot, warm p50 (20 lần) | 2.07 ms, 100.9 MB/s |
| Parse 643 KiB trên thread khác, UI gọi `frame()` liên tục | parse 8.0 ms; `frame()` p50 0.013 ms, p95 0.019 ms, max 6.3 ms (lần đầu, JIT) |
| `history(-40, 0)` trong lúc parse | p50 dưới 0.001 ms, max 0.010 ms |
| Fixture 256 KiB (spike) | p50 2.28 ms, 109.8 MB/s (không đổi so với spike) |

Cold / warm khoảng 10 lần trên JVM. Trên máy debuggable spike đo cold 2.2 MB/s: snapshot 214 KiB khoảng 100 ms, nay
chạy trên parse thread nên không còn chặn khung hình; UI vẫn hiện frame trước (tail cache) trong lúc chờ.

Baseline profile: hoãn sang MC-H2. Thêm module `baselineprofile` cần plugin + Macrobenchmark + thiết bị /
managed device, không rẻ trong WP này.

## Bug engine đã sửa

`TerminalEmulator.emitAsciiRun`: khi chữ ASCII chạm cột cuối ở dòng đáy, `emitCodePoint` wrap + cuộn nhưng
`rowIndex` không đổi nên biến `row` vẫn trỏ dòng cũ (đã lên scrollback); các ký tự sau ghi vào dòng cũ, dòng mới
chỉ có ký tự đầu và cuối. Sửa: sau `emitCodePoint` luôn lấy lại `row = screen.row(cursorRow)`. Test
`longLineWrappingAtTheBottomFillsEveryRow`.

## Khác Flutter

- Byte pty và event `pty.*` đi chung 1 luồng có thứ tự (`PtyFeed` trong `RemoteSession` → `MachineConnection.ptyFeed`
  → `PtyAttachment.feed`). Kotlin tách `events` / `ptyOutput` thành 2 SharedFlow nên thứ tự giữa chúng không đảm bảo;
  Flutter dựa vào stream sync. `pty`, `events` cũ giữ nguyên.
- `PtyAttachment.feed` là Channel 1 người đọc (Flutter là broadcast output + events). `PaneTerminal` là người đọc.
- `initialTail` (tail từ cache) được đẩy vào feed thành Output đầu tiên (Flutter ghi `handle.tail` sau khi subscribe).
  Tránh ghi trùng byte đến giữa attach và subscribe.
- Event `pty.queued` / `pty.flushed` / `pty.error` do phone tự sinh cũng đi qua feed, nên đúng thứ tự với byte.
- Không port: `terminal_fit_test`, `terminal_glyphs_test`, `terminal_pane_test`, `terminal_u2_test` (UI / font, MC-B3).
  `anchored_terminal_test` "fitTo resize khi khác size" đổi sang kiểm `damage.full` (không có `onResize`).

## Test

- Lệnh đủ `./gradlew -Porrery.skipRust=true :app:testDebugUnitTest :app:verifyRoborazziDebug :app:assembleDebug`:
  BUILD SUCCESSFUL. `testDebugUnitTest` 285 test, 0 fail, 0 skip (gồm Konsist `LayerRulesTest`,
  `DesignSystemRulesTest`). 35 test mới của WP này, port đủ 15 case `pty_test.dart`,
  3 case `pty_snapshot_test.dart`, 5 case `anchored_terminal_test.dart`, thêm: tail cap, initialTail, frame
  sharing, history, torn-row đa luồng, wiring RemoteHost (foreground / background / lock + tail cache mở trước).
- Test cũ của spike (`TerminalEmulatorTest` 25, fuzz 2, perf 2, domain 2) vẫn xanh với `anchorOnGrow = true` mặc định.

## Dòng lead phải nối tay vào file chung

1. `core/di/AppGraph.kt`:
   - import `dev.ccm.orrery.remote.feature.terminal.di.TerminalModule`
   - thêm `val terminal: TerminalModule by lazy { TerminalModule({ host.bundle(it) }, appScope) }`
   - `RemoteHost(...)` thêm tham số `ptyFactory = terminal.ptyFactory`
2. `remote/host/RemoteHost.kt`: `MachineBundle` thêm `val pty: MachinePty`; ctor thêm
   `ptyFactory: PtyFactory = { _, _ -> NoPty }`; `bundle()` tạo `pty` trước store và truyền
   `tailsSource = pty::tails`; `setLive` (suspendAll trước disconnect, resumeAll sau connect), `peek` finally
   (suspendAll trước disconnect), `forget` + `dispose` (`pty.dispose()` trước connection), `setForeground`
   (true: goForeground rồi resumeAll; false: suspendAll rồi goBackground), `setLocked` (khoá: disconnect rồi
   suspendAll; mở: connect rồi resumeAll). Thứ tự y như `remote_host.dart`.
3. `remote/session/RemoteSession.kt`: thêm `ptyFeed` (emit Output cạnh `ptyFlow`, emit Event cho JSON `pty.*` sau
   `eventFlow`).
4. `remote/connection/MachineConnection.kt`: thêm `ptyFeed` + 1 forwarder trong `bringUp`.
5. File mới `remote/host/MachinePty.kt`, `remote/wire/PtyFeed.kt`.
6. Test `remote/connection/Fakes.kt`: thêm `ptyClaims`, `hub`, `pushPty`, `hubOverflow`, nhánh `pty.attach` /
   `pty.detach`; echo PTY_IN đi qua `pushPty`.
7. Không đổi `AppNav.kt` (chữ ký `terminalEntries()` giữ nguyên), không đổi Room schema, không thêm string.

## Chưa làm / việc tiếp

- MC-B3: đăng ký entry `TerminalRoute`, UI thật (cursor, zoom, IME, selection) dựa trên `TerminalSession`.
- MC-B1: mở tối đa `TerminalLimits.MAX_ATTACH` pane, đóng `close()` khi pane rời màn.
- Chưa chạy emulator / máy thật cho WP này (engine-only); màn spike đã chuyển sang `TerminalModel` + parse thread.
- MC-H2: baseline profile + Macrobenchmark cho đường parse / `RowPainter`.
