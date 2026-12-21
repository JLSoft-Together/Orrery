# mac Usage + History + Recap (MAC-P11.8, MAC-P11.9)

Report: `.planning/native-ui/wp/MAC-P11.8-9-report.md`. Logic thuần ở core-vm (`derive::usage`, `history::*`, `derive::recap`), vào mac qua ffi-swift; Swift chỉ vẽ.

## ffi-swift (file mới, không đụng core-vm)
- `apps/core/crates/ffi-swift/src/usage_ffi.rs`: `usage_change`, `usage_cache_hit_rate`, `usage_toggle_series` (giữ >= 1 series hiện), `usage_select_day` (bấm lại bỏ chọn, ngoài khoảng thì nil), `usage_limits_stale(updated_at, now_ms)` (30 phút, `LIMITS_STALE_MS`).
- `apps/core/crates/ffi-swift/src/history_ffi.rs`: trả JSON string. `history_heat_grid`, `history_heat_level`, `history_tool_stats` (error_rate, bar_scale, total), `history_resume_state`, `history_filter_sessions` (gập dấu, trả index), `recap_build` (recap + kỳ trước), `recap_csv_text`. Input recap dựng từ JSON `{day, span, buckets, projectNames, history, timeline, nowMs, tzOffsetMin}`.
- Test: `cargo test --offline -p ffi-swift --lib -- usage_ffi history_ffi` (9).

## Bridge (OrreryBridge)
- `CoreUsageDetail.swift`: `CoreUsageDetail` (daily, visibleSeries, modelSlots, byModel / byProject kèm `unpriced`, projectRows, previous), `UsageMath` (bọc ffi usage_*). `CoreUsage.detail` nhận từ `UsageViewDto`.
- `HistoryFeed.swift`: sự kiện `history.data|added`, `timeline.data`, `heatmap.data`, `toolstats.data` -> `MonitorEvent.history` -> `MonitorState.history`; lệnh `ClientCommand.history|heatmap|timeline|toolStats`. `HistoryCore.swift`: bọc ffi history_* + DTO decode, `SaveFile.path`.
- `UsageBucket.fast` (để giá fast đúng khi gửi recap).

## FeatureUsage
- `UsageReport.swift`: `UsagePeriod` (+30 ngày), `UsageMetric`, `UsageQuery`, `UsageModel` (metric persist, hidden series, project / model / selectedDay, `pickDay`, `toggleSeries`), `QuotaCardData.stale`.
- `UsageView` (khung, filter chip, overlay picker), `UsageHero` (tổng, so kỳ trước, chip series, bảng thay biểu đồ), `UsageDailyChart` (cột chồng, hover tooltip, bấm / phím mũi tên chọn ngày), `UsageModelsCard` ("Chưa có giá"), `UsageProjectTable` (sort, tìm, KitBigList), `UsageProjectPicker` + `UsageInfo`, `UsageLimits` (quota stale = icon + chữ stale, không hiện %), `UsageLogic` (`UsageText`, `UsageProjectSort`).

## FeatureDisk (History*)
- `HistoryFeedData.swift`: `HistoryData.derive(..., feed:)` gộp session đã kết thúc từ feed, heat + tool stats từ core (có error rate), `HistoryResume` (reason qua core). `HistoryModel`: `search` (core fold), `shown`, `requestFeed` / `askIfNeeded`.
- `HistoryRecap.swift`: `RecapInput` (JSON), `RecapModel` (span day / 7d, bước ngày, csv có BOM, markdown), `RecapMarkdown`. `HistoryRecapView.swift`: dialog `recap` (copy, lưu CSV / MD qua `SaveFile`).
- Còn treo: resume thật (chưa có API mở pane `--resume` trong Router), HIS-007 tìm tool không dùng (thiếu `ExtInventory`), lọc project của prompt search, kéo độ rộng cột; feed lịch sử chỉ có ở nguồn WS dev vì tap in-process (`core-http/src/tap.rs` `TAP_ALLOWED`) chưa cho `heatmap.get` / `timeline.get` / `toolstats.get`.
- Test: `FeatureUsageTests/UsageStateTests`, `FeatureDiskTests/HistoryFeedTests`, `AppShellTests/CoreUsageQueryTests`.

- HOST-HISTORY-WAKE: feed lịch sử in-process nay đi qua `FrameDto.entities.history` (`HistoryEntitiesDto`) -> `CoreEntities.history: [HistoryEvent]` -> `MonitorState.apply(e)`; `core-http` `TAP_ALLOWED` thêm `timeline.get` / `heatmap.get` / `toolstats.get`.

