# S6 UniFFI stream (mac), REPORT

WP-06.S6, SPEC-06 mục 7.2. Đo ngày 09/12/2026.

## Môi trường

- Máy: Apple M5, 24 GB RAM, macOS 27.2.1, Xcode 27.2 (27B52), Swift 6.4.2, cargo 1.99.1.
- UniFFI `=0.33.0` (proc-macro, library mode, `uniffi.toml` đặt module `OrreryFFI`, `experimental_sendable_value_types = true`).
- Rust profile `qa` (inherits release, `panic = "unwind"`); Swift cấu hình `QA` (`-O`) cho bench, `Debug` cho test.
- Lúc đo máy có 2 agent khác build song song (load average 3,3 đến 5,4); số CPU là số thật trên máy đang bận.

## Kết quả 7 kịch bản

| # | Kịch bản | Đạt | Số đo | Kết luận |
|---|---|---|---|---|
| 1 | 300 terminal + 50 agent, 200 event/s, gộp frame 16 ms, 60 s | CPU < 5% một nhân; không frame > 33 ms | CPU 1,01% (không heartbeat), 2,46% (có heartbeat MainActor 8 ms); 52 frame/s; độ trễ emit tới apply xong p50 0,18 ms, p95 0,71 ms, p99 0,77 ms, max 1,89 ms; 0 frame > 33 ms; apply p95 0,022 ms; MainActor trễ max 5,4 ms | ĐẠT |
| 2 | 2 000 event/s, chế độ tải nặng flush 300 ms, 10 phút | không treo, không frame > 50 ms, RAM ổn định | 600 s, 1 954 frame (3,3 frame/s, heavy = yes); độ trễ p95 4,19 ms, max 6,24 ms; 0 frame > 50 ms; CPU 1,23%; footprint 3,0 MB lúc đầu, 4,2 MB lúc cuối, max 4,5 MB, dốc nửa sau 0,125 MB/phút; 0 overflow, 0 gap | ĐẠT (xem ghi chú RAM) |
| 3 | Cửa sổ ẩn (`set_visible(false)`), 200 event/s, 60 s | 1 frame / giây; CPU < 1% | 59 frame / 60 s (1,0 frame/s); CPU 0,16% | ĐẠT |
| 4 | 1 `FrameDto` 100 hàng qua UniFFI (lift + Swift apply) | < 1 ms p95; ghi byte/s | 11 147 byte / frame; lift + apply p50 0,202 ms, p95 0,224 ms, p99 0,266 ms, max 0,544 ms (3 000 lần, QA); Rust dựng frame 15,9 µs; byte qua FFI 61 454 B/s ở 200 event/s, 105 366 B/s ở 2 000 event/s (tải nặng) | ĐẠT |
| 5 | Callback thread Rust tới `AsyncStream` tới MainActor | thứ tự giữ 100%; huỷ `Task` không rò | `testOrderKeptThroughAsyncStream`: ≥ 500 frame, 0 lần rev lệch (`rev[i] == rev[i-1] + 1`), 0 gap; `testCancelConsumerReleasesEverything`: sau huỷ consumer + `stop()`, `FrameBridge`, `MonitorStore`, `StreamRunner` đều về `nil` (weak), Rust thả observer (`observer_attached() == false`) | ĐẠT |
| 6 | Huỷ async UniFFI giữa chừng (Rust ngủ 2 s) | future Rust drop < 50 ms | Huỷ `Task` thường: future KHÔNG bị drop, chạy hết 2 s (huỷ tới xong 1 899 ms), trả kết quả bình thường. Có `CancelToken` + `withTaskCancellationHandler`: future xong với `Cancelled` sau 0,18 ms rồi được free | HỎNG cách thường; ĐẠT với `CancelToken` (cần chủ nhân duyệt) |
| 7 | Build Swift 6 strict với bindings 0.33 | 0 cảnh báo ngoài `OrreryFFI` | clean build Debug: 0 cảnh báo toàn bộ (kể cả `OrreryFFI`); S6Kit, s6bench, S6KitTests chạy `-swift-version 6` (strict complete), `OrreryFFI` `-swift-version 5` + `minimal`; log `s6-build.log` | ĐẠT |

Phương án Swift kéo (`read_rows(since_rev)`) không cần vì mục 1 đạt. `VmHandleFfi::read_rows` + `start_pull` vẫn có trong crate giả, có test Rust (`pull_reads_full_on_mismatch`), chưa đo phía Swift.

## Panic qua biên UniFFI

| Trường hợp | Kết quả (test) |
|---|---|
| Hàm export panic, không tự bắt (`panic_raw`) | UniFFI tự `catch_unwind`, Swift nhận `UniffiInternalError.rustPanic("raw boom")` (throw được vì hàm trả `Result`); hàm không trả `Result` thì binding dùng `try!` nên app chết |
| Hàm bọc `guard` (`catch_unwind` + map `SpikeError::Internal`) | Swift nhận `SpikeError.Internal("guarded boom")`, có type |
| `async fn` panic (`panic_async`) | Swift nhận lỗi chứa "async boom", không treo |
| Panic trong pump (`inject_panic`) | pump bắt bằng `catch_unwind`, `panics_caught = 1`, xin full frame, stream chạy tiếp (`testPumpPanicIsCaughtAndStreamContinues`) |
| Panic trong callback observer (test Rust) | bắt quanh `on_frame`, pump sống tiếp (`pump_orders_frames_and_survives_panics`) |

