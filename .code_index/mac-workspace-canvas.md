# mac workspace canvas: cây layout, stage, divider, group frame, drag / compass, layout menu (WP-08.P5.12)

Đường vào: `apps/mac/Sources/FeatureWorkspace/Views/Canvas/WorkspaceCanvas.swift`. Model thuần: `core-vm::workspace` (`core-vm-workspace*.md`). Report: `.planning/native-ui/wp/MAC-P5.12-report.md`.

## FFI (không sửa core-vm)

| File | Nội dung |
|---|---|
| `apps/core/crates/ffi-swift/src/ws_geom.rs` | hàm phẳng `ws_layout_*` (JSON cây layout vào / ra: `geom` = boxes + frames + dividers, split, remove, move, swap, set_ratio, even, rename, neighbor, preset, preset_allowed, fits, settle, frames, set_frame), `ws_snap` / `ws_snapped` / `ws_ratio_label` / `ws_ratio_clamp`, `ws_stage_*` (mode, count, pair, follow, open_beside, keys, boxes, seg) |
| `apps/core/crates/ffi-swift/src/ws_drag.rs` | `WsDragFfi` (bọc `PaneDrag`, compass bật, `set_geom` một lần rồi `down` / `moved` / `swap_changed` / `up` / `escape`), `ws_compass_tiles`, `ws_drop_fit` |
| `apps/mac/Sources/OrreryBridge/Workspace/{WsGeom,WsDrag}.swift` | `WsTree` (giữ JSON + `leaves` / `geom` / `frames` đã tính sẵn, mỗi thao tác trả `WsTree` mới), `WsSnap`, `WsStage`, `WsDrag`, `WsCompass` |

## FeatureWorkspace

| File | Nội dung |
|---|---|
| `Model/WorkspaceLayout.swift`, `+Tree.swift` | `groups` (mỗi group = lá của cây, có tab strip) + `tree: WsTree?`; `attach` / `close` giữ cây đồng bộ, `setRatio`, `equalize`, `applyPreset`, `moveGroup`, `swapGroups`, `focusNeighbor`, `swapNeighbor`, `settleFrames` (project = cwd tab active), `setFrame`; `maxGroups` 6; bỏ `weight` |
| `Model/SavedLayout.swift`, `WorkspaceLayout+Reopen.swift` | `SavedLayout.tree` (lá = index group); bản cũ không có `tree` thì dựng hàng từ `weight` (`rowTree`) |
| `Model/WorkspaceModel.swift`, `+Canvas.swift` | stage: `stageMode` (mặc định `grid`, khác web), `stageCount`, `stagePair`, `shownGroupIds`, `setSeg`, `openBeside`; key prefs `ccm.ws.layoutMode` / `ccm.ws.stageCount`; undo layout 5 s (`mutateTree`, `undoLayout`, `canUndoLayout` chỉ khi tập group không đổi); `applyDrop`, `presetBlock` |
| `Model/CanvasGeometry.swift` | thuần: box -> `CGRect` (seam `Size.seam`), chừa chrome group frame (head 30, pad 4), `CanvasDividerGeom`, nhãn compass |
| `Views/Canvas/WorkspaceCanvas.swift` | `ZStack` mọi `GroupView` đặt bằng `frame` + `offset`, `ForEach` theo `group.id` (không dựng lại khi đổi ratio); frames dưới, dividers trên, overlay kéo + undo bar |
| `Views/Canvas/CanvasDivider.swift` | kéo (snap 1/3 1/2 2/3, nhãn "50 / 50", grip 3 chấm), dbl click về 0.5, phím mũi tên 5%, VoiceOver adjustable |
| `Views/Canvas/CanvasDragModel.swift`, `CanvasDragOverlay.swift` | kéo từ grip PaneHeader trong chế độ lưới; ⌘ = swap; Esc huỷ (NSEvent monitor); veil "Đang kéo", compass 5 ô 44 px, preview nửa pane, nhãn, "quá hẹp", ghost |
| `Views/Canvas/GroupFrameView.swift` | viền + head 30 px (tên, "N pane", menu: đổi tên, 8 tone theo palette) |
| `Views/Canvas/StageBar.swift` | segmented 1 / 2 / Lưới (ẩn "2" khi canvas < 440), `LayoutMenu` (6 preset, lý do disabled, Chia đều, Hoàn tác), `LayoutUndoBar` |
| `Views/WorkspaceView.swift` | gọi `StageBar` (khi >= 2 group) + `WorkspaceCanvas`; `PaneHeader` có grip + gesture kéo |

## P5.12b: fold, zoom, dim, drop ngoài, SplitHint, menu layout, phím

