# mac-views: view mac đọc dữ liệu core (MAC-VIEWS)

Liên quan: `mac-core.md`, `mac.md`. Report: `.planning/native-ui/wp/MAC-VIEWS-report.md`.

| File | Vai trò |
|---|---|
| `FeatureRail/Model/CoreRailOverlay.swift` | Thuần: `facts(rows:header:refOf:)` (row `CoreRailItem.isRow` + `paneKey` -> `SessionRef` local qua layout, state core `failed/asked/working/subagents/starting/ended/done/parked/idle` -> `SessionStatus`) + `needs` từ header; `apply(tree, facts:)` ghi đè status session local + `waitingCount`. `RailModel.update` giữ `base` (cây local, chạy được trước frame đầu), `setCore(facts)` dựng lại `tree` = overlay(base); group / project / worktree / peer vẫn từ derivation local (core rail chỉ có pane đang mở trong layout, không thay được cây máy khác) |
| `Router/AppModel+Core.swift` | `applyCoreRail` (sau mỗi frame core và cuối `pushCoreContexts`), `coreRailRefs` (paneKey hub / tab id -> ref local), `wireTerminalHooks` (`TerminalRegistry.onPaneReady` tăng `marksRevision` + `pushCoreContexts` ngay khi `Ready` có hub pane id; `onMarks` tăng `marksRevision`), `CoreContextCache` |
| `FeatureUsage/UsageCore.swift` | `UsageReport.applying(core:cwds:)` thay `total / projects / models` bằng `CoreUsage` (`CoreUsageRow`: tokens + cost; project id = key hoặc path, khớp cwd đã biết), `costs` (`UsageCosts`: total, today, dailyAverage), `UsageMoney.text`; quota + scan vẫn local. `UsageModel.update(..., core:)`, `AppModel.refreshUsage` gọi khi `core.usage` đổi |
| `Router/HeaderChips.swift` | `HeaderChips.counts(CoreHeader?)` (needs / running / idle > 0, status = icon + text + màu) và `worst` (provider, % còn lại, level -> status) cho `StatusBarView`; quota meter 5h vẫn từ limits local |
| `FeatureTerminal/TerminalMarks.swift`, `TerminalMarksView.swift` | `MarksPresentation.make(ShellMarks)` (lệnh mới nhất trước, status theo exit code, bookmark theo `line`, history, cap 50) + `TerminalMarksButton` (overlay góc phải pane hub đang live trong `PaneContent`, `PopoverCard` 3 mục; bookmark bật / tắt qua `TerminalRegistry.toggleBookmark(tabId, line: command.line)`); `HubTerminalView.onReady / onMarks` |
- `lint-ui-strings`: số trong `KitText` viết `String(n)` / `joined`, không còn literal có nội suy; còn 27 lỗi ở `apps/win` (không thuộc mac).
