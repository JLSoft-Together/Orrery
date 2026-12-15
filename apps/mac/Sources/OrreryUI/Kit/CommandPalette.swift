import SwiftUI

public struct PaletteItem: Identifiable {
    public var id: String
    public var title: String
    public var subtitle: String?
    public var icon: Icon
    public var tone: Tone
    public var shortcut: Shortcut?
    public var run: () -> Void

    public init(id: String, title: String, subtitle: String? = nil, icon: Icon, tone: Tone = .secondary, shortcut: Shortcut? = nil, run: @escaping () -> Void) {
        self.id = id
        self.title = title
        self.subtitle = subtitle
        self.icon = icon
        self.tone = tone
        self.shortcut = shortcut
        self.run = run
    }
}

public enum PaletteFilter {
    public static func filter<T>(_ items: [T], query: String, text: (T) -> String) -> [T] {
        let words = query.lowercased().split(separator: " ").map(String.init)
        guard !words.isEmpty else { return items }
        return items.filter { item in
            let hay = text(item).lowercased()
            return words.allSatisfy { hay.contains($0) }
        }
    }
}

public struct PaletteCursor: Sendable, Equatable {
    public static let page = 8
    public private(set) var index = 0

    public init(index: Int = 0) {
        self.index = index
    }

    public mutating func reset() { index = 0 }

    public mutating func clamp(count: Int) {
        index = count == 0 ? 0 : min(max(index, 0), count - 1)
    }

    @discardableResult
    public mutating func handle(_ key: FieldKey, count: Int) -> Bool {
        guard count > 0 else { return key == .up || key == .down }
        switch key {
        case .down: index = (index + 1) % count
        case .up: index = (index - 1 + count) % count
        case .pageDown: index = min(index + Self.page, count - 1)
        case .pageUp: index = max(index - Self.page, 0)
        case .submit, .cancel: return false
        }
        return true
    }
}

public struct CommandPalette: View {
    @Environment(ThemeStore.self) private var theme
    @State private var query = ""
    @State private var cursor = PaletteCursor()
    let placeholder: String
    let items: [PaletteItem]
    let dismiss: () -> Void

    public init(placeholder: String = L.s("palette.placeholder"), items: [PaletteItem], dismiss: @escaping () -> Void) {
        self.placeholder = placeholder
        self.items = items
        self.dismiss = dismiss
    }

    private var shown: [PaletteItem] {
        PaletteFilter.filter(items, query: query) { "\($0.title) \($0.subtitle ?? "")" }
    }

    public var body: some View {
        let list = shown
        ZStack(alignment: .top) {
            theme.palette.scrim.onTapGesture(perform: dismiss)
            PopoverCard(width: Size.palette) {
                HStack(spacing: Space.md) {
                    KitTextField(placeholder, text: $query, icon: .search, autoFocus: true) { key in handle(key, list) }
                    KeyHint("esc")
                }
                .padding(.horizontal, Space.xxl)
                .frame(height: Size.field)
                .hairline(.bottom)
                if list.isEmpty {
                    KitText(L.s("palette.none"), .small, tone: .tertiary).padding(Space.x3)
                } else {
                    ScrollViewReader { proxy in
                        KitList(Array(list.enumerated()).map { PaletteRow(index: $0.offset, item: $0.element) }) { row in
                            PaletteRowView(item: row.item, on: row.index == cursor.index)
                                .onTapGesture { run(row.item) }
                                .onHover { if $0 { cursor = PaletteCursor(index: row.index) } }
                        }
                        .padding(Space.sm)
                        .frame(maxHeight: Size.paletteList)
                        .onChange(of: cursor.index) { _, i in
                            if list.indices.contains(i) { proxy.scrollTo(list[i].id) }
                        }
                    }
                }
            }
            .padding(.top, Size.field * 2)
        }
        .onChange(of: query) { cursor.reset() }
        .onExitCommand(perform: dismiss)
    }

    private func handle(_ key: FieldKey, _ list: [PaletteItem]) -> Bool {
        switch key {
        case .cancel:
            dismiss()
            return true
        case .submit:
            cursor.clamp(count: list.count)
            if list.indices.contains(cursor.index) { run(list[cursor.index]) }
            return true
        default:
            return cursor.handle(key, count: list.count)
        }
    }

    private func run(_ item: PaletteItem) {
        dismiss()
        item.run()
    }
}

struct PaletteRow: Identifiable {
    var index: Int
    var item: PaletteItem
    var id: String { item.id }
}

struct PaletteRowView: View {
    @Environment(ThemeStore.self) private var theme
    let item: PaletteItem
    let on: Bool

    var body: some View {
        HStack(spacing: Space.lg) {
            KitIcon(item.icon, size: .md, tone: item.tone)
            KitText(item.title, .body)
            if let s = item.subtitle { KitText(s, .small, tone: .tertiary, truncation: .middle) }
            Spacer(minLength: Space.md)
            if let k = item.shortcut { KeyHint(k) }
        }
        .padding(.horizontal, Space.lg)
        .frame(height: Size.row)
        .background(RoundedRectangle(cornerRadius: Radius.control).fill((on ? theme.palette.selected : RGBA(0, alpha: 0)).color))
        .contentShape(Rectangle())
        .accessibilityAddTraits(on ? [.isButton, .isSelected] : .isButton)
    }
}