| File | Nội dung |
|---|---|
| `ffi-swift/src/ws_fold.rs` | `ws_layout_fold(tree, w, h, strip_w, strip_h)` bọc `fold_layout` + `folded_keys` + project đang gập (`WsFoldDto`: tree đã gập, `locked` path divider, `folded_keys`, `shut`) |
| `OrreryBridge/Workspace/WsFold.swift` | `WsTree.hasFolded`, `WsTree.folding(...)` -> `WsFold` |
| `Model/CanvasGeometry.swift` | `layout` tự gập khi có frame `folded` (strip 36 x 34 px, pane gập bị bỏ, divider `locked` / thuộc project gập bị bỏ, `CanvasLayout.folded`), `zoomed(key:size:)`, `isStrip` |
| `Model/WorkspaceLayout+Tree.swift` | `toggleFold(project)` (không gập frame cuối cùng; gập frame đang focus thì dời focus sang group còn mở) |
| `Model/WorkspaceModel+Pane.swift` | zoom (`toggleZoom`, `zoomActiveId` chỉ hiệu lực khi grid + >= 2 group, tự xoá khi focus đổi sang group khác, `zoomHidden`), dim (`dimInactive` key `ccm.workspace.dim`, mặc định tắt; `isDimmed`), SplitHint (`skipSplitHint`, `acceptSplitHint` = `setSeg(.two)`), `PaneLayoutContext` + `runPaneLayout` (LAY-006), `focusNeighbor` / `swapNeighbor` (chỉ grid, swap qua `mutateTree` nên có undo), `dropExternal` |
| `Model/SplitHint.swift` | thuần: `suggestion`, `hint` (chỉ khi tập con pane hẹp), `signature`, skip max 200, key `ccm.next.splitHintSkip` |
| `Model/CanvasDrop.swift` | `CanvasDropPayload` (`ws.tab:<id>`, `ws.file:<path>` (kết thúc `/` = thư mục), `project:p:<path>` của Rail; project máy khác bị từ chối), `CanvasDropGeometry` (zone từ tile la bàn + slop 6 px, preview nửa pane, `fits` qua `ws_drop_fit`), `WorkspaceLayout.moveTab` / `placeNew` / `insertTab` / `canDetach` (đủ max group thì thả cạnh = gộp vào group đích) |
| `Views/Canvas/CanvasExternalDrop.swift` | `ExternalDropModel`, `CanvasDropDelegate` (`onDrop` plainText trên ZStack canvas, `dropUpdated` cập nhật hit), `CanvasExternalDropOverlay` (la bàn + preview) |
| `Views/Canvas/CanvasPaneChrome.swift` | `DimVeil` (lớp phủ `palette.surface` alpha 0.38, không opacity cứng), `SplitHintBanner` |
| `Views/Canvas/GroupFrameView.swift` | nút gập / mở ở head, strip dọc khi rộng <= 72 px (chấm, số pane, tên xoay), strip ngang giữ head |
| `Views/PaneLayoutMenu.swift` | menu "..." của pane: chia phải / xuống, focus + đổi chỗ pane kề (thứ tự phải, dưới, trái, trên như web), zoom / thu về, tách tab, đóng; xuất hiện theo `PaneLayoutContext.items` |
| `Router/AppModel+PaneCommands.swift` | `CommandId.paneZoom` (Cmd+Shift+Enter), `dimInactive`, `focus{Left,Right,Up,Down}` (Cmd+Opt+mũi tên), `swap*` (Cmd+Opt+Shift+mũi tên); route qua `perform` -> `performTool` -> `performPane`; KeyMonitor bắt chord vì không có trong menu |
| `FeatureFiles/Views/FilesView.swift` | row Explorer `.draggable("ws.file:<path>")`; tab trong `GroupView` `.draggable("ws.tab:<id>")` |

Lý do giữ: zoom / dim / skip nằm trong `WorkspaceModel` (không persist zoom); SplitHint "Tách" trên mac = chuyển sang xem 2 pane vì mac chưa có workspace tab; DRP-010 file chỉ mở Explorer ở thư mục cha (chưa preselect file).

## Test

`Tests/FeatureWorkspaceTests/WorkspaceCanvasTests.swift` (WsTree, CanvasGeometry, WsDrag qua FFI thật, stage / undo / preset / saved layout), `CanvasFoldZoomTests.swift` (fold, zoom, dim, focus / swap neighbor, menu pane, SplitHint, drop ngoài), `AppShellTests/PaneCommandsTests.swift` (chord + route), `WorkspaceLayoutTests`, `WorkspaceFeaturesTests`; Rust `ws_fold::tests`.

## Chưa làm

StageList / kéo hàng vào nửa phải (CAN-014..019), palette command undo layout, tab merge khi thả trên tab strip, webview hide khi overlay, toggle dim trong Settings, preselect file khi thả file Explorer. Snapshot `ws.*` chưa chụp.
