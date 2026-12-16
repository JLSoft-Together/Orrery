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
    let id: String?
    let onSubmit: () -> Void

    public init(_ placeholder: String, query: Binding<String>, id: String? = nil, onSubmit: @escaping () -> Void = {}) {
        self.placeholder = placeholder
        self._query = query
        self.id = id
        self.onSubmit = onSubmit
    }

    public var body: some View {
        HStack(spacing: Space.xs) {
            KitTextField(placeholder, text: $query, icon: .search, id: id, onSubmit: onSubmit)
            if !query.isEmpty {
                IconButton(.close, label: L.s("action.cancel")) { query = "" }
            }
        }
    }
}
