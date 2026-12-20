import SwiftUI
import AppKit

public struct DiffViewRow: Sendable, Equatable {
    public var line: CodeLine
    public var block: Int?
    public var firstInBlock: Bool
    public var rowID: String

    public init(line: CodeLine, block: Int? = nil, firstInBlock: Bool = false, rowID: String) {
        self.line = line
        self.block = block
        self.firstInBlock = firstInBlock
        self.rowID = rowID
    }
}

public enum DiffViewItem: Sendable, Equatable, Identifiable {
    case row(DiffViewRow)
    case fold(id: String, key: String, count: Int)
    case gap(id: String, hunk: Int)

    public var id: String {
        switch self {
        case .row(let r): r.rowID
        case .fold(let id, _, _): id
        case .gap(let id, _): id
        }
    }
}

public enum DiffViewMetrics {
    public static let actionWidth: CGFloat = Dim.CodeView.row
    public static let foldHeight: CGFloat = Dim.CodeView.row + Space.xs

    public static func scrollTarget(_ items: [DiffViewItem], block: Int) -> String? {
        for case .row(let r) in items where r.block == block && r.firstInBlock { return r.rowID }
        for case .row(let r) in items where r.block == block { return r.rowID }
        return nil
    }

    public static func blockRows(_ items: [DiffViewItem], block: Int) -> [DiffViewRow] {
        items.compactMap { if case .row(let r) = $0, r.block == block { r } else { nil } }
    }

    public static func copyText(_ rows: [DiffViewRow]) -> String {
        rows.map(\.line.text).joined(separator: "\n")
    }
}

public struct DiffView<Below: View, Gap: View>: View {
    @Environment(ThemeStore.self) private var theme
    let items: [DiffViewItem]
    let style: CodeLineStyle
    let current: Int?
    let canRevert: Bool
    let revertBlocked: String?
    let selection: ClosedRange<Int>?
    let onSelect: ((Int, Bool) -> Void)?
    let onExpand: (String) -> Void
    let onRevert: (Int) -> Void
    let onFocus: (Int) -> Void
    let below: (DiffViewRow) -> Below
    let gap: (Int) -> Gap

    public init(
        _ items: [DiffViewItem], style: CodeLineStyle = CodeLineStyle(twoGutters: true), current: Int? = nil, canRevert: Bool = false,
        revertBlocked: String? = nil, selection: ClosedRange<Int>? = nil, onSelect: ((Int, Bool) -> Void)? = nil,
        onExpand: @escaping (String) -> Void = { _ in }, onRevert: @escaping (Int) -> Void = { _ in }, onFocus: @escaping (Int) -> Void = { _ in },
        @ViewBuilder below: @escaping (DiffViewRow) -> Below, @ViewBuilder gap: @escaping (Int) -> Gap
    ) {
        var s = style
        s.actionWidth = DiffViewMetrics.actionWidth
        self.items = items
        self.style = s
        self.current = current
        self.canRevert = canRevert
        self.revertBlocked = revertBlocked
        self.selection = selection
        self.onSelect = onSelect
        self.onExpand = onExpand
        self.onRevert = onRevert
        self.onFocus = onFocus
        self.below = below
        self.gap = gap
    }

    @State private var contentWidth: CGFloat = 0

    public var body: some View {
        GeometryReader { geo in
            ScrollViewReader { proxy in
                ScrollView(style.wrap ? .vertical : [.vertical, .horizontal]) {
                    LazyVStack(alignment: .leading, spacing: 0) {
                        ForEach(items) { item in
                            cell(item)
                                .frame(maxWidth: .infinity, alignment: .leading)
                        }
                    }
                    .padding(.vertical, Space.sm)
                    .frame(width: CodeRowMetrics.rowWidth(viewport: geo.size.width, content: contentWidth, wrap: style.wrap), alignment: .leading)
                }
                .onChange(of: current) { _, block in
                    if let block, let target = DiffViewMetrics.scrollTarget(items, block: block) { proxy.scrollTo(target, anchor: .center) }
                }
                .onChange(of: style.wrap) { contentWidth = 0 }
            }
        }
        .kitID("diff", "inline")
    }

    @ViewBuilder private func cell(_ item: DiffViewItem) -> some View {
        switch item {
        case .row(let r):
            VStack(alignment: .leading, spacing: 0) {
                row(r)
                below(r)
            }
        case .fold(_, let key, let count):
            foldRow(key: key, count: count)
        case .gap(_, let hunk):
            gapRow(hunk)
        }
    }

