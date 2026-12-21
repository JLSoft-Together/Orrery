import SwiftUI
import OrreryBridge
import OrreryUI

struct WorkspaceCanvas<Pane: View>: View {
    @Bindable var model: WorkspaceModel
    let hooks: WorkspaceHooks
    let pane: (PaneTab, Bool) -> Pane
    @State private var drag = CanvasDragModel()
    @State private var external = ExternalDropModel()
    @State private var tabFrames = TabFrameBook()

    var body: some View {
        GeometryReader { geo in
            let size = geo.size
            let grid = model.stageMode == .grid
            let zoomed = model.zoomActiveId
            let shown = model.shownGroupIds
            let canvas = zoomed.map { CanvasGeometry.zoomed(key: $0, size: size) }
                ?? (grid
                    ? CanvasGeometry.layout(tree: model.layout.tree, size: size, gap: Size.seam)
                    : CanvasLayout(panes: CanvasGeometry.stage(keys: shown, size: size, gap: Size.seam)))
            let hint = grid && zoomed == nil ? splitHint(canvas) : nil
            ZStack(alignment: .topLeading) {
                ForEach(Array(canvas.frames.keys.sorted()), id: \.self) { project in
                    if let frame = model.layout.tree?.frames.first(where: { $0.project == project }), let rect = canvas.frames[project] {
                        GroupFrameView(frame: frame, rect: rect, onChange: { name, tone in model.layout.setFrame(project, name: name, tone: tone) }, onFold: { model.toggleFold(project: project) })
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
                            dragHandle: grid && zoomed == nil && model.layout.groups.count > 1 ? handle(for: group, rects: canvas.panes, size: size) : nil,
                            tabFrames: tabFrames,
                            springTab: drag.spring.hovered
                        )
                        .overlay { DimVeil(on: model.isDimmed(group: group.id)) }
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
                CanvasExternalDropOverlay(drop: external)
                if let hint {
                    SplitHintBanner(count: hint.keys.count) { model.acceptSplitHint() } skip: { model.skipSplitHint(hintSignature) }
                        .frame(width: size.width, height: size.height, alignment: .top)
                }
                LayoutUndoBar(model: model)
                    .frame(width: size.width, height: size.height, alignment: .bottom)
            }
            .frame(width: size.width, height: size.height, alignment: .topLeading)
            .coordinateSpace(name: CanvasSpace.name)
            .onDrop(of: [.plainText], delegate: CanvasDropDelegate(model: model, drop: external, rects: canvas.panes, spring: drag.spring, tabFrames: tabFrames))
            .onChange(of: size, initial: true) { _, next in drag.size = next }
            .onAppear {
                drag.tabFrames = tabFrames
                drag.spring.onSpring = { [weak model] in model?.activate($0) }
            }
            .kitID("ws", "canvas")
        }
    }

    private var hintSignature: String { SplitHint.signature(model.layout.groups.map(\.id)) }

    private func splitHint(_ canvas: CanvasLayout) -> SplitHint.Hint? {
        guard model.layout.groups.count >= SplitHint.minPanes else { return nil }
        let panes = model.layout.groups.compactMap { g in
            canvas.panes[g.id].map { SplitHint.PaneSize(key: g.id, width: $0.width, height: $0.height) }
        }
        return SplitHint.hint(panes: panes, skipped: model.splitHintSkipped, signature: hintSignature)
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
