import SwiftUI
import OrreryBridge
import OrreryUI

enum RailSpace {
    static let name = "ccm.rail"
}

final class RailYBox {
    var y: CGFloat = 0
}

struct RailDropLine: View {
    @Environment(ThemeStore.self) private var theme

    var body: some View {
        Rectangle().fill(theme.palette.accent.color).frame(height: Size.seam).allowsHitTesting(false)
    }
}

struct RailSessionInteractions: ViewModifier {
    let row: RailRow
    let model: RailModel
    let actions: RailActions
    @State private var box = RailYBox()
    @State private var targeted = false

    @ViewBuilder func body(content: Content) -> some View {
        if let ref = row.session {
            let base = content
                .onGeometryChange(for: CGFloat.self) { $0.frame(in: .named(RailSpace.name)).minY } action: { box.y = $0 }
                .onHover { model.rowHover(ref, y: box.y, inside: $0) }
            base
                .draggable(beginDrag(ref))
                .dropDestination(for: String.self) { items, _ in drop(items, onto: ref) } isTargeted: { targeted = $0 }
                .overlay(alignment: .top) { if targeted, canDrop(onto: ref) { RailDropLine() } }
        } else {
            content
        }
    }

    private func beginDrag(_ ref: SessionRef) -> String {
        model.dragSource = ref
        return RailPinDrop.payload(ref)
    }

    private func canDrop(onto target: SessionRef) -> Bool {
        guard let source = model.dragSource else { return false }
        return model.dropVerdict(source: source, target: target) != .reject
    }

    private func drop(_ items: [String], onto target: SessionRef) -> Bool {
        model.dragSource = nil
        guard let key = items.first, let source = RailPinDrop.parse(key), source != target else { return false }
        switch model.dropVerdict(source: source, target: target) {
        case .pin: actions.movePin(source, target)
        case .merge: actions.mergeSession(source, target)
        case .reject:
            actions.dropRejected()
            return false
        }
        return true
    }
}

struct RailIconButton<Glyph: View, Badge: View>: View {
    @Environment(ThemeStore.self) private var theme
    @State private var hovering = false
    let title: String
    let selected: Bool
    let action: () -> Void
    let glyph: Glyph
    let badge: Badge

    init(title: String, selected: Bool = false, action: @escaping () -> Void, @ViewBuilder glyph: () -> Glyph, @ViewBuilder badge: () -> Badge) {
        self.title = title
        self.selected = selected
        self.action = action
        self.glyph = glyph()
        self.badge = badge()
    }

    var body: some View {
        let p = theme.palette
        Button(action: action) {
            glyph
                .frame(maxWidth: .infinity, minHeight: Size.row, maxHeight: Size.row)
                .background(KitShape.control.fill(selected ? p.ink.with(alpha: Dim.Tint.selected(dark: p.isDark)).color : hovering ? p.ink.with(alpha: Dim.Tint.hover(dark: p.isDark)).color : Color.clear))
                .overlay(alignment: .topTrailing) { badge }
                .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .onHover { hovering = $0 }
        .help(title)
        .accessibilityLabel(title)
        .accessibilityAddTraits(selected ? [.isButton, .isSelected] : .isButton)
    }
}

struct RailIconTreeRow: View {
    let row: RailIconRow
    let selected: Bool
    let onTap: () -> Void

    var body: some View {
        switch row.kind {
        case .project(let waiting, _):
            RailIconButton(title: row.title, action: onTap) {
                KitIcon(.folder, size: .lg, tone: .tertiary)
            } badge: {
                if waiting > 0 { CountBadge(waiting) }
            }
        case .session(let status, _):
            RailIconButton(title: "\(row.title), \(L.s(status.labelKey))", selected: selected, action: onTap) {
                StatusIcon(status, size: .lg)
            } badge: {
                EmptyView()
            }
        }
    }
}

enum RailProjectDrag {
    static let prefix = "project:"

    static func payload(_ id: String) -> String { prefix + id }

    static func parse(_ text: String) -> String? {
        text.hasPrefix(prefix) ? String(text.dropFirst(prefix.count)) : nil
    }
}

struct RailProjectInteractions: ViewModifier {
    let row: RailRow
    let model: RailModel
    @State private var targeted = false

    func body(content: Content) -> some View {
        content
            .draggable(RailProjectDrag.payload(row.id))
            .dropDestination(for: String.self) { items, _ in
                guard let source = items.first.flatMap(RailProjectDrag.parse) else { return false }
                model.moveProject(source, onto: row.id)
                return true
            } isTargeted: { targeted = $0 }
            .overlay(alignment: .top) { if targeted { RailDropLine() } }
    }
}
