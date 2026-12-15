import SwiftUI

public struct PaletteItem: Identifiable {
    public var id: String
    public var title: String
    public var subtitle: String?
    public var icon: Icon
    public var shortcut: Shortcut?
    public var run: () -> Void

    public init(id: String, title: String, subtitle: String? = nil, icon: Icon, shortcut: Shortcut? = nil, run: @escaping () -> Void) {
        self.id = id
        self.title = title
        self.subtitle = subtitle
        self.icon = icon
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

public struct CommandPalette: View {
    @Environment(ThemeStore.self) private var theme
    @State private var query = ""
    @State private var cursor = 0
    let items: [PaletteItem]
    let dismiss: () -> Void

    public init(items: [PaletteItem], dismiss: @escaping () -> Void) {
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
                    KitTextField(L.s("palette.placeholder"), text: $query, icon: .search, autoFocus: true) { run(list) }
                    KeyHint("esc")
                }
                .padding(.horizontal, Space.xxl)
                .frame(height: Size.field)
                .hairline(.bottom)
                if list.isEmpty {
                    KitText(L.s("palette.none"), .small, tone: .tertiary).padding(Space.x3)
                } else {
                    KitList(Array(list.enumerated()).map { PaletteRow(index: $0.offset, item: $0.element) }) { row in
                        PaletteRowView(item: row.item, on: row.index == cursor).onTapGesture {
                            dismiss()
                            row.item.run()
                        }
                    }
                    .padding(Space.sm)
                    .frame(maxHeight: Size.paletteList)
                }
            }
            .padding(.top, Size.field * 2)
        }
        .onChange(of: query) { cursor = 0 }
        .onKeyPress(.downArrow) { cursor = min(cursor + 1, max(list.count - 1, 0)); return .handled }
        .onKeyPress(.upArrow) { cursor = max(cursor - 1, 0); return .handled }
        .onKeyPress(.escape) { dismiss(); return .handled }
    }

    private func run(_ list: [PaletteItem]) {
        guard list.indices.contains(cursor) else { return }
        let item = list[cursor]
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
            KitIcon(item.icon, size: .md, tone: .secondary)
            KitText(item.title, .body)
            if let s = item.subtitle { KitText(s, .small, tone: .tertiary) }
            Spacer(minLength: Space.md)
            if let k = item.shortcut { KeyHint(k) }
        }
        .padding(.horizontal, Space.lg)
        .frame(height: Size.row)
        .background(RoundedRectangle(cornerRadius: Radius.control).fill((on ? theme.palette.selected : RGBA(0, alpha: 0)).color))
        .contentShape(Rectangle())
    }
}
