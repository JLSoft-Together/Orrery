# MAC-P5.12 report: canvas, stage, divider, group frame, drag / drop, compass, layout menu (mac)

Ngày 2026-12-16. Model dùng `core-vm::workspace` qua ffi-swift (không sửa core-vm). Index: `.code_index/mac-workspace-canvas.md`.

## Đã làm

- FFI mới: `apps/core/crates/ffi-swift/src/ws_geom.rs` (cây layout JSON: geom, split, remove, move, swap, set_ratio, even, rename, neighbor, preset, fits, settle, frames, set_frame; snap; stage) và `ws_drag.rs` (`WsDragFfi` bọc `PaneDrag`, compass tiles, `drop_fit`). `lib.rs` thêm 4 dòng `mod` / `pub use`.
- Bridge Swift: `apps/mac/Sources/OrreryBridge/Workspace/{WsGeom,WsDrag}.swift` (`WsTree` bất biến, geom / frames tính sẵn 1 lần mỗi thay đổi).
- Model: `FeatureWorkspace/Model/WorkspaceLayout+Tree.swift` (cây + group), `WorkspaceModel+Canvas.swift` (stage, undo 5 s, applyDrop, presetBlock), `CanvasGeometry.swift` (thuần). `PaneGroup.weight` bỏ, `maxGroups` 4 -> 6, `SavedLayout.tree` (bản cũ vẫn mở được từ `weight`).
- View: `Views/Canvas/{WorkspaceCanvas,CanvasDivider,GroupFrameView,CanvasDragModel,CanvasDragOverlay,StageBar}.swift`; `WorkspaceView.swift` gọi canvas, `PaneHeader` thêm grip kéo.
- Parity: CAN-001..007, 010 chưa, CAN-011..013, 021 (stage), CAN-022 một phần (frame, tên, tone), CAN-024/025 phần model (`focusNeighbor`, `swapNeighbor`), DRP-001..009, 012 (undo bar thay toast), LAY-001..003, 005.
- i18n: 31 key `ws.*` (en, vi) chèn vào `OrreryUI/Resources/Localizable.xcstrings` (chèn text, không format lại file).
- Test id: `ws.canvas`, `ws.divider-<path>`, `ws.frame-<project>`, `ws.compass-<zone>`, `ws.drag-overlay`, `ws.drag-label`, `ws.ghost`, `ws.layout-menu`, `ws.undo-bar`, `ws.pane-grip-<tab>`, button `ws-stage`, `ws-layout-undo`.

## Chi tiết kỹ thuật

- Mỗi `PaneGroup` là 1 lá của cây (key = group id). Canvas dựng `ZStack` + `frame` + `offset`, `ForEach` theo group id nên đổi ratio / kéo không dựng lại GroupView / terminal; divider kéo chỉ gọi `ws_layout_set_ratio` + tính lại geom (cây <= 6 lá).
- Gap giữa pane giữ `Size.seam` (1 pt, kiểu mac hiện có), không phải 8 px của web.
- Frame: `settleFrames` gộp theo cwd của tab active, chạy sau split / close / move. Có frame thì preset bị khoá (LAY-002 "có group").

## Test thật

- `swift test` (scratch build riêng) đủ bộ: pass, `FeatureWorkspaceTests` 48 test (mới 24: WsTree 5, CanvasGeometry 3, WsDrag 5 qua FFI thật, WorkspaceModelCanvas 8, sửa test weight cũ).
- `cargo check -p ffi-swift`, `cargo test -p ffi-swift --lib` 65 ok. `node scripts/mac-core.mjs` ok.
- Chưa chạy app thật, chưa chụp snapshot.

## Treo / lệch spec

- Mặc định `stageMode = grid` khi chưa có key (spec CAN-011 nói stage): để không đổi hành vi mac hiện tại; đổi 1 dòng trong `WorkspaceModel.init`.
- Stage mode chỉ mount group đang hiện (như đổi tab hiện tại, không giữ pane ẩn mount).
- Chưa làm: fold group thành strip 36 px (CAN-008, CAN-022 gập), zoom + chip `+N ẩn` (CAN-009), dim pane không focus (CAN-010), StageList + kéo hàng (CAN-014..019, thuộc rail), kéo tab / project / file Explorer vào canvas (DRP-001 phần tab / project, DRP-010), SplitHint (DRP-011), webview hide khi overlay (DRP-006 phần webview / BRW-014), menu layout "..." (LAY-006), phím Alt+mũi tên nối `focusNeighbor` / `swapNeighbor` (cần KeyRouter, ngoài phạm vi), tab merge khi thả.
- Snapshot `ws.stage-one`, `ws.stage-two`, `ws.grid-6pane`, `ws.empty`, `ws.drag-compass`, `ws.layout-menu` chưa chụp: cần chủ nhân duyệt khi chụp.
- Ảnh tạm: không chụp, không có gì để xoá.
