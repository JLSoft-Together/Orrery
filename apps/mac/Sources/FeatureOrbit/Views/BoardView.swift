import SwiftUI
import OrreryBridge
import OrreryUI

struct BoardView: View {
    @Bindable var model: OrbitModel
    let actions: OrbitActions

    var body: some View {
        HStack(alignment: .top, spacing: Space.lg) {
            ForEach(model.board) { column in
                if column.strip {
                    strip(column)
                } else {
                    BoardColumnView(column: column, model: model, actions: actions)
                        .frame(minWidth: Size.boardColumn, maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
                }
            }
        }
        .padding(.horizontal, Space.xxl)
        .padding(.bottom, Space.xl)
        .onHover { model.holding = $0 }
    }

    private func strip(_ column: BoardColumn) -> some View {
        Button { model.toggleStrip(column.kind) } label: {
            VerticalLabel(L.s("board.column.\(column.kind.rawValue)"), count: 0, tone: .tertiary)
                .frame(width: Size.boardStrip)
                .frame(maxHeight: .infinity)
                .contentShape(KitShape.card)
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
        .kitSurface(.sunken)
        .clipShape(KitShape.card)
        .help(L.s("board.strip.expand"))
        .accessibilityLabel(L.f("board.strip.a11y", L.s("board.column.\(column.kind.rawValue)")))
    }
}

struct BoardColumnView: View {
    let column: BoardColumn
    @Bindable var model: OrbitModel
    let actions: OrbitActions

    var body: some View {
        let needs = column.kind == .needs && !column.cards.isEmpty
        let timeline = column.kind == .done
        let live = timeline ? column.cards.filter { $0.bucket != .ended } : column.cards
        let done = timeline ? DoneTimeline.rows(column.cards, now: model.today()) : []
        VStack(alignment: .leading, spacing: Space.md) {
            HStack(spacing: Space.sm) {
                StatusIcon(column.kind.status, size: .sm)
                KitText(L.s("board.column.\(column.kind.rawValue)"), .smallStrong, tone: needs ? .status(.waiting) : .secondary)
                KitText(String(live.count + done.count), .small, tone: .tertiary).monospacedDigit()
                Spacer(minLength: 0)
                if column.cards.isEmpty {
                    IconButton(.sidebarHide, label: L.s("board.strip.collapse"), size: .sm) { model.toggleStrip(column.kind) }
                }
            }
            .accessibilityElement(children: .combine)
            .accessibilityAddTraits(.isHeader)
            if column.cards.isEmpty {
                KitText(L.s("board.column.empty"), .small, tone: .tertiary)
                Spacer(minLength: 0)
            } else {
                ScrollView(.vertical) {
                    LazyVStack(alignment: .leading, spacing: Space.md) {
                        ForEach(live) { card in
                            OrbitCardView(card: card, selected: model.selected == card.ref, renaming: model.renaming == card.ref, model: model, actions: actions)
                        }
                        if !done.isEmpty {
                            if !live.isEmpty { Hairline() }
                            BoardDoneView(rows: done, model: model, actions: actions)
                        }
                    }
                }
                .scrollIndicators(.automatic)
            }
        }
        .padding(Space.md)
        .shapeChromeColumn(needs: needs)
    }
}

private extension View {
    func shapeChromeColumn(needs: Bool) -> some View {
        modifier(BoardColumnChrome(needs: needs))
    }
}

private struct BoardColumnChrome: ViewModifier {
    @Environment(ThemeStore.self) private var theme

    let needs: Bool

    func body(content: Content) -> some View {
        let p = theme.palette
        content.shapeChrome(KitShape.card, fill: needs ? p.raised : p.sunken, stroke: needs ? SessionStatus.waiting.tint(p) : p.line)
    }
}
