import SwiftUI
import OrreryBridge

public struct PaletteItem: Identifiable {
    public var id: String
    public var title: String
    public var subtitle: String?
    public var icon: Icon
    public var tone: Tone
    public var shortcut: Shortcut?
    public var scope: String?
    public var badge: String?
    public var rank = 0
    public var alt: (() -> Void)?
    public var forget: (() -> Void)?
    public var run: () -> Void

    public init(
        id: String, title: String, subtitle: String? = nil, icon: Icon, tone: Tone = .secondary, shortcut: Shortcut? = nil, scope: String? = nil, badge: String? = nil,
        alt: (() -> Void)? = nil, forget: (() -> Void)? = nil, run: @escaping () -> Void
    ) {
        self.scope = scope
        self.badge = badge
        self.alt = alt
        self.forget = forget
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
        guard !query.trimmingCharacters(in: .whitespaces).isEmpty else { return items }
        return items.filter { TextSearch.matches(query, in: text($0)) }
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
        default: return false
        }
        return true
    }
}

public struct PaletteScope: Identifiable, Equatable, Sendable {
    public var id: String
    public var title: String
    public var prefix: Character?

    public init(id: String, title: String, prefix: Character? = nil) {
        self.id = id
        self.title = title
        self.prefix = prefix
    }

    public static func parse(_ query: String, scopes: [PaletteScope]) -> (scope: String?, rest: String) {
        guard let first = query.first, let hit = scopes.first(where: { $0.prefix == first }) else { return (nil, query) }
        return (hit.id, String(query.dropFirst()).trimmingCharacters(in: .whitespaces))
    }

    public static func cycle(_ current: String, in scopes: [PaletteScope], by step: Int) -> String {
        guard let i = scopes.firstIndex(where: { $0.id == current }), !scopes.isEmpty else { return scopes.first?.id ?? current }
        return scopes[(i + step + scopes.count) % scopes.count].id
    }
}

public struct CommandPalette: View {
    @Environment(ThemeStore.self) private var theme
    @State private var query = ""
    @State private var cursor = PaletteCursor()
    @State private var scope: String
    let placeholder: String
    let items: [PaletteItem]
    let scopes: [PaletteScope]
    let step: Int
    let commit: Int
    let hints: [(String, String)]
    let dismiss: () -> Void

    public init(
        placeholder: String = L.s("palette.placeholder"), items: [PaletteItem], scopes: [PaletteScope] = [], step: Int = 0, commit: Int = 0,
        hints: [(String, String)] = [], dismiss: @escaping () -> Void
    ) {
        self.placeholder = placeholder
        self.items = items
        self.scopes = scopes
        self.step = step
        self.commit = commit
        self.hints = hints
        self.dismiss = dismiss
        _scope = State(initialValue: scopes.first?.id ?? "")
    }

    private var parsed: (scope: String?, rest: String) { PaletteScope.parse(query, scopes: scopes) }

    private var activeScope: String { parsed.scope ?? scope }

    private func inScope(_ id: String) -> [PaletteItem] {
        guard !scopes.isEmpty, id != scopes.first?.id else { return items }
        return items.filter { $0.scope == id }
    }

    private var shown: [PaletteItem] {
        PaletteFilter.filter(inScope(activeScope), query: parsed.rest) { "\($0.title) \($0.subtitle ?? "")" }
    }