Kết luận: với `panic = "unwind"` mọi panic qua biên đều thành lỗi Swift. Release theo SPEC-00 mục 6 là `panic = "abort"`, khi đó các nhánh trên làm app chết; spike không đổi giá trị này.

## Phát hiện và đề xuất

1. **UniFFI 0.33 Swift không huỷ future khi `Task` bị huỷ.** Mã sinh `uniffiRustCallAsync` dùng `withUnsafeContinuation` không có cancellation handler; nhánh `CALL_CANCELLED` là `fatalError("Cancellation not supported yet")`. Đề xuất cho `ffi-swift`: hàm async dài (git, diff, search) nhận thêm `CancelToken` (object UniFFI), `ApiGateway` bọc `withTaskCancellationHandler { ... } onCancel: { token.cancel() }`; đo được 0,18 ms. SPEC-06 mục 2.4 câu "UniFFI drop future Rust (chưa kiểm ở 0.33)" cần sửa theo kết quả này.
2. **Lift chạy trên thread Rust.** `FfiConverterTypeFrameDto_lift` chạy trong callback, tức trên thread pump; MainActor chỉ chạy `store.apply` (p95 0,02 ms ở 200 event/s, 0,32 ms ở tải nặng). Không có việc nặng trên MainActor.
3. **Hàng đợi > 120 frame.** `FrameBridge` đếm pending; vượt 120 thì gọi `vm.resync()` và bỏ mọi frame tới khi có full frame có `rev` lớn hơn frame gây tràn (`dropThroughRev`). Bản đầu chỉ chờ "full frame bất kỳ" thì full frame cũ còn trong hàng đợi xoá cờ sớm; test `testOverflowTriggersResyncAndRecovers` (chặn MainActor 2 s để ép tràn) bắt được lỗi này.
4. **Binding 0.33 và Sendable.** Record / enum có `extension X: Sendable`; object UniFFI là `@unchecked Sendable` trong mã sinh (không phải mã của mình); protocol callback `VmObserver: AnyObject, Sendable`. `FrameBridge` chỉ giữ `let` + `Mutex` + closure `@Sendable`, không cần `@unchecked`.
5. **Ghi chú RAM mục 2.** Footprint tăng 1,2 MB trong 10 phút; phần lớn do chính bench giữ mẫu: heartbeat 8 ms lưu khoảng 75 000 `Double` (khoảng 0,6 MB) và 1 954 `FrameSample`. Phần stream không cấp phát tích luỹ (store giữ đúng 300 + 50 object). Số footprint là của tool dòng lệnh (không AppKit), không phải A1 của app thật.

## Lệnh đo

```
node core.mjs
xcodegen generate
xcodebuild build -scheme S6 -configuration QA -destination 'platform=macOS' -derivedDataPath build/dd -jobs 4
./run-bench.sh
xcrun xctrace record --template 'Time Profiler' --instrument 'os_signpost' --output s6.trace --time-limit 30s --launch -- build/dd/Build/Products/QA/s6bench push --label trace --rate 2000 --seconds 25
```

Tự kiểm:

```
cd rust && cargo test -j 4
xcodebuild test -scheme S6 -configuration Debug -destination 'platform=macOS' -derivedDataPath build/dd -jobs 4
```

## File kết quả

- `s6-frames.csv`: từng frame của s1 (200 event/s, 60 s), s3-hidden, s2 (2 000 event/s, 10 phút); cột `emit_to_recv_us` (dựng xong tới callback Swift nhận, gồm lower + lift), `recv_to_apply_us` (chờ MainActor), `apply_us`, `total_us`.
- `s6-bench.log`: dòng tóm tắt mọi kịch bản (lift, cancel, s1, s1-nohb, s3-hidden, s4-bytes-200, s4-bytes-2000, s2).
- `s6.trace` (11 MB): Instruments Time Profiler + os_signpost (interval `apply`, subsystem `dev.ccm.spike.s6`), 2 000 event/s, 25 s; 756 dòng os_signpost, 440 mẫu time-profile, bảng `potential-hangs` rỗng.
- `s6-build.log`: clean build Debug Swift 6 strict, 0 cảnh báo.

## Cấu trúc spike

- `rust/`: crate `s6ffi` (workspace riêng). `fakevm.rs` core-vm giả (300 terminal, 50 agent, delta gộp, `request_full`); `pump.rs` (`VmHandleFfi`, thread `s6-gen` + `s6-pump`, gộp 16 ms, 300 ms khi tải nặng ≥ 1 000 event/s, 1 000 ms khi ẩn, `catch_unwind` quanh dựng frame và callback); `asyncx.rs` (future ngủ có đếm drop, `CancelToken`); `lib.rs` (hàm export, `guard`).
- `Sources/S6Kit`: `FrameBridge` (VmObserver tới `AsyncStream`, max 120), `MonitorStore` (`@Observable`, mỗi hàng 1 object, chỉ gán field đổi), `StreamRunner`, `Bench`, `Micro`, `ProcessMetrics`, `Clock`.
- `Sources/s6bench`: tool đo. `Tests/S6KitTests`: 11 test.
- `core.mjs`: build Rust + sinh binding vào `gen/` (bỏ qua git). `run-bench.sh`: chạy cả bộ đo.
