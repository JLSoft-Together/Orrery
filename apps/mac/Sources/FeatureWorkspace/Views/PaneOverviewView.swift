import SwiftUI
import OrreryBridge
import OrreryUI

public struct PaneOverviewView: View {
    @Environment(ThemeStore.self) private var theme
    @Binding var overview: PaneOverview
    @State private var query = ""
    @State private var columns = 1
    let commit: (String) -> Void
    let dismiss: () -> Void

    public init(overview: Binding<PaneOverview>, commit: @escaping (String) -> Void, dismiss: @escaping () -> Void) {
        self._overview = overview
        self.commit = commit
        self.dismiss = dismiss
    }

    public var body: some View {
        let shown = overview.visible
        let selected = overview.selectedId
        ZStack {
            theme.palette.scrim.onTapGesture(perform: dismiss)
            VStack(alignment: .leading, spacing: 0) {
                HStack(spacing: Space.md) {
                    KitTextField(L.s("ws.overview.placeholder"), text: $query, icon: .search, autoFocus: true, appearance: .bare) { key in handle(key) }
                    KeyHint("esc")
                }
                .padding(.horizontal, Space.xxl)
                .frame(height: Size.field)
                .hairline(.bottom)
                if shown.isEmpty {
                    KitText(L.s("ws.overview.none"), .small, tone: .tertiary).padding(Space.x3)
                } else {
                    ScrollViewReader { proxy in
                        ScrollView {
                            KitGrid(shown, minWidth: Size.overviewCard) { item in
                                OverviewCard(item: item, selected: item.id == selected)
                                    .onTapGesture { commit(item.id) }
                            }
                            .padding(Space.xl)
                            .background(columnProbe)
                        }
                        .onChange(of: selected) { _, id in
                            if let id { proxy.scrollTo(id) }
                        }
                    }
                }
            }
            .frame(maxWidth: Size.overview)
            .elevation(.floating, surface: .raised, radius: Radius.dialog)
            .padding(Space.x3)
            .accessibilityElement(children: .contain)
            .accessibilityAddTraits(.isModal)
        }
        .onChange(of: query) { _, q in overview.setQuery(q) }
        .onExitCommand(perform: dismiss)
    }

    private var columnProbe: some View {
        GeometryReader { geo in
            Color.clear.onChange(of: geo.size.width, initial: true) { _, w in
                columns = Self.columns(width: w, minWidth: Size.overviewCard, gap: Space.lg)
            }
        }
    }

    static func columns(width: CGFloat, minWidth: CGFloat, gap: CGFloat) -> Int {
        max(Int((width + gap) / (minWidth + gap)), 1)
    }

    private func handle(_ key: FieldKey) -> Bool {
        switch key {
        case .cancel:
            dismiss()
        case .submit:
            if let id = overview.selectedId { commit(id) }
        case .down:
            overview.move(dx: 0, dy: 1, columns: columns)
        case .up:
            overview.move(dx: 0, dy: -1, columns: columns)
        case .pageDown:
            overview.next()
        case .pageUp:
            overview.previous()
        case .left, .right:
            guard overview.query.isEmpty else { return false }
            overview.move(dx: key == .right ? 1 : -1, dy: 0, columns: columns)
        case .tab:
            overview.next()
        case .backTab:
            overview.previous()
        case .altSubmit, .forget:
            return false
        }
        return true
    }
}

struct OverviewCard: View {
    let item: OverviewItem
    let selected: Bool

    var body: some View {
        Card(selected: selected, spacing: Space.sm) {
            HStack(spacing: Space.md) {
                KitIcon(item.icon, size: .md, tone: .secondary)
                KitText(item.title, .bodyStrong, truncation: .middle)
                Spacer(minLength: Space.md)
                if let status = item.status { StatusBadge(status) }
            }
            if let sub = item.subtitle { KitText(sub, .small, tone: .tertiary, truncation: .middle) }
            if let desc = item.description {
                KitText(desc, .small, tone: .secondary, lines: 3)
            } else if !item.tail.isEmpty {
                VStack(alignment: .leading, spacing: 0) {
                    ForEach(Array(item.tail.enumerated()), id: \.offset) { _, line in
                        KitText(line, .monoSmall, tone: .secondary, truncation: .tail)
                    }
                }
            }
        }
        .id(item.id)
        .contentShape(Rectangle())
        .accessibilityAddTraits(selected ? [.isButton, .isSelected] : .isButton)
    }
}
