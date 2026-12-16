import SwiftUI

public struct SettingsFlash: ViewModifier {
    @Environment(ThemeStore.self) private var theme
    let active: Bool

    public func body(content: Content) -> some View {
        content
            .padding(.horizontal, Space.md)
            .background(
                RoundedRectangle(cornerRadius: Radius.control, style: .continuous)
                    .fill(theme.palette.selected.color)
                    .opacity(active ? 1 : 0)
            )
            .padding(.horizontal, -Space.md)
            .animation(Motion.animation(theme.motion, .base), value: active)
    }
}

public extension View {
    func settingsFlash(_ active: Bool) -> some View {
        modifier(SettingsFlash(active: active))
    }
}

public struct SettingsSearchField: View {
    let placeholder: String
    @Binding var query: String

    public init(_ placeholder: String, query: Binding<String>) {
        self.placeholder = placeholder
        self._query = query
    }

    public var body: some View {
        HStack(spacing: Space.xs) {
            KitTextField(placeholder, text: $query, icon: .search)
            if !query.isEmpty {
                IconButton(.close, label: L.s("action.cancel")) { query = "" }
            }
        }
    }
}