    public var body: some View {
        let list = shown
        ZStack(alignment: .top) {
            theme.palette.scrim.onTapGesture(perform: dismiss)
            PopoverCard(width: Dim.PaletteBox.width, radius: Dim.PaletteBox.radius) {
                HStack(spacing: Space.md) {
                    KitTextField(placeholder, text: $query, icon: .search, autoFocus: true, size: .regular, appearance: .bare) { key in handle(key, list) }
                    KeyHint("esc")
                }
                .padding(.horizontal, Space.xxl)
                .frame(height: Dim.PaletteBox.field)
                .hairline(.bottom)
                if !scopes.isEmpty { scopeBar }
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
                        .frame(maxHeight: Dim.PaletteBox.listMax)
                        .onChange(of: cursor.index) { _, i in
                            if list.indices.contains(i) { proxy.scrollTo(list[i].id) }
                        }
                    }
                }
                if !hints.isEmpty { hintBar }
            }
            .padding(.top, Dim.PaletteBox.field * 2)
        }
        .onChange(of: query) { cursor.reset() }
        .onChange(of: step) { _ = cursor.handle(.down, count: shown.count) }
        .onChange(of: commit) {
            let list = shown
            cursor.clamp(count: list.count)
            if list.indices.contains(cursor.index) { run(list[cursor.index]) }
        }
        .onExitCommand(perform: dismiss)
        .kitFocusReturn()
        .kitKeyLayer()
    }

    private var scopeBar: some View {
        HStack(spacing: Space.xs) {
            ForEach(scopes) { s in
                let on = s.id == activeScope
                let n = PaletteFilter.filter(inScope(s.id), query: parsed.rest) { "\($0.title) \($0.subtitle ?? "")" }.count
                Button {
                    scope = s.id
                    if parsed.scope != nil { query = parsed.rest }
                    cursor.reset()
                } label: {
                    HStack(spacing: Space.xs) {
                        KitText(s.title, .small, tone: on ? .primary : .tertiary)
                        KitText(String(n), .small, tone: .tertiary).monospacedDigit()
                    }
                    .padding(.horizontal, Dim.PaletteBox.chipPadX)
                    .frame(height: Dim.PaletteBox.chip)
                    .shapeChrome(RoundedRectangle(cornerRadius: Dim.PaletteBox.chipRadius, style: .continuous), fill: on ? theme.palette.selected : RGBA(0, alpha: 0))
                }
                .buttonStyle(.plain)
                .focusEffectDisabled()
                .accessibilityAddTraits(on ? [.isButton, .isSelected] : .isButton)
            }
            Spacer(minLength: 0)
        }
        .padding(.horizontal, Space.lg)
        .padding(.vertical, Space.xs)
        .hairline(.bottom)
    }

    private var hintBar: some View {
        HStack(spacing: Space.lg) {
            ForEach(Array(hints.enumerated()), id: \.offset) { _, h in
                HStack(spacing: Space.xs) {
                    KeyHint(h.0)
                    KitText(h.1, .small, tone: .tertiary)
                }
            }
            Spacer(minLength: 0)
        }
        .padding(.horizontal, Space.xl)
        .padding(.vertical, Dim.PaletteBox.footPadY)
        .hairline(.top)
    }

    private func handle(_ key: FieldKey, _ list: [PaletteItem]) -> Bool {
        switch key {
        case .cancel:
            dismiss()
            return true
        case .submit, .altSubmit:
            cursor.clamp(count: list.count)
            guard list.indices.contains(cursor.index) else { return true }
            let item = list[cursor.index]
            if key == .altSubmit, let alt = item.alt {
                dismiss()
                alt()
            } else {
                run(item)
            }
            return true
        case .forget:
            cursor.clamp(count: list.count)
            guard list.indices.contains(cursor.index), let forget = list[cursor.index].forget else { return false }
            forget()
            return true
        case .tab, .backTab:
            guard !scopes.isEmpty else { return true }
            scope = PaletteScope.cycle(activeScope, in: scopes, by: key == .tab ? 1 : -1)
            if parsed.scope != nil { query = parsed.rest }
            cursor.reset()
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
            if let b = item.badge { Tag(b) }
            Spacer(minLength: Space.md)
            if let k = item.shortcut { KeyHint(k) }
        }
        .padding(.horizontal, Dim.PaletteBox.itemPadX)
        .frame(height: Size.row)
        .shapeChrome(RoundedRectangle(cornerRadius: Dim.PaletteBox.itemRadius, style: .continuous), fill: on ? theme.palette.selected : RGBA(0, alpha: 0))
        .accessibilityAddTraits(on ? [.isButton, .isSelected] : .isButton)
    }
}
