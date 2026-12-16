import SwiftUI

public enum TabOrder {
    public static let dragPrefix = "kit.tab:"

    public static func move(_ ids: [String], id: String, to index: Int) -> [String] {
        guard let from = ids.firstIndex(of: id) else { return ids }
        var out = ids
        out.remove(at: from)
        out.insert(id, at: min(max(index, 0), out.count))
        return out
    }

    public static func shift(_ ids: [String], id: String, by delta: Int) -> [String] {
        guard let from = ids.firstIndex(of: id) else { return ids }
        return move(ids, id: id, to: min(max(from + delta, 0), ids.count - 1))
    }

    public static func drop(_ ids: [String], dragged: String, onto target: String) -> [String] {
        guard dragged != target, let to = ids.firstIndex(of: target), ids.contains(dragged) else { return ids }
        return move(ids, id: dragged, to: to)
    }

    public static func payload(_ id: String) -> String { dragPrefix + id }

    public static func parse(_ payload: String) -> String? {
        payload.hasPrefix(dragPrefix) ? String(payload.dropFirst(dragPrefix.count)) : nil
    }
}

struct TabReorderModifier: ViewModifier {
    @Environment(ThemeStore.self) private var theme
    @State private var targeted = false
    let id: String
    @Binding var order: [String]

    func body(content: Content) -> some View {
        content
            .draggable(TabOrder.payload(id))
            .dropDestination(for: String.self) { items, _ in
                guard let dragged = items.compactMap(TabOrder.parse).first else { return false }
                let next = TabOrder.drop(order, dragged: dragged, onto: id)
                guard next != order else { return false }
                order = next
                return true
            } isTargeted: { targeted = $0 }
            .overlay(alignment: .leading) {
                if targeted { Rectangle().fill(theme.palette.accent.color).frame(width: Size.focusRing) }
            }
            .accessibilityAction(named: L.s("tab.moveLeft")) { order = TabOrder.shift(order, id: id, by: -1) }
            .accessibilityAction(named: L.s("tab.moveRight")) { order = TabOrder.shift(order, id: id, by: 1) }
    }
}

extension View {
    public func kitTabReorder(id: String, order: Binding<[String]>) -> some View {
        modifier(TabReorderModifier(id: id, order: order))
    }
}

public struct TabMoveKeys: View {
    let order: Binding<[String]>
    let active: String?

    public init(order: Binding<[String]>, active: String?) {
        self.order = order
        self.active = active
    }

    public var body: some View {
        ZStack {
            Button("") { shift(-1) }.keyboardShortcut(.pageUp, modifiers: [.command, .shift])
            Button("") { shift(1) }.keyboardShortcut(.pageDown, modifiers: [.command, .shift])
        }
        .buttonStyle(.plain)
        .frame(width: 0, height: 0)
        .opacity(0)
        .accessibilityHidden(true)
    }

    private func shift(_ d: Int) {
        guard let active else { return }
        order.wrappedValue = TabOrder.shift(order.wrappedValue, id: active, by: d)
    }
}
