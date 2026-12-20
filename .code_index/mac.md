# mac: app macOS native SwiftUI (`apps/mac`)

Wireframe Orca (`.planning/native-ui/wireframe-orca/index.html`), SPEC-06 §1 (AppKit + `NSHostingView`, package `OrreryKit` feature + tầng, XcodeGen, macOS 15, Swift 6 strict). Kit: `mac-kit.md`. Report: `.planning/native-ui/wp/MAC-SKELETON-report.md`.

## Đường vào

- Core Rust thật qua FFI (mặc định): `mac-core.md`. `ORRERY_SOURCE=dev` = WS dev.
- `cd apps/mac && xcodegen generate`; `xcodebuild -project Orrery.xcodeproj -scheme Orrery -configuration Debug -jobs 4 -derivedDataPath build/DD -skipPackagePluginValidation build test`.
- Luật: `node scripts/mac-arch-check.mjs` (file ≤ 400 dòng, model ≤ 300, không comment, `Feature*` / `Router` không style thô).
- Env: `ORRERY_SOURCE=fixture` (+ `ORRERY_FIXTURE_SCALE=30x6`), `ORRERY_PEERS=fixture`, `ORRERY_DEV_CORE_URL`, `ORRERY_THEME`; Debug `ORRERY_SNAPSHOT_DIR` / `_THEMES` / `_SCENES` (`workspace,inbox,jump,palette,newSession,changes,comments,confirm,worktree,files,settings*,orbit,orbitList,orbitProject,orbitDetail,rename,renameCommit,stopConfirm,usage`; cảnh orbit / usage ghi thêm `state-<cảnh>.txt`) / `_QUIT`, `ORRERY_DEMO_LAYOUT=1`, `ORRERY_DEMO_ROOT` / `_FILE` / `_QUERY`.

## Target và file chính

