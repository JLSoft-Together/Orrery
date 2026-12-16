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

## Test

`Tests/FeatureWorkspaceTests/WorkspaceCanvasTests.swift` (WsTree, CanvasGeometry, WsDrag qua FFI thật, stage / undo / preset / saved layout), `WorkspaceLayoutTests`, `WorkspaceFeaturesTests`.

## Chưa làm

Gập group thành strip 36 px (CAN-008, fold), zoom pane + chip `+N ẩn` (CAN-009), dim pane không focus, StageList / kéo hàng vào nửa phải (CAN-014..019), kéo tab / project / file Explorer vào canvas (DRP-010), SplitHint (DRP-011), menu "..." layout của pane (LAY-006), palette command undo layout. Snapshot `ws.*` chưa chụp.
