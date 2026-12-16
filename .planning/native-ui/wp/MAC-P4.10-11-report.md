# MAC-P4.10-11: mac Monitor board + compact (mở rộng FeatureOrbit)

Spec ghi đích `FeatureMonitor/*`, nhưng board, compact, command panel, away banner, port banner, note, rename inline đã có từ round 6 trong `apps/mac/Sources/FeatureOrbit/` (và `Router/AppModel+Orbit.swift`, `SignalBanners.swift`). Không viết target mới; chỉ lấp các dòng parity còn thiếu. Logic là Swift thuần như phần còn lại của Orbit: core-vm `derive::{board,orbit,compact}` chưa có export ffi-swift, thêm export cần dựng lại xcframework chung nên không làm (không đụng ffi-swift, không đụng core-vm).

## Đã làm

| Dòng | Việc | Chỗ |
|---|---|---|
| MON-012 | Monogram project (hash utf16 x31 mod 8, khớp `project_tone`; ended thì viền rỗng), thanh accent trái theo provider | `Model/BoardCardInfo.swift:3-25` (`ProjectMonogram`), `Views/BoardCardParts.swift` (`MonogramView`, `ProviderAccentBar`), `Views/OrbitCardView.swift` |
| MON-015 | Meter context: warn >= 0.8, over > 1, chữ "now / max" luôn hiện khi warn / over, ok chỉ khi hover; có a11y value | `BoardCardInfo.swift` (`ContextMeter`), `BoardCardParts.swift` (`ContextMeterView`) |
| MON-018 | Nút "..." hiện khi hover / chọn (menu thẻ dùng chung `sessionMenu`) | `BoardCardParts.swift` (`CardMoreButton`, id `board-card-more`) |
| MON-023 | Chip subagent mở `.popover` danh sách (status, tên, tool, tuổi) | `BoardCardParts.swift` (`SubagentPopoverButton`, `SubagentList`), `OrbitCard.subagentEntries` |
| MON-022, MON-009 | Cột Done: thẻ idle + timeline ended hôm nay (giờ:phút, title, "project, N file", mới nhất trước, 3 dòng + "N nữa" / "Ít hơn") | `BoardCardInfo.swift` (`DoneTimeline`), `BoardCardParts.swift` (`BoardDoneView`), `Views/BoardView.swift`, `OrbitModel.doneExpanded` |
| MON-010 | Empty có nút "Mở workspace" | `Views/OrbitView.swift` (`OrbitActions.openWorkspace`), `Router/AppModel+Monitor.swift` |
| MON-011 | Stale: nội dung mờ 90% (trạng thái chữ đã có ở status popover) | `OrbitView(stale:)`, `Router/RootView.swift` |
| MON-035 | Compact bấm dòng local có pid: nhảy sang app terminal ngoài (đi lên cây ppid tới app regular, `NSApp.yieldActivation` + `activate(from:)` cho cooperative activation macOS 15); app chủ là Orrery hoặc không tìm ra thì mở pane như cũ | `BoardCardInfo.swift` (`ExternalOwner`), `Views/CompactView.swift` (`OrbitActions.activate`), `Router/AppModel+Monitor.swift` (`jumpToExternalTerminal`) |

Chuỗi mới (en, vi) trong `OrreryUI/Resources/Localizable.xcstrings`: `orbit.empty.openWorkspace`, `board.context`, `board.subagents.title`, `board.card.more`, `board.done.{a11y,more,less,files}`.
Không có comment trong code. `AppModel.swift` và `AppController.swift` không đổi.

## Test

- Mới: `apps/mac/Tests/FeatureOrbitTests/BoardCardInfoTests.swift` (10 test: hash monogram khớp web, letter, tone meter, card mang context + subagent, timeline chỉ hôm nay, split 3 + more, ended lỗi không vào timeline, `ExternalOwner`, `activate` chỉ jump khi local + pid).
- `swift test --filter FeatureOrbitTests`: pass (gồm `BoardTests`, `OrbitTests`, `Round7AwayTests` cũ), chạy trước khi ShareBridge của agent khác làm hỏng build.
- Full `swift test` đầu tiên (trước lượt sửa nhỏ RGBA): 0 failure. Lượt cuối: xem mục "Kết quả build cuối" bên dưới.
- `node scripts/lint-ui-strings.mjs`: 0 problem. `node scripts/lint-test-ids.mjs`: 0 error. `node scripts/mac-arch-check.mjs`: 0 violation. `node scripts/index-check.mjs`: ok.
- Snapshot test mới: không thêm. Cảnh debug `board`, `compact`, `orbit*` của `DebugSnapshot` đã có; chủ nhân duyệt ảnh bằng `ORRERY_SNAPSHOT_DIR` + `ORRERY_SNAPSHOT_SCENES=board,compact` (thẻ mới: monogram, accent bar, meter label, nút more, timeline Done, empty có nút).

## Treo / lệch spec

- MON-026, MON-027 (signals + sensitive trên card focus): Swift chưa có dữ liệu attention (cache warm / cold, error loops, quiet, conflict, forgotten) và sensitive hit; core-vm `derive::attention` chưa export. Detail panel hiện giữ Timeline / File / Hoạt động.
- MON-002: mac giữ 4 cột running / needs / failed / done (đã chốt từ round 6), không tách idle / ended thành 2 cột; ended hôm nay nằm trong timeline của cột Done.
- MON-005 (group by agent), MON-006 (nhãn "Group by X, project Y"), MON-016 (last turn "N file +a -b" trong more), MON-021 (notice nổi khi copy), MON-024 (rename bấm 1 lần vào tên; hiện bấm đúp / nút rename): chưa làm.
- MON-013: chip chờ vẫn dùng `OrbitStatusLine` cũ (clip 40 ký tự đã có ở `detail`).
- Jump terminal ngoài chưa kiểm tay (cần terminal ngoài chạy agent); `terminal.focusWindow` qua core bị pump từ chối nên dùng `NSRunningApplication` trực tiếp.
- Cổng kiểm G4 (VoiceOver đọc thẻ, E2E `monitor-*`, ảnh duyệt) chờ WP-08.P4.15.
