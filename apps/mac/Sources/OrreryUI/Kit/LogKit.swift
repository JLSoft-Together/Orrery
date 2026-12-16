import SwiftUI

public struct LogLine: Identifiable, Equatable, Sendable {
    public let id: Int
    public let text: String
    public let tone: Tone

    public init(id: Int, text: String, tone: Tone = .secondary) {
        self.id = id
        self.text = text
        self.tone = tone
    }
}

public struct LogList: View {
    let lines: [LogLine]
    let follow: Bool

    public init(_ lines: [LogLine], follow: Bool = true) {
        self.lines = lines
        self.follow = follow
    }

    public var body: some View {
        content
            .accessibilityElement(children: .contain)
            .accessibilityLabel(L.s("kit.log.label"))
    }

    @ViewBuilder
    private var content: some View {
        if KitListThreshold.usesTable(count: lines.count) {
            KitTable(lines, name: "log", rowHeight: Size.logRow, anchorBottom: follow) { line, _ in
                logText(line)
            }
        } else {
            ScrollView(.vertical) {
                LazyVStack(alignment: .leading, spacing: 0) {
                    ForEach(lines) { logText($0) }
                }
            }
            .defaultScrollAnchor(follow ? .bottom : .top)
            .scrollIndicators(.automatic)
        }
    }

    private func logText(_ line: LogLine) -> some View {
        KitText(line.text, .monoSmall, tone: line.tone, lines: 1, truncation: .tail)
            .frame(maxWidth: .infinity, minHeight: Size.logRow, alignment: .leading)
            .padding(.horizontal, Space.md)
    }
}

public struct ProgressBar: View {
    @Environment(ThemeStore.self) private var theme
    let fraction: Double
    let tone: Tone

    public init(fraction: Double, tone: Tone = .accent) {
        self.fraction = min(max(fraction, 0), 1)
        self.tone = tone
    }

    public var body: some View {
        let p = theme.palette
        GeometryReader { geo in
            ZStack(alignment: .leading) {
                Capsule().fill(p.line2.color)
                Capsule().fill(tone.rgba(p).color).frame(width: geo.size.width * CGFloat(fraction))
            }
        }
        .frame(height: Size.progressBar)
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(L.s("kit.progress.label"))
        .accessibilityValue(A11yText.percent(fraction))
    }
}
