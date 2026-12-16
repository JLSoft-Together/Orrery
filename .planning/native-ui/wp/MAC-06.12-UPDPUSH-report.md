# MAC-06.12 + UPDPUSH report

## Làm được

1. WP-06.12 List AppKit nối Kit
   - `KitTable` (NSTableView view-based, cell hosting tái dùng, chọn / bàn phím (Return) / context menu / cột / kitID), `KitOutline` (NSOutlineView, expand + selection binding), `KitBigList` (tự chọn `KitList` / `LazyVStack` hay `KitTable` theo `KitListThreshold.tableAbove = 2_000`).
   - Nối vào: explorer (`FilesView`), disk rows (`DiskBody`), history recent (`HistoryView.RecentPanel`), run log (`LogList` trong `LogKit`, dùng ở `RunTabs`). List lồng trong ScrollView dùng `scrolls: false` + `maxHeight` (disk 640, history 480) để layout cũ giữ nguyên khi dưới ngưỡng.
   - Git log: chưa có view danh sách dòng dài trong `FeatureGit` (chỉ ChangesFileList, không đổi), nên chưa nối.
   - `KitOutline` chưa nối màn nào: explorer hiện là rows phẳng lazy-load (`model.rows`), chuyển sang tree thật cần đổi model.
2. FFI đẩy `ccm:update-event`
   - Rust: `ffi-swift/src/event_tap.rs` (`ChannelEventCallback` uniffi foreign trait, `EventTap`), `MacUiBridge::with_tap`, `CoreHandle::channel_events_listen(names, cb)` / `channel_events_clear()`. Không sửa host-core (sự kiện đã đi qua `HostCore::emit` -> `HostUi::emit`; trước đây `MacUi.emit` bỏ mọi sự kiện trừ toast nên hub không bao giờ nhận event, đó là lý do phải poll).
   - Swift: `OrreryBridge/ChannelEventBridge.swift`, `AppController.startCore` đăng ký `ccm:update-event` rồi `app.channels.emit` trên main. `UpdateModel` bỏ `KitTimer.every`, `pollSeconds`, `applyPolled`; chỉ nghe hub.
   - Lưu ý: cơ chế tap dùng được cho `ccm:run-event`, `ccm:disk-*`... (hiện Run / Disk model cũng `hub.listen` nhưng chưa có ai đẩy vào hub). Chưa đăng ký, ngoài phạm vi.

## File

- Mới: `apps/mac/Sources/OrreryUI/Kit/{KitTable,KitTableCore,KitOutline,KitBigList}.swift`, `apps/mac/Sources/OrreryBridge/ChannelEventBridge.swift`, `apps/core/crates/ffi-swift/src/event_tap.rs`, `.code_index/mac-lists.md`.
- Sửa: `Kit/LogKit.swift`, `FeatureFiles/Views/FilesView.swift`, `FeatureDisk/{DiskBody,HistoryView}.swift`, `FeatureSettings/UpdateModel.swift`, `AppShell/AppController.swift:216-219`, `ffi-swift/src/{lib,ui,handle}.rs`, `ffi-swift/tests/bridge.rs`.
- Test mới: `Tests/OrreryUITests/{KitTableTests,KitTableMeasureTests}.swift` (7 + 1), `Tests/OrreryUISnapshotTests/KitTableSnapshotTests.swift` (3), `UpdateModelTests.testPushedEventsFollowDownloadWithoutPolling` (thay test poll cũ), `bridge.rs::the_event_tap_forwards_only_listed_events_and_stops_when_cleared`.
- `.code_index`: `mac-lists.md` mới, 1 dòng `_meta.md`, 1 dòng `lookup-native.md`; dời 3 dòng `_meta` + 1 dòng lookup cũ sang `archive/_meta-2026-12.md`.

## Test

- `cargo test --locked -j 3 -p ffi-swift`: xanh (41 + các integration). clippy `--no-deps --all-targets -D warnings` ffi-swift: sạch. host-core không sửa.
- `node scripts/mac-core.mjs --force`: xong (xcframework debug arm64 74.8 s).
- `swift test` (toàn bộ): 0 fail. `lint-feedback`: 0 violation. `mac-arch-check`: 0 violation. `index-check`: xem dòng cuối.

## Số đo (XCTest debug, `KitTableMeasureTests`, hàng đơn giản icon + text, 480x600, 2 lần chạy)

| n | SwiftUI LazyVStack mount / append / scroll mỗi bước | KitTable mount / append / scroll mỗi bước |
|---|---|---|
| 2 000 | 81-84 ms / 1.1-1.3 ms / 3.6-3.8 ms | 28 ms / 7.1-7.4 ms / 1.6-2.6 ms |
| 10 000 | 14-18 ms / 0.9 ms / 2.4 ms | 25-26 ms / 7.5-7.8 ms / 1.7 ms |
| 50 000 | 13-17 ms / 1.1-1.2 ms / 2.5 ms | 28-29 ms / 10 ms / 1.7 ms |

Đọc số: ở hàng nhẹ trong build debug, `LazyVStack` không có vách đá rõ tới 50 000 (mount 2 000 cao do lần dựng đầu, có warm-up). Scroll mỗi bước của table thấp hơn khoảng 30 phần trăm và phẳng theo n. Append của SwiftUI có thể đo thiếu vì SwiftUI cập nhật hoãn sau runloop 0.5 ms; append của table là `reloadData` thật. Chưa đo: bộ nhớ, hàng nặng (ListRow đầy đủ), build release. Chốt tạm giữ 2 000 (đề xuất spec Q7): số đo không đủ lý do dời, lợi ích chính của table ở dòng lớn là selection / phím / menu / reuse native và scroll phẳng. Cần chủ nhân đo lại release với dữ liệu thật nếu muốn dời ngưỡng.

## Lệch spec

- Spec ghi `Sources/OrreryUI/Lists/*`; con đặt trong `Kit/` cho cùng chỗ với `ListRow` / `KitList`.
- Ngưỡng 2 000 giữ nguyên, chưa ghi vào mục 6.2 SPEC (ngoài phạm vi file được phép sửa).
- `KitOutline` chưa nối màn nào; git log chưa có view để nối.
- Cell hosting dùng `NSHostingView` + `AnyView`, không phải cell AppKit thuần (đổi lấy tái dùng row SwiftUI hiện có).

## Ảnh chờ duyệt

Mới, không ghi đè ảnh cũ: `apps/mac/Tests/OrreryUISnapshotTests/__Snapshots__/KitTableSnapshotTests/` (12 ảnh: default / selected x 3 theme, empty x 3, outline x 3; theme galaxy, orrery-dark, orrery-light). Đã xem 2 ảnh dark, đúng. Không có ảnh tạm nào ngoài repo.
