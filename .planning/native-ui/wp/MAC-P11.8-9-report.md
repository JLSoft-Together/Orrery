# MAC-P11.8 (Usage) + MAC-P11.9 (History + Recap), nửa mac

Module index: `.code_index/mac-usage-history.md`.

## Đã làm

### ffi-swift (file mới, không đụng core-vm)
- `apps/core/crates/ffi-swift/src/usage_ffi.rs`: `usage_change`, `usage_cache_hit_rate`, `usage_toggle_series`, `usage_select_day`, `usage_limits_stale`.
- `apps/core/crates/ffi-swift/src/history_ffi.rs`: `history_heat_grid`, `history_heat_level`, `history_tool_stats`, `history_resume_state`, `history_filter_sessions`, `recap_build`, `recap_csv_text` (kết quả là JSON string).
- `lib.rs`: chỉ thêm 2 dòng `mod` + 2 dòng `pub use`. `Cargo.toml` ffi-swift: `core-store` chuyển từ dev-dep sang dep, thêm `serde` (kéo theo 1 dòng `Cargo.lock`).

### Usage (WP-08.P11.8, USG-001 đến USG-015)
- Mở rộng `FeatureUsage`, không viết bản thứ 2. Dữ liệu từ `UsageViewDto` có sẵn trong frame (daily, previous, byModel, projectRows, modelSlots, unpriced) -> `CoreUsageDetail` (`OrreryBridge/CoreUsageDetail.swift`).
- Query đẩy xuống core: range (thêm 30 ngày), metric tokens / cost, series ẩn, project, model, ngày chọn (`CoreContexts.swift`, `RootView.swift:48`, `AppModel+Core.swift:64`).
- `UsageHero.swift`: tổng theo metric, so kỳ trước (`usage_change`), chip bật / tắt series (`usage_toggle_series`), nút bảng thay biểu đồ, chip "N message chưa có giá" khi metric cost.
- `UsageDailyChart.swift`: cột chồng trên `ChartModel` (kit), hover tooltip, bấm chọn ngày (`usage_select_day`), phím trái / phải, `accessibilityLabel` + value.
- `UsageModelsCard.swift`: màu theo `modelSlots`, bấm lọc model, "Chưa có giá" khi `unpriced > 0` (không tính chi phí).
- `UsageProjectTable.swift` + `UsageLogic.swift`: sort cột (name, tokens, cost, models, days, last), tìm, `KitBigList` (ảo hoá), bấm chọn project. `UsageProjectPicker.swift`: dialog chọn project có tìm. `UsageInfo`: popover giải thích cách tính.
- `UsageLimits.swift`: `QuotaCard` stale (`usage_limits_stale`): icon offline + chữ stale, không hiện %, không hiện reset / forecast (USG-013).
- Test id kitID: `chart.usage-daily`, `chip.usage-series-*`, `row.usage-model-*`, `row.usage-project-*`, `table.usage-projects`, `dialog.project-picker`, `popover.usage-info`, `badge.usage-stale-*`, `badge.usage-change`.

### History + Recap (WP-08.P11.9)
- Feed lịch sử: `OrreryBridge/HistoryFeed.swift` (`history.data|added`, `timeline.data`, `heatmap.data`, `toolstats.data`) vào `MonitorState.history`; lệnh `history.get`, `heatmap.get`, `timeline.get`, `toolstats.get` gửi khi mở trang (`AppModel+AgentTools.swift` `refreshHistory`).
- `FeatureDisk/HistoryFeedData.swift`: gộp session đã kết thúc vào danh sách, heat grid + tool stats (có error rate) từ core, `HistoryResume` (lý do chặn resume từ core). `HistoryModel.search` lọc bằng `history_filter_sessions` (gập dấu).
- `HistoryRecap.swift` + `HistoryRecapView.swift`: dialog `recap` (khoảng ngày / 7 ngày, bước ngày, thẻ cost / tokens / sessions / working, bảng theo ngày / model / project, copy Markdown, lưu CSV (UTF-8 BOM như web) và MD qua `NSSavePanel`). Không dựng token khi kỳ không có message: hiện "-" và nút copy / lưu bị khoá khi trống (HIS-013).

## Test thật
- `cargo test --offline -p ffi-swift --lib -- usage_ffi history_ffi`: 9 xanh.
- `node scripts/mac-core.mjs`: xong. `swift test` đủ bộ: 128 test (bundle cuối), 0 failure; test mới: `UsageStateTests` (8), `HistoryFeedTests` (7), `CoreUsageQueryTests` (1).
- Chưa chạy `xcodebuild`, chưa có snapshot mới (không chụp). Chưa chạy app thật.

## Treo / lệch spec
1. Feed lịch sử trong app thật: tap in-process (`core-http/src/tap.rs` `TAP_ALLOWED`) chưa cho `heatmap.get`, `timeline.get`, `toolstats.get`, và `EntityParts` (host-core) chưa mang history. Chỉ nguồn WS dev có đủ; production mac rơi về dữ liệu local (session live + spans) và dòng ghi chú "gaps". Cần việc phía host-core (ngoài phạm vi).
2. Chưa làm: HIS-006 TimelineChart, HIS-008 / 009 prompt search, HIS-010 AwayView, HIS-007 tìm tool không dùng (cần `ExtInventory`), HIS-002 / 003 resume thật (chưa có API mở pane `--resume` trong Router; nút Resume gọi closure `HistoryModel.resume`, mặc định không làm gì, đang bật khi core cho phép).
3. USG-010: chưa có kéo đổi độ rộng cột và phân trang (dùng ảo hoá thay phân trang). USG-011: chưa có phóng to / thu nhỏ dialog. USG-015: chưa có trạng thái lỗi riêng (không có nguồn lỗi), loading dùng InlineNote "đang quét".
4. Recap: `response` (median phản hồi) chưa đưa vào input; Markdown viết ở Swift (`RecapMarkdown`) vì web chỉ có ở `RecapDialog.vue`, chưa có bản core-vm.
5. Hiển thị số: `UsageBucket` Swift nay giữ `fast` để giá recap đúng; cost = tổng các bucket có giá, bucket chưa có giá không cộng (đã ghi ở popover và dòng recap).
6. Chuỗi UI: 78 key en / vi thêm vào `Localizable.xcstrings` (script ghi lại file, giữ nguyên định dạng inline của mục cũ).
