import SwiftUI

public struct PopoverCard<Content: View>: View {
    let width: CGFloat
    let content: Content

    public init(width: CGFloat, @ViewBuilder content: () -> Content) {
        self.width = width
        self.content = content()
    }

    public var body: some View {
        VStack(spacing: 0) { content }
            .frame(width: width)
            .elevation(.floating, surface: .raised, radius: Radius.card)
    }
}

public struct MenuEntry: Identifiable {
    public var id: String
    public var title: String
    public var icon: Icon
    public var shortcut: Shortcut?
    public var run: () -> Void

    public init(id: String, title: String, icon: Icon, shortcut: Shortcut? = nil, run: @escaping () -> Void) {
        self.id = id
        self.title = title
        self.icon = icon
        self.shortcut = shortcut
        self.run = run
    }
}

public struct KitMenuButton: View {
    let title: String
    let icon: Icon?
    let variant: ButtonVariant
    let disabled: Bool
    let entries: [MenuEntry]

    public init(_ title: String, icon: Icon? = nil, variant: ButtonVariant = .secondary, disabled: Bool = false, entries: [MenuEntry]) {
        self.title = title
        self.icon = icon
        self.variant = variant
        self.disabled = disabled
        self.entries = entries
    }

    public var body: some View {
        Menu {
            ForEach(entries) { e in
                Button(action: e.run) { Label(e.title, systemImage: e.icon.rawValue) }
            }
        } label: {
            HStack(spacing: Space.sm) {
                if let icon { KitIcon(icon, size: .sm, tone: variant == .primary ? .inverse : .primary) }
                KitText(title, .smallStrong, tone: variant == .primary ? .inverse : .primary)
                KitIcon(.chevronDown, size: .xs, tone: variant == .primary ? .inverse : .tertiary)
            }
        }
        .menuStyle(.button)
        .menuIndicator(.hidden)
        .buttonStyle(KitButtonStyle(variant: variant))
        .fixedSize()
        .disabled(disabled || entries.isEmpty)
        .accessibilityLabel(title)
    }
}

public struct MenuButton: View {
    let icon: Icon
    let label: String
    let entries: [MenuEntry]

    public init(_ icon: Icon, label: String, entries: [MenuEntry]) {
        self.icon = icon
        self.label = label
        self.entries = entries
    }

    public var body: some View {
        Menu {
            ForEach(entries) { e in
                Button(action: e.run) { Label(e.title, systemImage: e.icon.rawValue) }
            }
        } label: {
            KitIcon(icon, size: .md, tone: .tertiary)
        }
        .menuStyle(.borderlessButton)
        .menuIndicator(.hidden)
        .fixedSize()
        .help(label)
        .accessibilityLabel(label)
    }
}

