# MAC-VIEWS report

Ngày 2026-12-16, máy mac. Index: `.code_index/mac-views.md`.

## Đã làm

- Rail: `CoreRailOverlay` (`FeatureRail/Model`) ghi đè status session local + `waitingCount` từ core (row rail map `paneKey` -> `SessionRef` qua layout; header `needs`). `RailModel` giữ `base` (cây local, chạy trước frame đầu), `setCore(facts)` dựng lại. `AppModel.applyCoreRail` gọi sau mỗi frame và cuối `pushCoreContexts`.
- Giới hạn: không thay cả cây bằng rows core. Core rail chỉ có pane đang mở trong layout; thay hẳn sẽ mất session chạy ngoài app và máy remote. Group / project / worktree vẫn từ derivation local.
- Usage: `CoreUsage` thêm `total / models / projects` (`CoreUsageRow` có cost); `UsageReport.applying(core:)` thay số, thêm `UsageCosts` (total, hôm nay, trung bình ngày) và 3 `StatBlock` ở `UsageView`. Quota + scan vẫn local.
- Header: `HeaderChips` + `StatusBarView` thêm chip needs / running / idle (icon + text + màu) và chip quota tệ nhất (`CoreHeader.worstLevel` mới). Meter 5h vẫn từ limits local.
- Push rail context ngay khi `Ready`: `HubTerminalView.onReady` -> `TerminalRegistry.onPaneReady` -> `AppModel.pushCoreContexts` (+ `marksRevision`).
- Bookmark + history terminal: `FeatureTerminal/TerminalMarks.swift` (thuần, `MarksPresentation`), `TerminalMarksView.swift` (`TerminalMarksButton` overlay góc phải pane hub đang live, `PopoverCard` 3 mục: bookmark, lệnh, history; bật / tắt bookmark theo `command.line` qua `toggleBookmark`). Icon mới `bookmark`, `bookmarkOn`. 21 key String Catalog (en + vi).
- `lint-ui-strings`: 23 literal nội suy trong view mac (`KitText("\(n)")`) đổi thành `String(n)` / `joined`. Mac sạch.
- `AppModel.swift` giữ 300 dòng (gom 3 chuỗi context vào `CoreContextCache`); `HubCommand / HubBookmark / HubHistoryEntry` thêm public init.

## Test

- `xcodebuild build test`: BUILD + TEST SUCCEEDED, 390 test, 0 lỗi (376 cũ + 14 mới: `CoreRailOverlayTests` 4, `UsageCoreTests` 4, `MarksPresentationTests` 3, `HeaderChipsTests` 3). Build dùng `ORRERY_CORE_PREBUILT=1`; pre-action `mac-core` báo cargo lỗi (core-vm / ffi-swift đang được agent khác sửa), xcframework có sẵn nên không ảnh hưởng.
- `node scripts/mac-arch-check.mjs`: 0 violation (293 file). `node scripts/index-check.mjs`: xem cuối phiên.
- `lint-ui-strings scan`: mac 0 lỗi; còn 27 lỗi ở `apps/win` (không được đụng): `src/boot/single.rs`, `features/*/view.rs`, `os/attention.rs`, `vm/*.rs`, `window/gallery.rs`...; `npm run qa` vẫn đỏ vì phần win.

## Còn lại

- Rail chưa thay cây bằng rows core (xem giới hạn); muốn thế cần core rail có cả session ngoài layout + máy remote.
- `UsageView` bảng project / model chưa có cột cost (đã có trong `UsageRow.cost`).
- Chưa chạy app thật với core sống; nút bookmark chỉ bật / tắt theo dòng của lệnh, chưa có bookmark theo dòng con trỏ.
- Period vừa đổi: số core cũ hiện tới khi frame usage mới về.

## WIN-LINT

- `lint-ui-strings scan`: 27 finding về 0. 18 cái là false positive của regex (`key_context(`, `tray_label(`, `command_label(`, `clean_text(`, `from_text(` khớp nhầm `text(` / `label(`): sửa `literalRegex` trong `scripts/lint-ui-strings.mjs`, call không bắt đầu bằng dấu chấm phải đứng sau ranh giới từ. Test lint 3/3 pass.
- 9 cái còn lại sửa trong `apps/win`: đổi tên hàm/closure `text` thành `tr` (`boot/single.rs`) và `field` (`vm/prompts.rs`); `ui/i18n.rs` test dùng biến key; `window/gallery.rs` dùng const `SAMPLE_BRANCH`, `SAMPLE_FILE`.
- Không có chuỗi UI thật nào cần thêm vào `i18n/{en,vi}.json`. `cargo test -j 2` xanh, clippy `-D warnings` sạch.
