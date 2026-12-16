# MAC-P5.12b report: fold, zoom, dim, drop ngoài, SplitHint, menu layout, phím (mac canvas)

Ngày 2026-12-17. Tiếp MAC-P5.12. `stageMode` mặc định vẫn `grid`. Không sửa core-vm. Index: `.code_index/mac-workspace-canvas.md`.

## Đã làm

- CAN-008 + CAN-022 (gập): FFI mới `ws_fold.rs` (`ws_layout_fold`, bọc `fold_layout` + `folded_keys`, trả tree đã gập, `locked`, `folded_keys`, project gập). `CanvasGeometry.layout` tự gập khi có frame `folded`: strip 36 px (hàng) / 34 px (cột), pane gập không mount, divider khoá hoặc thuộc project gập bị bỏ. Head frame có nút gập / mở; strip dọc (rộng <= 72 px) hiện chấm, số pane, tên xoay; strip ngang giữ head. `toggleFold`: không gập frame cuối cùng, gập frame đang focus thì dời focus.
- CAN-009: zoom group (`WorkspaceModel.toggleZoom`, Cmd+Shift+Enter, mục menu pane, chip "+N ẩn" ở PaneHeader bấm để thu về). Chỉ hiệu lực ở grid + >= 2 group; tự xoá khi focus sang group khác, khi còn 1 group, khi đổi sang stage. Không persist.
- CAN-010: `dimInactive` (key web `ccm.workspace.dim`, mặc định tắt) + `DimVeil` phủ `palette.surface` alpha 0.38 lên group không focus (không opacity cứng, không chặn chuột). Bật / tắt ở menu "Layout" (StageBar) và command palette `dimInactive`.
- DRP-010: canvas nhận `onDrop(.plainText)` với `DropDelegate`; hover hiện la bàn + preview nửa pane (đỏ khi quá hẹp, qua `ws_drop_fit`), thả: giữa = gộp vào group đích, cạnh = tách group mới ở cạnh đó. Nguồn kéo: tab trong tab strip (`ws.tab:`), project Rail (`project:p:<path>`, mở shell tại project; project máy khác bị từ chối), file / thư mục Explorer (`ws.file:`, mở pane Files ở thư mục cha, tái dùng pane cùng thư mục). Đủ 6 group thì thả cạnh = gộp vào group đích. Thêm `WorkspaceLayout.moveTab` (tab merge khi thả vào group khác, xong ý "tab merge" còn treo ở P5.12).
- DRP-011: `SplitHint` thuần Swift (>= 5 group, pane < 360 x 180, chỉ hiện khi một phần pane hẹp, skip max 200, key `ccm.next.splitHintSkip`), banner trên canvas với "Xem 2 pane" / "Bỏ qua".
- LAY-006: menu "..." của pane: chia phải, chia xuống, focus + đổi chỗ pane kề (thứ tự phải, dưới, trái, trên như web), zoom / thu về, tách tab (`moveTab` sang group mới bên phải), đóng. Danh sách theo `PaneLayoutContext.items` (khớp `pane_layout_entries` của core-vm).
- CAN-024 / CAN-025: `CommandId` mới `focusLeft/Right/Up/Down` (Cmd+Opt+mũi tên), `swapLeft/Right/Up/Down` (Cmd+Opt+Shift+mũi tên), `paneZoom`, `dimInactive`. KeyMonitor bắt chord (không có trong menu bar), route `perform` -> `performTool` -> `performPane`. Swap đi qua `mutateTree` nên có undo 5 s. Focus / swap chỉ chạy ở grid.
- i18n: 25 key mới (en, vi): `ws.frame.fold/unfold`, `ws.zoom.hidden`, `ws.pane.*` (6), `ws.layout.dim`, `ws.hint.*` (3), `cmd.paneZoom`, `cmd.dimInactive`, `cmd.focus*` (4), `cmd.swap*` (4). Chèn text, không format lại file.
- Test id mới: `ws.dim-veil`, `ws.zoom-chip`, `ws.split-hint`, `ws.drop-overlay`, `ws.drop-preview`, `ws.compass-<zone>` (dùng chung với kéo pane), `ws-frame-fold-<project>`, `ws-frame-unfold-<project>`, `ws-hint-accept`, `ws-hint-skip`.

## Test thật

