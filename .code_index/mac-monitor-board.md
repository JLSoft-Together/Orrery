# mac Monitor board (FeatureOrbit, WP-08.P4.10 / P4.11)

Spec đích `FeatureMonitor/*` đã cũ: board, compact, command panel, away, port banner, note, rename đã có từ round 6 ở `apps/mac/Sources/FeatureOrbit/` (xem `mac.md`). WP này chỉ mở rộng, không có target mới.

| Việc | Chỗ |
|---|---|
| Monogram project (hash utf16 x31 mod 8, khớp `core-vm::derive::rail::project_tone`), meter context (warn >= 0.8, over > 1, chữ "now / max" khi warn / over hoặc hover), `SubagentEntry`, `DoneTimeline` (ended hôm nay, mới nhất trước, 3 dòng + "N nữa"), `ExternalOwner` (đi lên cây ppid tới app regular) | `Model/BoardCardInfo.swift` |
| View: `MonogramView`, `ProviderAccentBar`, `ContextMeterView`, `SubagentPopoverButton` (`.popover`), `CardMoreButton` (id `board-card-more`), `BoardDoneView` (id `board-done-more`) | `Views/BoardCardParts.swift` |
| Cột Done = thẻ idle + timeline ended hôm nay (ended lỗi nằm cột Failed) | `Views/BoardView.swift`, `OrbitModel.doneExpanded` |
| Compact: bấm dòng local có pid thì `actions.jump`, trả false thì mở pane | `Views/CompactView.swift` (`OrbitActions.activate`), `Router/AppModel+Monitor.swift` (`jumpToExternalTerminal`: bỏ qua nếu app chủ là Orrery, `NSApp.yieldActivation` + `activate(from:)`) |
| Empty "Mở workspace", stale mờ 90% | `OrbitView(stale:)`, `OrbitActions.openWorkspace` |

Chưa có: signals / sensitive trên card focus (MON-026, 027: Swift chưa có dữ liệu attention / sensitive, core-vm chưa export), cột idle riêng + ended riêng (MON-002; mac giữ running / needs / failed / done), group by agent (MON-005), "last turn" trong more (MON-016), notice copy (MON-021), rename bấm 1 lần (MON-024: hiện bấm đúp / nút), nhãn project filter (MON-006).
Logic derive là Swift thuần (như phần còn lại của Orbit), core-vm `derive::{board,orbit,compact}` chưa có export ffi-swift.
