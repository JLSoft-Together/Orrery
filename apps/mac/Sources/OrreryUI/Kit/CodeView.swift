import SwiftUI

struct CodePlainNotice: View {
    var body: some View {
        HStack(spacing: Space.md) {
            KitIcon(.info, size: .sm, tone: .secondary)
            KitText(L.s("files.plain"), .small, tone: .secondary, lines: 2)
            Spacer(minLength: 0)
        }
        .padding(.horizontal, Space.lg)
        .padding(.vertical, Space.sm)
        .hairline(.bottom)
    }
}

public struct CodeView: View {
    let lines: [CodeLine]
    let style: CodeLineStyle
    let current: Int?
    let currentMark: Range<Int>?
    let minimap: Bool
    var preset: [MinimapModel.Band]?
    @Environment(\.codeMinimap) private var allowsMinimap
    var hideWhenShort = true

    @State private var top: Int?
    @State private var height: CGFloat = 0
    @State private var bands: [MinimapModel.Band] = []

    public init(_ lines: [CodeLine], style: CodeLineStyle = CodeLineStyle(), current: Int? = nil, currentMark: Range<Int>? = nil, minimap: Bool = true) {
        self.lines = lines
        self.style = style
        self.current = current
        self.currentMark = currentMark
        self.minimap = minimap
    }

    var shownBands: [MinimapModel.Band] { preset ?? bands }

    public var limited: Bool { style.syntax?.isLimited ?? false }

    public var body: some View {
        VStack(spacing: 0) {
            if limited { CodePlainNotice() }
            HStack(spacing: 0) {
                CodeLines(lines, style: style, current: current, currentMark: currentMark, top: $top) { _ in EmptyView() }
                    .onGeometryChange(for: CGFloat.self) { $0.size.height } action: { height = $0 }
                if minimap, allowsMinimap, !shownBands.isEmpty, !(hideWhenShort && MinimapModel.fits(count: lines.count, rowHeight: Dim.CodeView.row, viewportHeight: height)) {
                    Minimap(bands: shownBands, count: lines.count, visible: MinimapModel.visible(top: top ?? 0, viewportHeight: height, rowHeight: Dim.CodeView.row, count: lines.count)) { top = $0 }
                        .hairline(.leading)
                }
            }
        }
        .task(id: lines.count) {
            guard minimap, preset == nil else { return }
            let rows = lines.map { MinimapRow(length: $0.text.utf16.count, tone: $0.tone) }
            bands = await Task.detached(priority: .utility) { MinimapModel.bands(rows) }.value
        }
    }
}

extension EnvironmentValues {
    @Entry public var codeMinimap: Bool = true
}