- `cargo test -p ffi-swift --lib`: 95 pass (mới 3: `ws_fold::tests`). `node scripts/mac-core.mjs` ok (xcframework + `OrreryCore.swift` sinh lại).
- `swift test` (scratch build riêng): `FeatureWorkspaceTests` 78 pass (trước 48; mới 30 trong `CanvasFoldZoomTests`: fold, zoom, dim, neighbor, menu pane, `SplitHintTests`, `CanvasExternalDropTests`), `AppShellTests/PaneCommandsTests` 3 pass (chord duy nhất + route + title en / vi). Cả bộ: 0 failure bất ngờ (2 expected failure có sẵn, không phải của gói này). `KitTests` kiểm `cmd.*` đủ bản dịch vẫn pass.
- Không chạy app thật, không chụp ảnh (không có ảnh tạm để xoá). `node scripts/index-check.mjs`: ok 139 file, 0 lỗi.

## Treo / lệch spec

- SplitHint "Tách sang tab mới": mac chưa có workspace tab, nên nút chuyển thành "Xem 2 pane" (`setSeg(.two)`). Logic SplitHint viết Swift thuần (spec ghi `core-vm::split_hint` mới, chưa có crate; không sửa core-vm).
- LAY-006 dựng trong Swift theo `pane_layout_entries` thay vì gọi FFI (chưa có FFI cho nó); shortcut hiện chỉ cho chia phải, zoom, đóng.
- DRP-010 thả file chỉ mở pane Files ở thư mục cha, chưa preselect file (FilesModel chưa có API mở file theo path từ ngoài). Thả file từ Finder (URL) không hỗ trợ ở canvas (terminal vẫn nhận URL như cũ).
- Tab drag: `.draggable` bọc `Tab` trong `GroupView`; chưa thả được lên tab strip để reorder / merge tại chỗ (chỉ thả lên canvas qua la bàn).
- Chưa làm: webview hide khi overlay (DRP-006 / BRW-014), toggle dim trong Settings, snapshot `ws.*` (cần chủ nhân duyệt khi chụp). StageList (CAN-014..019) theo yêu cầu không làm.
- Phím `Cmd+Shift+Enter` cho zoom (web: Mod+Shift+Enter); Cmd+Opt+mũi tên theo spec CAN-025 cho mac. Chưa đưa vào menu bar, chưa vào bảng rebinding `wsFocus` / `wsSwap` / `wsZoom` của core-vm.
- Zoom giữ nguyên nếu chuyển stage rồi về grid mà focus chưa đổi (state `zoomedGroupId` còn).

## File đã sửa (để main stage)

Mới:
- `apps/core/crates/ffi-swift/src/ws_fold.rs`
- `apps/mac/Sources/OrreryBridge/Workspace/WsFold.swift`
- `apps/mac/Sources/FeatureWorkspace/Model/{CanvasDrop,SplitHint,WorkspaceModel+Pane}.swift`
- `apps/mac/Sources/FeatureWorkspace/Views/PaneLayoutMenu.swift`
- `apps/mac/Sources/FeatureWorkspace/Views/Canvas/{CanvasExternalDrop,CanvasPaneChrome}.swift`
- `apps/mac/Sources/Router/AppModel+PaneCommands.swift`
- `apps/mac/Tests/FeatureWorkspaceTests/CanvasFoldZoomTests.swift`
- `apps/mac/Tests/AppShellTests/PaneCommandsTests.swift`
- `.planning/native-ui/wp/MAC-P5.12b-report.md`

Sửa:
- `apps/core/crates/ffi-swift/src/lib.rs` (+2 dòng: `mod ws_fold`, `pub use ws_fold::*`)
- `apps/mac/Sources/FeatureWorkspace/Model/{CanvasGeometry,WorkspaceLayout+Tree,WorkspaceModel}.swift`
- `apps/mac/Sources/FeatureWorkspace/Views/WorkspaceView.swift`
- `apps/mac/Sources/FeatureWorkspace/Views/Canvas/{WorkspaceCanvas,GroupFrameView,CanvasDragOverlay,StageBar}.swift`
- `apps/mac/Sources/FeatureFiles/Views/FilesView.swift` (draggable row + `dragPrefix` / `dragPayload`)
- `apps/mac/Sources/OrreryUI/Keys/Shortcuts.swift` (+10 `CommandId`)
- `apps/mac/Sources/OrreryUI/Resources/Localizable.xcstrings` (25 key chèn trước `ws.frame.count`)
- `apps/mac/Sources/Router/AppModel.swift` (sửa tại chỗ 1 dòng trong `perform`, vẫn 300 dòng), `apps/mac/Sources/Router/AppModel+Pages.swift` (+1 case)
- `.code_index/mac-workspace-canvas.md`, `.code_index/_meta.md` (+1 dòng)

File sinh lại bởi `mac-core.mjs` (không stage tay nếu repo ignore): `apps/mac/Sources/OrreryFFI/OrreryCore.swift`, `apps/mac/Frameworks/OrreryCore.xcframework`.
Không động: `OrreryUI/Kit/Icon.swift`, `KeyMonitor.swift`, `RootView.swift`, core-vm.
