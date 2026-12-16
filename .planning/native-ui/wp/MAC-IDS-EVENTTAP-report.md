# MAC-IDS-EVENTTAP report

## Làm được

1. Test ids parity: thêm overload `kitID(_ kind, _ name: String?)` và `kitID(_, _ name: String?, part:)` (nil = không gán id), thay `OptionalKitID` ở Button / TextField / Switch / Segmented. Thêm id cho Chip (`id ?? text`), Toast (+ part close), Banner (+ part close), EmptyState, Tooltip, Dialog (+ `dialog.scrim`, param `id` mặc định "dialog"), Popover (param `id` mặc định "popover"), Accordion root, TextArea, Tree.
   - Parity: 16/51 (31%) -> 30/51 (59%). Warning: 106 -> 78. Mac decls 39 -> 57. Error 0.
2. Event tap: `ChannelEventBridge.forwarded` = `ccm:update-event`, `ccm:run-event`, `ccm:diskmap-progress`, `ccm:diskmap-done`; `AppController` forward cả list. Tên khớp Rust: `core-desk/src/run/manager.rs:103` (`ccm:run-event`), `host-core/src/disk/map.rs:18-19` (PROGRESS, DONE). `ccm:diskmap-status` là call, không phải event.
   - Không có polling Run / Disk nào để bỏ (chỉ `hub.listen`).

## File

- `apps/mac/Sources/OrreryUI/Kit/{KitID,Button,Chip,TextField,Controls,Tabs,Toast,Banner,EmptyState,Tooltip,Dialog,Popover,Accordion,TextArea,Tree}.swift`
- `apps/mac/Sources/OrreryBridge/ChannelEventBridge.swift`, `apps/mac/Sources/AppShell/AppController.swift:216`
- Test: `Tests/FeatureRunTests/RunModelTests.swift` (testPushedRunEventReachesModelThroughBridge), `Tests/FeatureDiskTests/DiskModelTests.swift` (testPushedDiskEventsReachModelThroughBridge)
- `.code_index/mac-lists.md`, `.code_index/_meta.md`

## Test

- `swift test`: 0 failure (không ảnh snapshot nào đổi). `lint-test-ids` 0 error. `mac-arch-check` 0 violation. `lint-ui-strings` 0 problem. `index-check` ok. xcframework không build lại.

## Lệch / treo

- Đổi id: Segmented part trước là `kit.segment.<id>.<value>`, nay `kit.segmented.<id>.<value>` (khớp win; không scenario nào dùng id cũ). TextArea / Tree: id `kit.textarea.<id>` / `kit.tree.<id>` nay là wrapper, view trong đổi part `input` / `list` (không nơi nào dùng).
- Tree: win chỉ có `tree|fold`, mac có `tree|` mới nên vẫn 1 cặp lệch. Chưa làm: command, list, menu, splitter, tabstrip, select part, input|clear, toast.host, progress, colorpicker swatch/readout.
- Chưa forward: `ccm:disk-event`, `ccm:run-state`, `ccm:dev-event`, DUPES_* và snapshot events (model mac chưa nghe).
- Test đẩy event đi qua `ChannelEventBridge.onEvent` thẳng, không qua FFI thật.
