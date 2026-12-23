import SwiftUI
import AppKit

public struct PopoverCard<Content: View>: View {
    let width: CGFloat
    let radius: CGFloat
    let id: String
    let content: Content

    public init(width: CGFloat, radius: CGFloat = Radius.card, id: String = "popover", @ViewBuilder content: () -> Content) {
        self.radius = radius
        self.id = id
        self.width = width
        self.content = content()
    }

    public var body: some View {
        VStack(spacing: 0) { content }
            .frame(width: width)
            .elevation(.floating, surface: .raised, radius: radius)
            .accessibilityElement(children: .contain)
            .kitID("popover", id)
    }
}

public struct MenuEntry: Identifiable {
    public var id: String
    public var title: String
    public var icon: Icon
    public var shortcut: Shortcut?
    public var disabled: Bool
    public var destructive: Bool
    public var separatorBefore: Bool
    public var help: String?
    public var checked: Bool?
    public var run: () -> Void

    public init(
        id: String, title: String, icon: Icon, shortcut: Shortcut? = nil, disabled: Bool = false, destructive: Bool = false,
        separatorBefore: Bool = false, help: String? = nil, checked: Bool? = nil, run: @escaping () -> Void
    ) {
        self.help = help
        self.checked = checked
        self.id = id
        self.title = title
        self.icon = icon
        self.shortcut = shortcut
        self.disabled = disabled
        self.destructive = destructive
        self.separatorBefore = separatorBefore
        self.run = run
    }
}

public struct KitMenuButton: View {
    @State private var open = false
    let title: String
    let icon: Icon?
    let variant: ButtonVariant
    let size: KitButtonSize
    let disabled: Bool
    let entries: [MenuEntry]

    public init(_ title: String, icon: Icon? = nil, variant: ButtonVariant = .secondary, size: KitButtonSize = .sm, disabled: Bool = false, entries: [MenuEntry]) {
        self.size = size
        self.title = title
        self.icon = icon
        self.variant = variant
        self.disabled = disabled
        self.entries = entries
    }

    public var body: some View {
        let tone: Tone = variant == .primary || variant == .danger ? .inverse : .primary
        Button { open.toggle() } label: {
            HStack(spacing: Space.sm) {
                if let icon { KitIcon(icon, size: .sm, tone: tone) }
                KitText(title, .smallStrong, tone: tone)
                KitIcon(.chevronDown, size: .xs, tone: variant == .primary ? .inverse : .tertiary)
            }
        }
        .buttonStyle(KitButtonStyle(variant: variant, size: size))
        .focusEffectDisabled()
        .fixedSize()
        .dialogStop(!(disabled || entries.isEmpty), outline: KitShape.control, opensMenu: true) { open.toggle() }
        .disabled(disabled || entries.isEmpty)
        .kitMenuPopover(isPresented: $open, entries: entries)
        .accessibilityLabel(title)
    }
}

public struct MenuButton: View {
    @State private var open = false
    let icon: Icon
    let label: String
    let entries: [MenuEntry]

    public init(_ icon: Icon, label: String, entries: [MenuEntry]) {
        self.icon = icon
        self.label = label
        self.entries = entries
    }

    public var body: some View {
        IconButton(icon, label: label) { open.toggle() }
            .disabled(entries.isEmpty)
            .kitMenuPopover(isPresented: $open, entries: entries)
    }
}

@MainActor
public enum KitMenu {
    public static func build(_ entries: [MenuEntry]) -> NSMenu {
        let menu = NSMenu()
        menu.autoenablesItems = false
        for e in entries {
            if e.separatorBefore, !menu.items.isEmpty { menu.addItem(.separator()) }
            let item = NSMenuItem(title: e.title, action: #selector(MenuAction.run(_:)), keyEquivalent: "")
            item.image = NSImage(systemSymbolName: e.icon.rawValue, accessibilityDescription: nil)
            let action = MenuAction(e.run)
            item.target = action
            item.representedObject = action
            item.isEnabled = !e.disabled
            item.toolTip = e.help
            if let on = e.checked { item.state = on ? .on : .off }
            if e.destructive {
                item.attributedTitle = NSAttributedString(string: e.title, attributes: [.foregroundColor: NSColor.systemRed])
            }
            menu.addItem(item)
        }
        return menu
    }

    public static func pop(_ entries: [MenuEntry]) {
        guard !entries.isEmpty, let event = NSApp.currentEvent, let view = event.window?.contentView else { return }
        NSMenu.popUpContextMenu(build(entries), with: event, for: view)
    }
}

final class MenuAction: NSObject {
    let action: () -> Void

    init(_ action: @escaping () -> Void) {
        self.action = action
    }

    @objc func run(_ sender: Any?) {
        action()
    }
}
