# MAC-03.10M-a Vẽ SwiftTerm (mac)

## Đã làm
- Byte PTY đi C ABI thẳng vào SwiftTerm, theo kết luận S2 (không gom `PaneFeed` theo display link): Rust gọi cb trên IO thread, Swift `TerminalView.feed(byteArray:)` ngay trên thread đó (SwiftTerm thread-safe).
- `OrreryBridge/HotBytes.swift`: router `paneId -> handler`, cài `orrery_term_set_byte_cb` 1 lần ở `register` đầu, `shutdown()` gọi `orrery_term_clear_byte_cb`.
- `OrreryBridge/TerminalHub.swift`: `TerminalHub.openHot(_:cols:rows:paneId:)` (default rơi về `open`, fake test không vỡ), `FfiTerminalHub.openHot` gọi `TermHubFfi.openHot`, `HubPane.setReadPaused` (default rỗng; FFI gọi `setReadPaused`).
- `FeatureTerminal/PaneFeed.swift`: `open()` đăng ký paneId, `close()` huỷ, đếm chunks / bytes, view giữ weak.
- `FeatureTerminal/TermTheme.swift`: `apply(Palette, to:)` từ `palette.terminal` + `applyFont`; `TerminalRegistry` gọi (bỏ code trùng).
- `FeatureTerminal/HubTerminalView.swift`: `start` dùng `openHot`, `close` huỷ feeder; `.data` event vẫn feed (fallback hub không hot).
- `scripts/mac-core.mjs`: copy `ffi-swift/include/orrery_term.h` vào Headers xcframework + thêm `header "orrery_term.h"` vào modulemap; `sourceFiles` tính cả `.h` cho cache key. Chạy `--force` xong, symbol C import được.
- Dùng lại HubTerminalView / TerminalRegistry / KeyReserving; không viết bản thứ 2.

## Test (thật)
- `ORRERY_PERF=1 swift test --filter "FeatureTerminalTests|HotBytesTests"`: 18 test, 0 lỗi.
- Mới: `FeatureTerminalTests/PaneFeedTests.swift` (7 + 3 perf), `OrreryBridgeTests/HotBytesTests.swift` (2, gồm live: core thật, shell echo về qua C cb, 0 byte qua event stream, sau unregister + kill không còn byte).
- Số đo (debug build, M5): gõ tới nội dung có trong buffer p50 0,65 ms, p95 1,4 ms, max 1,9 ms (gate < 16 ms, chỉ assert khi `ORRERY_PERF=1`); 6 pane ẩn rảnh CPU 0,10 đến 0,16% (gate < 1%); flood 18 đến 20 MiB/s ở debug (S2 release 398 MiB/s; gate 10 MiB/s debug, 100 MiB/s release).
- Điểm đo typing không gồm vẽ + scanout (SwiftTerm vẽ bằng frame driver riêng).

## Treo / lệch spec
- SPEC-03 4.2 (PaneFeed gom display link 512 KiB/frame) không làm, theo S2 (G0 chờ chủ nhân duyệt); SwiftTerm frame driver không chạy khi view ẩn / không window nên pane ẩn không có display link.
- Backpressure: feed đồng bộ trên IO thread nên tự chặn; `pause_read` chỉ mới có hàm (`HubPane.setReadPaused`), chưa dùng cho pane ẩn (deadline chờ resume max 5s bên Rust; `term_hub` chỉ 2 worker).
- LRU Metal: không dùng, CoreGraphics mặc định (S2: RAM 9,9 MiB so với 22,9 MiB).
- Chưa gọi `HotBytes.shutdown()` khi tắt app (AppController do agent khác sửa).
- Chưa có snapshot 30 case grid parity, `xcodebuild test`, G5 ảnh chuẩn: ngoài phạm vi turn này; Galaxy `skyWell` `backgroundOpacity = 0` chưa nối (chưa thấy token).
- `requestOpenLink` / `clipboardCopy` vẫn bản cũ, thuộc 03.10M-b.
- Build lỗi tạm do FeatureGit / FeatureWorkspace của agent khác (đã chờ, rồi xanh).
