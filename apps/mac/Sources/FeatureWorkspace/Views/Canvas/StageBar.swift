import SwiftUI
import OrreryBridge
import OrreryUI

struct StageBar: View {
    @Bindable var model: WorkspaceModel
    let canvas: CGSize

    var body: some View {
        let narrow = canvas.width < 2 * 220
        HStack(spacing: Space.md) {
            Segmented(
                segments(narrow: narrow),
                selection: Binding(get: { model.seg }, set: { model.setSeg($0) }),
                disabled: model.layout.groups.count < 2 ? [.two] : [],
                label: L.s("ws.stage.label"),
                id: "ws-stage"
            )
            .fixedSize()
            Spacer(minLength: Space.md)
            KitMenuButton(L.s("ws.layout.menu"), icon: .layouts, variant: .secondary, entries: LayoutMenu.entries(model, canvas: canvas))
                .kitID("ws", "layout-menu")
        }
        .padding(.horizontal, Space.lg)
        .frame(height: Size.tabStrip - 6)
        .kitSurface(.surface)
        .hairline(.bottom)
    }

    private func segments(narrow: Bool) -> [(StageSeg, String)] {
        var out: [(StageSeg, String)] = [(.one, "1")]
        if !narrow { out.append((.two, "2")) }
        out.append((.grid, L.s("ws.stage.grid")))
        return out
    }
}

@MainActor
enum LayoutMenu {
    static let presets: [(WsPreset, String, Icon)] = [
        (.one, "ws.layout.preset.one", .terminal),
        (.cols2, "ws.layout.preset.cols2", .split),
        (.cols3, "ws.layout.preset.cols3", .layouts),
        (.grid2, "ws.layout.preset.grid2", .grid),
        (.mainCol, "ws.layout.preset.mainCol", .layouts),
        (.topTwo, "ws.layout.preset.topTwo", .layouts),
    ]

    static func reason(_ block: WorkspaceModel.PresetBlock) -> String {
        switch block {
        case .single: L.s("ws.layout.disabled.single")
        case .frames: L.s("ws.layout.disabled.frames")
        case .tooSmall: L.s("ws.layout.disabled.small")
        }
    }

    static func entries(_ model: WorkspaceModel, canvas: CGSize) -> [MenuEntry] {
        let block = model.presetBlock(canvas: canvas)
        let current = presets.first { p in
            guard p.0 != .one, let t = model.layout.tree else { return false }
            return WsTree.preset(p.0, keys: t.leaves, focus: model.layout.focusedGroup?.id) == t
        }?.0
        var out: [MenuEntry] = presets.map { preset, key, icon in
            let blocked = block != nil
            let mark = (preset == .one ? model.seg == .one : preset == current) ? "\u{2713} " : ""
            let suffix = blocked ? " (\(reason(block!)))" : ""
            return MenuEntry(id: "preset-\(preset.rawValue)", title: mark + L.s(key) + suffix, icon: icon, disabled: blocked) { model.applyPreset(preset) }
        }
        out.append(MenuEntry(id: "even", title: L.s("ws.layout.even"), icon: .grid, disabled: block == .single, separatorBefore: true) { model.evenLayout() })
        out.append(MenuEntry(id: "undo", title: L.s("ws.layout.undo"), icon: .undo, disabled: !model.canUndoLayout) { model.undoLayout() })
        out.append(MenuEntry(id: "dim", title: (model.dimInactive ? "\u{2713} " : "") + L.s("ws.layout.dim"), icon: .read, separatorBefore: true) { model.toggleDim() })
        return out
    }
}

struct LayoutUndoBar: View {
    @Environment(ThemeStore.self) private var theme
    @Bindable var model: WorkspaceModel

    var body: some View {
        let p = theme.palette
        if model.canUndoLayout, let u = model.undo {
            HStack(spacing: Space.lg) {
                KitIcon(.layouts, size: .sm, tone: .secondary)
                KitText(L.s(u.labelKey), .small)
                KitButton(L.s("ws.layout.undo"), icon: .undo, variant: .secondary, id: "ws-layout-undo") { model.undoLayout() }
            }
            .padding(.horizontal, Space.xl)
            .frame(height: Size.button + 8)
            .shapeChrome(RoundedRectangle(cornerRadius: Radius.card), fill: p.raised, stroke: p.line2)
            .fixedSize()
            .padding(.bottom, Space.xl)
            .kitID("ws", "undo-bar")
            .transition(.opacity)
        }
    }
}
