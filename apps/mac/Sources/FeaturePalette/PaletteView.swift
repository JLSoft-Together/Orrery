import SwiftUI
import OrreryUI

public struct PaletteView: View {
    @Environment(ThemeStore.self) private var theme
    @State private var model: PaletteModel
    let placeholder: String

    public init(model: PaletteModel, placeholder: String = L.s("palette.placeholder")) {
        _model = State(initialValue: model)
        self.placeholder = placeholder
    }

    private var hints: [(String, String)] {
        if model.lock != nil { return [("↵", L.s("jump.hint.open")), ("↑↓", L.s("jump.hint.move"))] }
        return [("⇥", L.s("palette.hint.scope"))] + PaletteKind.allCases.compactMap { k in k.prefix.map { (String($0), L.s(k.titleKey)) } }
    }

    private var scopeBinding: Binding<String> {
        Binding(get: { model.scope.rawValue }, set: { model.setTab(PaletteKind(rawValue: $0) ?? .all) })
    }

    public var body: some View {
        ZStack(alignment: .top) {
            theme.palette.scrim.onTapGesture { model.dismiss() }
            PopoverCard(width: Dim.PaletteBox.width, radius: Dim.PaletteBox.radius) {
                HStack(spacing: Space.md) {
                    KitTextField(placeholder, text: $model.query, icon: .search, autoFocus: true, id: model.kitName, size: .regular, appearance: .bare) { model.handle($0) }
                    KeyHint("esc")
                }
                .padding(.horizontal, Space.xxl)
                .frame(height: Dim.PaletteBox.field)
                .hairline(.bottom)
                if model.lock == nil { scopeBar }
                list
                hintBar
            }
            .padding(.top, Dim.PaletteBox.field * 2)
        }
        .onExitCommand { model.dismiss() }
        .kitFocusReturn()
        .kitKeyLayer()
    }

    private var scopeBar: some View {
        HStack {
            ScopeChips(
                options: PaletteKind.tabs.map { ($0.rawValue, "\(L.s($0.titleKey)) \(model.count($0))") },
                selection: scopeBinding, id: "palette-scope"
            )
            Spacer(minLength: 0)
        }
        .padding(.horizontal, Dim.ScopeChip.barPadX)
        .padding(.vertical, Dim.ScopeChip.barPadY)
        .hairline(.bottom)
    }

    @ViewBuilder private var list: some View {
        if model.rows.isEmpty {
            KitText(L.s("palette.empty"), .small, tone: .tertiary)
                .padding(.vertical, Dim.PaletteBox.emptyPadY)
                .frame(maxWidth: .infinity, alignment: .center)
                .kitID("empty", model.kitName)
        } else {
            ScrollViewReader { proxy in
                KitBigList(model.rows, name: model.kitName, maxHeight: Dim.PaletteBox.listMax) { row in
                    PaletteRowView(row: row, on: row.pos == model.selected)
                        .onTapGesture { model.activate(row.pos) }
                        .onHover { if $0 { model.hover(row.pos) } }
                        .kitID("row", "\(model.kitName).\(row.pos)")
                }
                .padding(Space.sm)
                .frame(maxHeight: Dim.PaletteBox.listMax)
                .kitID("list", model.kitName)
                .onChange(of: model.selected) { _, i in
                    if model.rows.indices.contains(i) { proxy.scrollTo(model.rows[i].id) }
                }
            }
        }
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
        .padding(.vertical, Space.sm)
        .hairline(.top)
    }
}

struct PaletteRowView: View {
    @Environment(ThemeStore.self) private var theme
    let row: PaletteRowEntry
    let on: Bool

    var body: some View {
        HStack(spacing: Space.lg) {
            switch row.kind {
            case .more(_, let n):
                KitIcon(.more, size: .md, tone: .tertiary)
                KitText(L.f("palette.more", n), .small, tone: .tertiary)
            case .file(let path):
                KitIcon(.file, size: .md, tone: .secondary)
                KitText((path as NSString).lastPathComponent, .body)
                KitText(path, .small, tone: .tertiary, truncation: .middle)
            case .item:
                if let item = row.item {
                    KitIcon(item.icon, size: .md, tone: item.tone)
                    KitText(item.title, .body)
                    if let s = item.subtitle { KitText(s, .small, tone: .tertiary, truncation: .middle) }
                    if let b = item.badge { Tag(b) }
                    Spacer(minLength: Space.md)
                    if let k = item.shortcut { KeyHint(k) }
                }
            }
            if case .item = row.kind {} else { Spacer(minLength: Space.md) }
        }
        .padding(.horizontal, Space.lg)
        .frame(height: Size.row)
        .background(on ? theme.palette.selected.color : Color.clear, in: KitShape.control)
        .accessibilityAddTraits(on ? [.isButton, .isSelected] : .isButton)
    }
}