| Path | Vai trò |
|---|---|
| `OrreryBridge/SessionSource.swift`, `DevCoreSource.swift`, `MonitorEvent.swift`, `MonitorState.swift`, `MonitorStore.swift` | WS dev / fixture (`FixtureSource(snapshot:spans:)`, `FixtureScale`), reducer thuần (thêm `tool.span`, `toolSpans.data`, `usage.*`, `favorites.updated`), store + cache. `MonitorStore.send(ClientCommand)` (`toolSpans.get`, `terminal.alias`, `terminal.dismiss`, `favorite.toggle`) có optimistic alias / dismiss (chỉ session ended); snapshot live thì tự gửi `toolSpans.get` |
| `OrreryBridge/Spans.swift`, `Usage.swift` | `ToolSpan`, `SpanLog` (cap 600 / terminal, Equatable theo `revision`), `UsageBucket` / `UsageSnapshot` (`merge`, `projectKey`), `Favorite` |
| `OrreryBridge/Signals.swift`, `AgeClock.swift` | `SnoozeEntry` / `SnoozeRules` (chỉ session waiting, khớp `since` = `statusSince` như core), `PortConflict` (từ `resources.conflicts`, hiện 15 phút), `NoteRules` (max 1000); `ClientCommand.note` / `.snooze` (optimistic); `AgeClock` 1 timer chung 10 s cho mọi nhãn tuổi (`AgeText` / `ClockReader` đọc env), AppModel refresh mỗi 30 s từ cùng clock |
| `OrreryBridge/SessionControl.swift` | `SessionPins` (`ccm.mac.pins.v1`, key `<máy>|<id>`, prune), `ProcessControl` (`SignalProcessControl` SIGTERM, `RecordingProcessControl` cho fixture), `ProcessGuard`, `AliasEdit` (rename dùng chung rail + Quỹ đạo) |
| `OrreryBridge/ISOFast.swift`, `Formatting.swift` | parse ISO nhanh (fallback formatter), `Format.duration` / `tokens` / `clock` |
| `OrreryBridge/Machines.swift`, `Prefs.swift`, `PaneInput.swift`, `Git/`, `Files/` | máy ghép, pref chung, pane input, git đọc + ghi, file source (xem report round 3-4) |
| `FeatureRail/` | `RailTree.build(..., pins:, favorites:)` + `RailMarks` (pin lên đầu worktree, sao project), `RailFlatten` (`marked`), `RailModel` (`rename: AliasEdit`), `RailRowView` (menu chuột phải `kitContextMenu`, rename inline), `RailActions` (`orbit`, `sessionMenu`, `projectMenu`, `rename`) |
| `FeatureRail/` (round 6) | `RailPeek` (rê 400 ms, grace 120 ms, 1 Task, thẻ bên phải rail, mask secret, 4 dòng hoạt động), `RailSelect` (⌘ click / ⇧ click, Esc, `bulkMenu`), kéo thả ghim (`movePin`, thứ tự `SessionPins.order`, pref `ccm.mac.pins.v2` migrate v1), `RailWidth` full ≥ 200 / compact ≥ 120 / icons (56), pref `ccm.mac.rail.width.v1`, `RailIcons` |
| `FeatureOrbit/` | Quỹ đạo (en Orbit): `OrbitCardBuilder` (bucket needs / running / idle / ended, dòng trạng thái lý do chờ hoặc tool + tuổi, file đang sửa / đọc từ span mở), `OrbitFilter` + `OrbitArrange` (bucket, agent, máy, tìm bỏ dấu; pin trước, ended cuối; gom status / project; freeze khi rê chuột), `OrbitModel` (layout grid / list, grouping, select, detail, rename), `SessionDetailBuilder` (lane agent chính + subagent theo cây, timeline span, file đụng tới edit > read, sự kiện max 300, `canStop` chỉ local online). View: `OrbitView`, `OrbitCardView` / `OrbitRowView`, `SessionDetailView` (Timeline / File / Hoạt động) |
| `FeatureOrbit/` (round 6) | `BoardBuilder` 4 cột running / needs / failed / done, cột trống thành strip 40 (bấm mở), `CommandRows` (agent có `currentTool`, lâu nhất trước) + `CommandPanelView` (⌃`, pref `ccm.mac.orbit.commands.v1`), `CompactGroups` + `CompactView` (⇧⌘M, chờ ≥ 5 phút đỏ + icon, hoãn 15 phút), `AwayTracker` (vắng ≥ 2 phút, tóm tắt khi quay lại) + `AwayBanner`, `PortConflictBanner`, `SessionNoteDialog` |
| `FeatureUsage/` | `UsageReport.build` (quota 5h / 7d chỉ số nguồn gửi: %, reset, forecast nếu có; project gom theo `usage.roots`, tên từ cwd đã biết, không đoán; model; kỳ hôm nay / 7 ngày / tất cả), `UsageModel` (`ccm.mac.usage.period.v1`), `UsageView` |
| `FeatureWorkspace/` (round 6) | `WorkspaceLayout+Reopen` (stack 10, ⇧⌘T, về đúng anchor, shell không chạy lại command), `SavedLayout` + `LayoutStore` (`ccm.mac.layouts.v1`, max 20, ⌥⌘L `LayoutsDialog`), `PaneOverview` (MRU, ⌃Tab giữ Ctrl, thả là chuyển; tail từ `TerminalRegistry.tail`), focus mode (⌘., ẩn rail + status bar), `ProjectSwitch` / `ProjectMRU` (palette ⌃⌥P dùng `projectItems`) |
| `FeatureWorkspace/`, `FeatureInbox/`, `FeatureLaunch/`, `FeatureGit/`, `FeatureFiles/`, `FeatureSettings/`, `FeatureNotify/`, `FeatureTerminal/` | như round 1-4 (layout split, Cần bạn, session mới + worktree, Changes + ghi chú O10, Files, Settings, thông báo O13, SwiftTerm) |
| `Router/AppModel.swift` (+ `+Machines`, `+Palette`, `+Tools`, `+Orbit`, `+Debug`, `WorkspacePaneInput`) | `AppPage` workspace / inbox / orbit / usage, `AppOverlay.confirm(ConfirmRequest)`, `refreshMonitorPages`, `sessionMenu` / `projectMenu` (mở pane, xem trong Quỹ đạo, đổi tên, ghim, gắn sao, xem thay đổi, copy, đóng pane, dừng tiến trình, bỏ khỏi danh sách), `canStop` (không stale, không từ cache, có pid), `requestStop` / `requestClosePanes` qua `ConfirmCard` |
| Round 7 | Run, Devices, Disk, History, plan board, prompt, hàng đợi, secret guard, palette scope, clash, quota, Settings 11 trang, tray, thông báo trả lời: `mac-tools.md` |
| `AppShell/` | `AppController` (fixture -> `RecordingProcessControl`, không NSToolbar từ MAC-ORCA-A), `Windows/*` (main / compact / Settings, bounds, WP-06.1; xem `mac-windows.md`), `Lifecycle/WindowPolicy`, `MainMenu` (View: Quỹ đạo `⇧⌘O`, Usage `⇧⌘U`), `DebugSnapshot` |

## Bất biến

- Feature không import feature khác; `Router` ghép.
- Không network / git chặn khung đầu: cache snapshot trước; git, file, worktree chạy nền.
- Không tự mở pane / Changes / file: chỉ nút, chip, card, menu, thông báo.
- Dừng tiến trình (SIGTERM): chỉ local, chỉ khi WS live (không stale / cache), pid qua `ProcessGuard`, luôn qua `ConfirmCard`; fixture không bao giờ gửi tín hiệu thật.
- Rename chỉ local qua `terminal.alias`; dismiss chỉ session ended; gắn sao qua `favorite.toggle`.
- Không bịa số: quota chỉ hiện cửa sổ có trong `limits` / `codexLimits`; không có chi phí (nguồn không gửi).
- Hiệu năng: derive orbit + rail 30 x 6 khoảng 3 ms / lần, render cập nhật p50 khoảng 5 ms (test `OrbitTests`); grid / list / detail dùng Lazy container; `SpanLog` so sánh theo revision.
- Git ghi chỉ từ nút; discard / switch khi dirty qua `ConfirmCard`. O10 ghi chú chỉ dán khi bấm, không Enter. Ngoại lệ 6 / 9 như round 2-3.
- Lệnh mới: `CommandId` + `cmd.<id>` + nhánh `AppModel.perform`. Phím: `⇧⌘T`, `⌃⇥`, `⌘.`, `⌃⌥P`, `⌥⌘L`, `⇧⌘M`, `⌃``, `⌘K`, `⌘J`, `⌘N`, `⌘I`, `⇧⌘O`, `⇧⌘U`, `⇧⌘E`, `⇧⌘G`, `⌘,`, `⌥⌘B`.
