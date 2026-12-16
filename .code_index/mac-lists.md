# mac-lists: list lớn AppKit + FFI đẩy sự kiện (WP-06.12)

Index kế: `mac-kit.md` (`ListRow`, `KitList`), `mac-ffi-gaps.md`.

- `Kit/KitTable.swift`: `KitTable(items, name:, columns:, rowHeight:, anchorBottom:, activateOnClick:, selection:, onActivate:, menu:) { item, columnId in View }` bọc `NSTableView` (view-based). Cell = `KitHostedCell` (NSHostingView tái dùng qua `makeView(withIdentifier:)`), row = `KitRowView` (hover / selected vẽ từ `Palette`). Cùng id -> chỉ reload hàng đang thấy (`refreshes`), đổi id -> `reloadData` (`reloads`); `anchorBottom` bám cuối khi đang ở cuối (log follow).
- `Kit/KitTableCore.swift`: `KitTableColumn`, `KitMenuAction` (context menu, `destructive`), `KitListThreshold.tableAbove = 2_000`, `KitNSTableView` (Return = activate, `menu(for:)`).
- `Kit/KitOutline.swift`: `KitOutline(roots, name:, expanded:, selection:)` bọc `NSOutlineView`, item theo `KitOutlineItem { children: [Self]? }`, giữ `Node` theo id để không mất trạng thái expand. Chưa nối màn nào (Files explorer là rows phẳng lazy-load).
- kitID: table `kit.table.<name>`, hàng `kit.table.<name>.row.<id>`; outline `kit.outline.<name>`.
- `Kit/KitBigList.swift`: `KitBigList` = `KitList` (hoặc `LazyVStack` khi `scrolls: false`) cho <= 2 000 dòng, `KitTable` khi lớn hơn; `maxHeight` cho list lồng trong ScrollView. Đã nối: `FilesView` (explorer), `DiskBody.rows`, `HistoryView.RecentPanel`, `LogList` (LogKit, tự chuyển table). Git log chưa có view danh sách nên chưa nối.
- Số đo debug (XCTest `KitTableMeasureTests`, hàng đơn giản, 480x600): xem `.planning/native-ui/wp/MAC-06.12-UPDPUSH-report.md`.
- FFI: `ffi-swift/src/event_tap.rs` `ChannelEventCallback.on_event(name, payload_json)` + `EventTap`; `MacUiBridge::with_tap` gọi tap trước `HostUiCallback.emit`; `CoreHandle::channel_events_listen(names, cb)` / `channel_events_clear()`. Swift: `OrreryBridge/ChannelEventBridge.swift` (`CoreHost.forwardChannelEvents`), `AppController.startCore` đẩy `ccm:update-event` vào `app.channels.emit`; `UpdateModel` chỉ nghe hub, không poll.

## MAC-IDS-EVENTTAP (2026-12-16)

- Event tap: `OrreryBridge/ChannelEventBridge.forwarded` = `ccm:update-event`, `ccm:run-event`, `ccm:diskmap-progress`, `ccm:diskmap-done`; `AppController.startCore` chuyển hết vào `app.channels.emit`. Rust phát: `core-desk/run/manager.rs` (`ccm:run-event`), `host-core/disk/map.rs` (PROGRESS, DONE). `ccm:diskmap-status` là call, không phải event. Chưa forward: `ccm:disk-event` (core-desk), `ccm:run-state`, `ccm:dev-event`, `DUPES_*`, snapshot events (mac model chưa nghe).
- Test id: `kitID("kind", name?)` overload nhận `String?` (nil = không gán). NSView-backed: `KitTextArea` / `KitTree` gán id wrapper (contain) `kit.textarea.<id>` / `kit.tree.<id>`, view trong là part `input` / `list`.
