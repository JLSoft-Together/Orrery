# mac Usage + History + Recap (MAC-P11.8, MAC-P11.9)

Report: `.planning/native-ui/wp/MAC-P11.8-9-report.md`. Logic thuần ở core-vm (`derive::usage`, `history::*`, `derive::recap`), vào mac qua ffi-swift; Swift chỉ vẽ.

## ffi-swift (file mới, không đụng core-vm)
- `apps/core/crates/ffi-swift/src/usage_ffi.rs`: `usage_change`, `usage_cache_hit_rate`, `usage_toggle_series` (giữ >= 1 series hiện), `usage_select_day` (bấm lại bỏ chọn, ngoài khoảng thì nil), `usage_limits_stale(updated_at, now_ms)` (30 phút, `LIMITS_STALE_MS`).
- `apps/core/crates/ffi-swift/src/history_ffi.rs`: trả JSON string. `history_heat_grid`, `history_heat_level`, `history_tool_stats` (error_rate, bar_scale, total), `history_resume_state`, `history_filter_sessions` (gập dấu, trả index), `recap_build` (recap + kỳ trước), `recap_csv_text`. Input recap dựng từ JSON `{day, span, buckets, projectNames, history, timeline, nowMs, tzOffsetMin}`. Cargo: ffi-swift thêm `core-store`, `serde` vào `[dependencies]`.
- Test: `cargo test --offline -p ffi-swift --lib -- usage_ffi history_ffi` (9).

## Bridge (OrreryBridge)
- `CoreUsageDetail.swift`: `CoreUsageDetail` (daily, visibleSeries, modelSlots, byModel / byProject kèm `unpriced`, projectRows, previous), `UsageMath` (bọc ffi usage_*). `CoreUsage.detail` nhận từ `UsageViewDto`.
- `HistoryFeed.swift`: sự kiện `history.data|added`, `timeline.data`, `heatmap.data`, `toolstats.data` -> `MonitorEvent.history` -> `MonitorState.history`; lệnh `ClientCommand.history|heatmap|timeline|toolStats`. `HistoryCore.swift`: bọc ffi history_* + DTO decode, `SaveFile.path`.
- `UsageBucket.fast` (để giá fast đúng khi gửi recap).

## FeatureUsage
- `UsageReport.swift`: `UsagePeriod` (+30 ngày), `UsageMetric`, `UsageQuery`, `UsageModel` (metric persist, hidden series, project / model / selectedDay, `pickDay`, `toggleSeries`), `QuotaCardData.stale`.
- `UsageView` (khung, filter chip, overlay picker), `UsageHero` (tổng, so kỳ trước, chip series, bảng thay biểu đồ), `UsageDailyChart` (cột chồng, hover tooltip, bấm / phím mũi tên chọn ngày), `UsageModelsCard` ("Chưa có giá"), `UsageProjectTable` (sort, tìm, KitBigList), `UsageProjectPicker` + `UsageInfo`, `UsageLimits` (quota stale = icon + chữ stale, không hiện %), `UsageLogic` (`UsageText`, `UsageProjectSort`).
- Router: `CoreContexts.usage(UsageQuery)` đẩy metric / hidden / project / model / selectedDay vào `set_usage_query`; `RootView` onChange `app.usage.query`.

## FeatureDisk (History*)
- `HistoryFeedData.swift`: `HistoryData.derive(..., feed:)` gộp session đã kết thúc từ feed, heat + tool stats từ core (có error rate), `HistoryResume` (reason qua core). `HistoryModel`: `search` (core fold), `shown`, `requestFeed` / `askIfNeeded`.
- `HistoryRecap.swift`: `RecapInput` (JSON), `RecapModel` (span day / 7d, bước ngày, csv có BOM, markdown), `RecapMarkdown`. `HistoryRecapView.swift`: dialog `recap` (copy, lưu CSV / MD qua `SaveFile`).
- Còn treo: timeline, prompt search, away, resume thật, kéo độ rộng cột; feed lịch sử chỉ có ở nguồn WS dev vì tap in-process (`core-http/src/tap.rs` `TAP_ALLOWED`) chưa cho `heatmap.get` / `timeline.get` / `toolstats.get`.
- Test: `FeatureUsageTests/UsageStateTests`, `FeatureDiskTests/HistoryFeedTests`, `AppShellTests/CoreUsageQueryTests`.

- HOST-HISTORY-WAKE: feed lịch sử in-process nay đi qua `FrameDto.entities.history` (`HistoryEntitiesDto`) -> `CoreEntities.history: [HistoryEvent]` -> `MonitorState.apply(e)`; `core-http` `TAP_ALLOWED` thêm `timeline.get` / `heatmap.get` / `toolstats.get`.
