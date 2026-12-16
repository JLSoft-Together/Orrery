# MAC-P4.10-11b: phần treo của Monitor board mac

Mở rộng `apps/mac/Sources/FeatureOrbit/` (không target mới). Dữ liệu core-vm đi qua ffi-swift file mới, không sửa core-vm.

## Đã làm

| Dòng | Việc | Chỗ |
|---|---|---|
| MON-005 | Group by agent (`OrbitGrouping.agent`, segmented 3 mục); lane lấy từ core-vm `board::lane_sessions` qua ffi `monitor_lanes_json`; session shell thành lane cuối; header lane có icon + tên agent + chip needs | `Model/OrbitFilter.swift` (`agentSections`), `Views/OrbitView.swift`, `OrreryBridge/MonitorAttention.swift` |
| MON-006 | Lọc project (`OrbitFilter.project`), chỉ bật khi board hoặc group by status và > 1 project (`OrbitModel.projectFilterOn`); project biến mất thì về "Mọi project"; nút view hiện "Group by status, project Y" | `Model/OrbitModel.swift`, `Views/OrbitView.swift` (`OrbitFilterBar`) |
| MON-016 | Hover / chọn thẻ hiện "Lượt gần nhất: N file +a -b" + nút View diff (id `board-card-diff`) | `Views/OrbitCardView.swift` |
| MON-021 | Notice nổi dưới board (1,8 s, lỗi 4 s, màu error, announce a11y) khi copy cwd / id / path | `OrbitModel.flash`, `Views/OrbitNoticeView.swift`, `Router/AppModel+Orbit.swift` (`copyNotice`) |
| MON-024 | Bấm 1 lần vào tên (thẻ + header detail) thì rename inline; máy khác (không local) không rename, bấm thì chọn | `Views/OrbitCardView.swift`, `Views/SessionDetailView.swift`, `OrbitModel.beginRename` |
| MON-026 | Signals trên panel focus: quiet, cache warm / cold (+ chi phí ghi lại, tính bằng core `cache_state` + `format_usd` qua ffi), loop lỗi lặp, conflict, compacting, denied | `Model/CardSignals.swift`, `Views/CardSignalsView.swift` |
| MON-027 | Badge sensitive + danh sách (rule, tool, path, giờ), Open file (qua `openPaletteFile`), Ignore (`ClientCommand.sensitiveIgnore` gửi `sensitive.ignore` + ẩn local) | như trên + `Router/AppModel+Orbit.swift` |

ffi-swift: `src/monitor_attention.rs` (`monitor_cache_state`, `monitor_format_usd`, `monitor_lanes_json`, `CacheStateDto`), lib.rs chỉ thêm `mod` + `pub use`. Bridge: `OrreryBridge/MonitorAttention.swift`; `Models.swift` thêm field optional (`Agent.cacheAt/cacheTtl`, `TerminalSession.compactingSince/compactTrigger/deniedCount/deniedTools`, `ActivityData.project/rule/file`).
40 chuỗi mới (en, vi) trong `Localizable.xcstrings` (`orbit.group.agent`, `orbit.view.*`, `signal.*`, `sensitive.rule.*`, `board.lastTurn`, `orbit.copied`...); `orbit.rename.hint` đổi thành "Bấm để đổi tên".

## Lệch spec / treo

- MON-002: giữ 4 cột running / needs / failed / done (đã chốt round 6).
- MON-016: nguồn là diff stat working tree (`GitDiffStat`), không phải diff checkpoint của lượt gần nhất (Swift chưa có checkpoint API / `ui-api::git`); branch vẫn hiện thường trực trên thẻ.
- MON-026: chưa có tài nguyên RAM / CPU + forgotten, conflict chưa có "hot" và chưa bấm nhảy sang session kia (`ClashFile` chỉ có tên).
- MON-027: chưa có "Chặn lần sau" (cần `ui-api::agent_data::sensitiveDeny` + `HostUi::confirm`) và Open diff (cần checkpoint root). Ignore là gửi lệnh + ẩn local trong phiên; Swift chưa giữ `SensitiveSettings.ignore` từ snapshot nên sau khởi động lại app hit đã ignore ở core sẽ không còn event mới (core chặn), hit cũ trong activity vẫn hiện.
- Quiet dùng pref `ccm.stuckMin` (mặc định 10) đọc từ `defaults` mỗi lần refresh.
- `ContextMeter` / `DoneTimeline` vẫn Swift (có `meter_state`, `done_row` trong core-vm nhưng gọi ffi mỗi thẻ mỗi frame không đáng; chưa export).
- Vi phạm mac-arch-check `BoardCardParts.swift:22`: không còn trong output hiện tại.

## Test

- `cargo test -p ffi-swift --lib monitor_attention`: 5 pass.
- `node scripts/mac-core.mjs` ok; `swift test` đủ bộ: 137 test, 0 failure (mới: `Tests/FeatureOrbitTests/MonitorSignalsTests.swift`, 8 test).
- `swift test --filter SceneSnapshotTests`: 13 pass, scene orbit-grid / orbit-board / inbox không lệch (thay đổi chỉ hiện khi hover / focus), không re-record.
- lint-ui-strings: 3 lỗi có sẵn ở file khác; lint-test-ids 0 error; mac-arch-check không báo file của gói; index-check ok.
