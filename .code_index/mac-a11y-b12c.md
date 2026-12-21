# MAC-B12C: a11y đợt 10-11 (WP-04.12, phần tự động)

## Nhãn thuần (có test)
- `FeatureGit/Log/GitLogRefTree.swift` `LogRefNode.a11yLabel(title:picked:)`: tên + tag / current / favorite / tracked / ahead / behind / gone / "Filtering the log"; `GitLogRefCell` ẩn con, đọc 1 nhãn; section có trait header.
- `FeatureUsage/UsageA11y.swift`: `projectValue` (mỗi cột có tên cột), `modelValue` ("No price"), `sortValue` (Ascending / Descending); `UsageMetrics` (số đo riêng của Usage).
- `FeatureDisk/HistoryA11y.swift`: `recentLabel` (trạng thái bằng chữ), `toolValue`, `hitLabel`, `timelineValue`.
- `FeatureInbox/Views/InboxA11y.swift`: `cardLabel` (status + loại + provider + nội dung + diff), `groupLabel`.

## Quyết định
- Nút lặp (Open / Resume / Copy id) mang tên session trong nhãn (`history.open.for`, `history.resume.for`, `history.ps.copyFor`).
- Tiêu đề nhóm Inbox: PlanChip tách khỏi phần `.ignore` + heading để vẫn là nút riêng.
- Biểu đồ Usage ngày: focus ring accent `Size.focusRing`, Home / End, `accessibilityAdjustableAction`, hint `usage.chart.hint`; không dùng ChartDescriptor (tóm tắt `ChartModel.summary` đủ).
- Raw-style về token: `GitLogMetrics.{textMin,branchMax,userMax,dateMax,dateField}`, `UsageMetrics.{searchWidth,xLabelWidth,tooltipWidth}`, `HistoryMetrics.rateColumn`, chấm series `Size.dot`. Số đo giữ nguyên, không đổi pixel.
- Còn mở: `FilterChip` (OrreryUI) `.focusEffectDisabled()` không có vòng focus; tay cầm kéo cột Usage chỉ chỉnh được bằng VoiceOver.

## Test
`GitLogA11yTests`, `UsageA11yTests`, `HistoryA11yTests`, `InboxA11yTests`.
