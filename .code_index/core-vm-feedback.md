# core-vm feedback: phản hồi theo thời gian (WP-04.16, O6)

Đường vào: `apps/core/crates/core-vm/src/feedback.rs`. Thuần, không timer, không đồng hồ thật (`now_ms` tiêm từ ngoài).

- `phase(elapsed_ms) -> Phase`: `None` < 100, `DisableOnly` < 1000, `Spinner` 1000..=3000, `StepLabel` > 3000.
- `shown(elapsed_ms)`: áp hoãn `DEFER_MS` = 200 ms trước mỗi chỉ báo. Spinner hiện từ 1200, StepLabel từ 3201; lúc chưa tới giữ phase trước. `shown` không bao giờ vượt `phase`.
- `Phase::{disables_input, has_indicator, keeps_width}`: nút giữ nguyên bề rộng từ `DisableOnly` trở đi.
- `Pending { begin(now), end(), phase(now), shown(now), next_change_ms(now) }`: vỏ hẹn lần vẽ kế bằng `next_change_ms`, feature không tự đặt timer.
- Test `feedback_phase_boundaries` (99, 100, 999, 1000, 3000, 3001), `feedback_defer_200ms`, `feedback_pending_*`.

Win dùng qua `apps/win/src/ui/kit/feedback.rs` (`native-win.md`).

## Lint feature

`scripts/lint-feedback.mjs` quét `apps/win/src/features` và `apps/mac/Sources/Feature*` (bỏ file test), test `scripts/lint-feedback.test.mjs`.
- `fullscreen-spinner`: spinner (`Spinner::`, `ProgressView`, `LoadingOverlay`...) có khối full-size (`size_full`, `inset_0`, `maxHeight: .infinity`, `ignoresSafeArea`...) trong 6 dòng quanh.
- `own-timer`: `.timer(`, `thread::sleep`, `Task.sleep`, `Timer.scheduledTimer`, `asyncAfter`...
- Ngoại lệ hợp lệ (hover delay, poll nền): ghi `scripts/lint-feedback.allow`, mỗi dòng `đường-dẫn luật` (bỏ luật = cả file).

Report `.planning/native-ui/wp/WP-04.13-04.16-shared-report.md`.

WP-09.18: `scripts/qa-fast.mjs` chạy `lint-feedback.test.mjs` rồi `lint-feedback.mjs` khi diff chạm `apps/win/src/features/**/*.rs`, `apps/mac/Sources/Feature*/**/*.swift` hoặc `scripts/lint-feedback.*` (cờ `lintFeedback`, dòng "native checks" của `--dry`). Test có case CLI: copy script vào temp dir, mẫu đúng exit 0, mẫu sai exit 1 (win + mac). Checklist tay G4: `.planning/native-ui/qa/feedback-timing.md` (`QA-FB-01..22`).