    private func row(_ r: DiffViewRow) -> some View {
        let p = theme.palette
        let isCurrent = current != nil && r.block == current
        return CodeLineRow(
            line: r.line, style: style, current: nil, selected: selection?.contains(r.line.id) ?? false, onSelect: onSelect,
            natural: { w in if !style.wrap, w > contentWidth { contentWidth = w } }
        )
        .background { if isCurrent { Rectangle().fill(p.accent.with(alpha: 0.07).color) } }
        .overlay(alignment: .leading) {
            if isCurrent { Rectangle().fill(p.accent.color).frame(width: Space.xxs) }
        }
        .overlay(alignment: .topLeading) {
            if canRevert, r.firstInBlock, let block = r.block { revertButton(block) }
        }
        .contentShape(Rectangle())
        .onTapGesture { if let b = r.block { onFocus(b) } }
        .modifier(RowSelection(enabled: r.line.wordMarks.isEmpty))
        .contextMenu { menu(r) }
        .kitID("diff", "row", part: r.rowID)
    }

    private func revertButton(_ block: Int) -> some View {
        let label = revertBlocked ?? L.s("diff.revert")
        let x = CodeRowMetrics.gutterWidth(twoGutters: style.twoGutters) + Space.md / 2
        return Button { onFocus(block); if revertBlocked == nil { onRevert(block) } } label: {
            KitIcon(.discard, size: .xs, tone: revertBlocked == nil ? .secondary : .tertiary)
                .frame(width: DiffViewMetrics.actionWidth, height: Dim.CodeView.row)
                .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .padding(.leading, x)
        .help(label)
        .accessibilityLabel(label)
        .accessibilityAddTraits(.isButton)
        .kitID("diff", "revert", part: "\(block)")
    }

    @ViewBuilder private func menu(_ r: DiffViewRow) -> some View {
        Button(L.s("diff.copy.line")) { Self.copy(r.line.text) }
        if let b = r.block {
            Button(L.s("diff.copy.block")) { Self.copy(DiffViewMetrics.copyText(DiffViewMetrics.blockRows(items, block: b))) }
        }
        Button(L.s("diff.copy.all")) {
            Self.copy(DiffViewMetrics.copyText(items.compactMap { if case .row(let x) = $0 { x } else { nil } }))
        }
    }

    static func copy(_ text: String) {
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setString(text, forType: .string)
    }

    private func foldRow(key: String, count: Int) -> some View {
        let p = theme.palette
        let label = L.f("diff.fold", count)
        return Button { onExpand(key) } label: {
            HStack(spacing: Space.sm) {
                KitText("\u{22EF}", .monoSmall, tone: .tertiary)
                KitText(label, .small, tone: .secondary)
                Spacer(minLength: 0)
            }
            .padding(.horizontal, Space.md)
            .frame(maxWidth: .infinity, minHeight: DiffViewMetrics.foldHeight, alignment: .leading)
            .background(p.hover.color.opacity(0.5))
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityLabel(label)
        .kitID("diff", "fold", part: key)
    }

    private func gapRow(_ hunk: Int) -> some View {
        HStack(spacing: Space.sm) {
            KitText("\u{22EF}", .monoSmall, tone: .tertiary)
            gap(hunk)
            Spacer(minLength: 0)
        }
        .padding(.horizontal, Space.md)
        .frame(maxWidth: .infinity, minHeight: DiffViewMetrics.foldHeight, alignment: .leading)
        .kitID("diff", "gap", part: "\(hunk)")
    }
}

extension DiffView where Gap == EmptyView {
    public init(
        _ items: [DiffViewItem], style: CodeLineStyle = CodeLineStyle(twoGutters: true), current: Int? = nil, canRevert: Bool = false,
        revertBlocked: String? = nil, selection: ClosedRange<Int>? = nil, onSelect: ((Int, Bool) -> Void)? = nil,
        onExpand: @escaping (String) -> Void = { _ in }, onRevert: @escaping (Int) -> Void = { _ in }, onFocus: @escaping (Int) -> Void = { _ in },
        @ViewBuilder below: @escaping (DiffViewRow) -> Below
    ) {
        self.init(
            items, style: style, current: current, canRevert: canRevert, revertBlocked: revertBlocked, selection: selection, onSelect: onSelect,
            onExpand: onExpand, onRevert: onRevert, onFocus: onFocus, below: below
        ) { _ in EmptyView() }
    }
}

struct RowSelection: ViewModifier {
    let enabled: Bool

    @ViewBuilder func body(content: Content) -> some View {
        if enabled { content.textSelection(.enabled) } else { content.textSelection(.disabled) }
    }
}
