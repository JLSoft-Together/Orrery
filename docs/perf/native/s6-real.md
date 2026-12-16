# S6 trên core-vm thật (WP-02.16)

Đo ngày 16/12/2026. Lặp lại kịch bản 1 của spike S6 (`spikes/native/s6-uniffi-mac/REPORT.md`) trên pump thật của `host-core` + `core-vm`, qua đúng đường `VmFrame -> FrameDto::from -> VmObserver::on_frame` của `ffi-swift`.

## Cách đo

- Instruments không chạy được trong phiên agent, nên đo bằng test Rust: `apps/core/crates/ffi-swift/tests/frame_stream.rs`, test `stream_200_events_per_second_stays_under_5_percent_cpu`.
- Nguồn: `PumpSource` giả (snapshot 300 terminal + 50 agent), emitter 1 thread phát `TerminalUpdated` 200 event/s đổi `status` luân phiên. Pump, `Client`, `derive` (header, rail, inbox), flush policy là code thật. Observe `Header`, `Rail`, `Inbox`.
- CPU = `getrusage(RUSAGE_SELF)` (user + sys) chia wall clock: gồm cả thread emitter và test harness, nên là max của CPU phía core. Không gồm Swift (đã đo ở S6: lift + apply p95 0,22 ms).
- `dto_us` = thời gian `FrameDto::from` (dựng DTO trên thread pump).
- Lệnh (release không LTO để build nhanh, opt-level 3):

```
cd apps/core
ORRERY_S6_SECS=60 CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_PROFILE_RELEASE_OPT_LEVEL=3 \
  cargo test --release --locked -j 4 -p ffi-swift --test frame_stream stream_200 -- --nocapture
```

- Mặc định test chạy 10 s ở profile test (debug); max CPU debug 20%, release 5%.

## Kết quả (60 s, máy đang có agent khác build song song)

| Profile | Event | Frame | Full frame | Snapshot nguồn | CPU | dto p50 / p95 / p99 / max |
|---|---|---|---|---|---|---|
| release (opt 3, không LTO) | 12 002 (200/s) | 1 592 (26,5/s) | 1 | 1 | 2,24% | 29 / 95 / 134 / 197 us |
| debug (test) | 12 002 (200/s) | 1 537 (25,6/s) | 1 | 1 | 9,06% | 58 / 190 / 489 / 2 180 us |

- Đạt: CPU < 5% (release), chỉ 1 full frame (frame đầu) và 1 lần lấy snapshot suốt 60 s.
- `rev` liên tục (`rev[i] = rev[i-1] + 1`, `base_rev + 1 == rev`), không gap.
- `resync()` (test `first_frame_is_the_only_snapshot_until_resync`) sinh đúng 1 full frame và 1 lần lấy snapshot thêm.
- Slice dẫn xuất (`inbox`, ...) chỉ có khi view được observe (`derived_slices_only_ride_frames_of_observed_views`).
- Frame rate 26,5/s thấp hơn S6 (52/s) vì flush policy thật của `core-vm::client` gộp theo khung thời gian khác bản giả.

## Chưa đo

- Instruments Time Profiler / os_signpost trên app mac thật, byte qua FFI, phía Swift (đã có ở S6, chưa lặp lại trên core thật).
- Cửa sổ ẩn (`set_visible(false)`) và tải nặng 2 000 event/s trên core thật.