## MAC-B10C Usage (USG-010 / 011 / 015)
- `FeatureUsage/UsageColumns.swift`: `UsageColumnWidths` (cột name co giãn min `nameMin`, 5 cột số fixed, min 48 max 1.6x default, `resize` / `nudge` / `reset`, JSON key `ccm.mac.usage.cols.v1` trong `UsageModel.columns`), `UsageColumnGrip` (kéo bằng `DividerChrome`, hover cursor, a11y adjustable +/- 8). Bảng `UsageProjectTable`: grip ở mép trái header từng cột số, nút reset `usage-col-reset`; vẫn `KitBigList` ảo hoá, không phân trang.
- `UsageProjectPicker`: `SizedDialog` + nút Phóng to / Thu nhỏ (`usage-picker-zoom`), `UsagePickerSize.size(expanded:in:)` (compact = lg x 15 row, expanded = 90% cửa sổ).
- `UsageStates.swift`: `UsageLoadState.of(hasUsage:connection:)` (connecting = loading, offline = failed, live / fixture = empty), `UsageSkeleton` (shimmer hero + chart + bảng), `UsageFailed` (Banner offline + nút `usage-retry`). `UsageView(model:connection:retry:)`; `RootView` truyền `app.monitor.connection` + `app.retryUsage()` (`Router/AppModel+UsageRetry.swift`: xoá cache context, push lại query usage).
- Test: `FeatureUsageTests/UsageColumnsTests`.

## MAC-B10B: Timeline + Prompt search (HIS-006, HIS-008, HIS-009, HIS-010)
- Rust: `core-vm/src/entities/prompt_search.rs` `PromptSearchStore` (gộp hit theo `sessionId`, đổi `searchId` thì reset); `core-vm/src/state.rs` `promptSearch.progress|done` vào `HistoryStore.prompt_search` với slice riêng `SliceMask::PROMPT_SEARCH` (1<<16): `monitor/entities.rs` `history_of(state, core, search)` chỉ gắn `prompt_search` khi mask có PROMPT_SEARCH (hoặc frame full), frame HISTORY thường không mang nó; progress không còn serialize lại sessions / timeline / heatmap / tool_stats. `PromptSearchStore`: hit trùng `sessionId` thì thay, max 200 hit. Swift `HistoryFeed.apply` chỉ gán `sessions` khi có `.data`; host-core `HistoryParts.prompt_search` (`monitor/entities.rs`), ffi `HistoryEntitiesDto.prompt_search`. Không đụng `TAP_ALLOWED`: pump in-process đi `TrustedTap.send` không lọc, `promptSearch.*` vẫn bị chặn với remote (`StoreTap`). Không thêm hàm facade.
- Bridge: `HistoryEvent.promptSearch`, `HistoryFeed.promptSearch`, `ClientCommand.promptSearchStart|Cancel`, `HistoryPromptSearch.swift` (`PromptHit`, `PromptSearchResult`, `PromptHighlight` gập NFC + lowercase như web, không highlight khi độ dài đổi).
- FeatureDisk: `HistoryTimeline.swift` (`TimelineData.parse` từ `timeline.data`: làn theo session, đoạn working / waiting / idle, tổng, span tròn giờ, tick 1 / 2 / 3 giờ; `now` làm tròn phút để không đổi revision), `HistoryTimelineView.swift` (`TimelineChart`: hàng tóm tắt + nút Hiện giờ, `HoursView` hover tooltip đoạn, vạch hiện tại), `PromptSearchModel.swift` (start / cancel / apply feed, deadline 10 s gia hạn mỗi progress, core đứng im thì `failed` + gửi cancel, nút Search chạy lại; `HistoryView.onDisappear` gọi `clear()`; `HistoryModel` cache timeline theo (chuỗi, phút, live ids, titles); key `history.ps.found.one` cho 1 session; tooltip làn đầu hiện phía dưới, đổi khoảng ngày thì chạy lại), `PromptSearchView.swift` (ô tìm, Segmented 7 / 30 / 90 ngày / toàn bộ, tiến độ, lỗi, rỗng, hit + snippet tô đậm, Open nếu session live, Resume theo `history_resume_state`, Sao chép id). `HistoryModel.timeline`, `.promptSearch`, `.liveRow(forSession:)`, `.resumePrompt`.
- Timeline dùng `DayTimeline` (đoạn theo trạng thái working / waiting / idle) như bản web đã xoá, không phải `ToolSpan`; spec ghi "đoạn theo tool" nhưng web không có.
- HIS-010 AwaySummary đã có sẵn toàn app: `FeatureOrbit/Model/Away.swift` (`AwayTracker`) + `AwayBanner` trong `Router/SignalBanners.swift` (mở từng session, bỏ qua); không làm bản thứ 2 trong History.
- Test: `FeatureDiskTests/{HistoryTimelineTests,PromptSearchTests}`, `OrreryBridgeTests/HistoryEntitiesTests`, Rust `core-vm entities::prompt_search`, `host-core monitor::entities_tests::prompt_search_events_reach_the_entity_parts`.

## MAC-B14A Usage (hoàn tất USG-010 / 011 / 015)
- `UsagePager.swift`: `UsagePage` (size 15, clamp, slice) + `UsagePager` (prev / next, `usage-page-*`), bảng chỉ hiện khi > 15 dòng, về trang 1 khi đổi tìm / sort. `UsageA11y.swift` row + sort value. Scene `SceneSnapshotTests/UsageSceneTests` (table, picker). Lỗi riêng chỉ có timeout 15s hoặc offline, không có kênh lỗi core.
