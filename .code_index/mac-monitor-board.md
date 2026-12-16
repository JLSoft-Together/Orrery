# mac Monitor board (FeatureOrbit, WP-08.P4.10 / P4.11)

Spec đích `FeatureMonitor/*` đã cũ: board, compact, command panel, away, port banner, note, rename đã có từ round 6 ở `apps/mac/Sources/FeatureOrbit/` (xem `mac.md`). WP này chỉ mở rộng, không có target mới.

| Việc | Chỗ |
|---|---|
| Monogram project (hash utf16 x31 mod 8, khớp `core-vm::derive::rail::project_tone`), meter context (warn >= 0.8, over > 1, chữ "now / max" khi warn / over hoặc hover), `SubagentEntry`, `DoneTimeline` (ended hôm nay, mới nhất trước, 3 dòng + "N nữa"), `ExternalOwner` (đi lên cây ppid tới app regular) | `Model/BoardCardInfo.swift` |
| View: `MonogramView`, `ProviderAccentBar`, `ContextMeterView`, `SubagentPopoverButton` (`.popover`), `CardMoreButton` (id `board-card-more`), `BoardDoneView` (id `board-done-more`) | `Views/BoardCardParts.swift` |
| Cột Done = thẻ idle + timeline ended hôm nay (ended lỗi nằm cột Failed) | `Views/BoardView.swift`, `OrbitModel.doneExpanded` |
| Compact: bấm dòng local có pid thì `actions.jump`, trả false thì mở pane | `Views/CompactView.swift` (`OrbitActions.activate`), `Router/AppModel+Monitor.swift` (`jumpToExternalTerminal`: bỏ qua nếu app chủ là Orrery, `NSApp.yieldActivation` + `activate(from:)`) |
| Empty "Mở workspace", stale mờ 90% | `OrbitView(stale:)`, `OrbitActions.openWorkspace` |
| Group by agent (MON-005): `OrbitGrouping.agent`, lane qua ffi `monitor_lanes_json` (core-vm `board::lane_sessions`), shell cards thành lane cuối; project filter (MON-006): `OrbitFilter.project`, `OrbitModel.projectFilterOn` (chỉ khi board hoặc group by status, > 1 project), nhãn "Group by X, project Y" ở `OrbitFilterBar` | `Model/OrbitFilter.swift`, `Model/OrbitModel.swift`, `Views/OrbitView.swift` |
| Signals + sensitive trên card focus (MON-026, 027): `CardSignalsBuilder` (quiet, cache warm / cold qua ffi `monitor_cache_state`, loop, conflict qua `ClashFinder`, compacting, denied, sensitive hit); badge mở danh sách rule / tool / path, Open file (`openPaletteFile`), Ignore (`ClientCommand.sensitiveIgnore` + `OrbitModel.ignoredSensitive`) | `Model/CardSignals.swift`, `Views/CardSignalsView.swift`, `OrreryBridge/MonitorAttention.swift`, `ffi-swift/src/monitor_attention.rs` |
| Notice copy (MON-021): `OrbitModel.flash` 1,8 s / lỗi 4 s, `AppModel.copyNotice` | `Views/OrbitNoticeView.swift`, `Router/AppModel+Orbit.swift` |
| Rename bấm 1 lần vào tên (MON-024; máy khác không đổi tên được) ; "last turn" N file +a -b hiện khi hover / chọn (MON-016) | `Views/OrbitCardView.swift`, `Views/SessionDetailView.swift` |

Chưa có: cột idle riêng + ended riêng (MON-002; mac giữ running / needs / failed / done), "last turn" theo checkpoint (MON-016 dùng diff stat working tree vì Swift chưa có checkpoint API), "Chặn lần sau" (deny rule, cần `ui-api::agent_data::sensitiveDeny` + xác nhận), nút Open diff (checkpoint root), tài nguyên RAM / CPU + forgotten, conflict "hot" bấm nhảy session kia.
Logic derive board / orbit / compact vẫn là Swift thuần; chỉ `cache_state`, `format_usd`, `lane_sessions` đi qua ffi.
