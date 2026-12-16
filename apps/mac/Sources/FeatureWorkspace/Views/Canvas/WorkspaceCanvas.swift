import SwiftUI
import OrreryBridge
import OrreryUI

struct WorkspaceCanvas<Pane: View>: View {
    @Bindable var model: WorkspaceModel
    let hooks: WorkspaceHooks
    let pane: (PaneTab, Bool) -> Pane
    @State private var drag = CanvasDragModel()

    var body: some View {
        GeometryReader { geo in
            let size = geo.size
            let grid = model.stageMode == .grid
            let shown = model.shownGroupIds
            let canvas = grid
                ? CanvasGeometry.layout(tree: model.layout.tree, size: size, gap: Size.seam)
                : CanvasLayout(panes: CanvasGeometry.stage(keys: shown, size: size, gap: Size.seam))
            ZStack(alignment: .topLeading) {
                ForEach(Array(canvas.frames.keys.sorted()), id: \.self) { project in
                    if let frame = model.layout.tree?.frames.first(where: { $0.project == project }), let rect = canvas.frames[project] {
                        GroupFrameView(frame: frame, rect: rect) { name, tone in model.layout.setFrame(project, name: name, tone: tone) }
                    }
                }
                ForEach(model.layout.groups) { group in
                    if let r = canvas.panes[group.id] {
                        GroupView(
                            group: group,
                            focused: group.id == (model.layout.focusedGroupId ?? model.layout.groups.first?.id),
                            model: model,
                            hooks: hooks,
                            pane: pane,
                            dragHandle: grid && model.layout.groups.count > 1 ? handle(for: group, rects: canvas.panes, size: size) : nil
                        )
                        .frame(width: r.width, height: r.height)
                        .offset(x: r.minX, y: r.minY)
                    }
                }
                if grid {
                    ForEach(canvas.dividers) { d in
                        CanvasDivider(geom: d) { model.layout.setRatio($0, at: d.path) } onReset: {
                            model.layout.setRatio(0.5, at: d.path)
                        }
                    }
                }
                CanvasDragOverlay(drag: drag, rects: canvas.panes)
                LayoutUndoBar(model: model)
                    .frame(width: size.width, height: size.height, alignment: .bottom)
            }
            .frame(width: size.width, height: size.height, alignment: .topLeading)
            .coordinateSpace(name: CanvasSpace.name)
            .onChange(of: size, initial: true) { _, next in drag.size = next }
            .kitID("ws", "canvas")
        }
    }

    private func handle(for group: PaneGroup, rects: [String: CGRect], size: CGSize) -> PaneDragHandle {
        let title = group.active?.title ?? ""
        return PaneDragHandle(
            update: { start, point in
                drag.size = size
                drag.update(group: group.id, title: title, rects: rects, start: start, at: point)
            },
            end: {
                if let drop = drag.finish() { model.applyDrop(drop) }
            }
        )
    }
}
