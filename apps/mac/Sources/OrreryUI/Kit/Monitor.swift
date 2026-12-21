import SwiftUI
import OrreryBridge

public struct StatusDots: View {
    @Environment(ThemeStore.self) private var theme
    let statuses: [SessionStatus]
    let limit: Int

    public init(_ statuses: [SessionStatus], limit: Int = 5) {
        self.statuses = statuses
        self.limit = limit
    }

    public var body: some View {
        let p = theme.palette
        HStack(spacing: Space.xxs) {
            ForEach(Array(statuses.prefix(limit).enumerated()), id: \.offset) { _, s in
                Circle().fill(s.tint(p).color).frame(width: Size.dot - 2, height: Size.dot - 2)
            }
            if statuses.count > limit { KitText("+" + String(statuses.count - limit), .caption, tone: .tertiary) }
        }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(A11yText.statusSummary(statuses))
    }
}

public struct TimelineSpec: Sendable, Equatable {
    public var start: Double
    public var end: Double
    public var status: SessionStatus
    public var open: Bool
    public var marks: [TimelineMark]

    public init(start: Double, end: Double, status: SessionStatus, open: Bool, marks: [TimelineMark] = []) {
        self.start = start
        self.end = end
        self.status = status
        self.open = open
        self.marks = marks
    }
}

public struct TimelineMark: Sendable, Equatable {
    public var at: Double
    public var failed: Bool

    public init(at: Double, failed: Bool) {
        self.at = at
        self.failed = failed
    }
}

public struct TimelineTrack: View {
    @Environment(ThemeStore.self) private var theme
    let spec: TimelineSpec

    public init(_ spec: TimelineSpec) {
        self.spec = spec
    }

    public var body: some View {
        let p = theme.palette
        let tint = spec.status.tint(p)
        Canvas { ctx, size in
            let mid = size.height / 2
            ctx.fill(Path(CGRect(x: 0, y: mid - Size.seam / 2, width: size.width, height: Size.seam)), with: .color(p.line.color))
            let x0 = CGFloat(min(max(spec.start, 0), 1)) * size.width
            let x1 = max(CGFloat(min(max(spec.end, 0), 1)) * size.width, x0 + Size.timelineMin)
            let bar = CGRect(x: x0, y: mid - Size.timelineBar / 2, width: x1 - x0, height: Size.timelineBar)
            ctx.fill(Path(bar), with: .color(tint.with(alpha: spec.open ? 0.55 : 0.32).color))
            for m in spec.marks {
                let x = CGFloat(min(max(m.at, 0), 1)) * size.width
                let tick = CGRect(x: x - Size.seam / 2, y: mid - Size.timelineBar / 2 - Space.xxs, width: Size.seam + 0.5, height: Size.timelineBar + Space.xs)
                ctx.fill(Path(tick), with: .color((m.failed ? p.error : tint).color))
            }
        }
        .frame(height: Size.timelineRow)
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(L.s("kit.timeline.label"))
        .accessibilityValue(A11yText.timeline(spec))
    }
}

public struct StatBlock: View {
    let value: String
    let label: String
    let tone: Tone

    public init(_ value: String, label: String, tone: Tone = .primary) {
        self.value = value
        self.label = label
        self.tone = tone
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: Space.xxs) {
            KitText(value, .title, tone: tone).monospacedDigit()
            KitText(label, .caption, tone: .tertiary)
        }
        .accessibilityElement(children: .combine)
    }
}

public struct KitGrid<Item: Identifiable, Cell: View>: View {
    let items: [Item]
    let minWidth: CGFloat
    let cell: (Item) -> Cell

    public init(_ items: [Item], minWidth: CGFloat, @ViewBuilder cell: @escaping (Item) -> Cell) {
        self.items = items
        self.minWidth = minWidth
        self.cell = cell
    }

    public var body: some View {
        LazyVGrid(columns: [GridItem(.adaptive(minimum: minWidth), spacing: Space.lg, alignment: .top)], alignment: .leading, spacing: Space.lg) {
            ForEach(items) { cell($0) }
        }
    }
}

public struct InlineRenameField: View {
    @Binding var text: String
    let placeholder: String
    let commit: () -> Void
    let cancel: () -> Void

    public init(_ placeholder: String, text: Binding<String>, commit: @escaping () -> Void, cancel: @escaping () -> Void) {
        self.placeholder = placeholder
        self._text = text
        self.commit = commit
        self.cancel = cancel
    }

    public var body: some View {
        KitTextField(placeholder, text: $text, autoFocus: true, appearance: .bare) { key in
            switch key {
            case .submit: commit()
            case .cancel: cancel()
            default: return false
            }
            return true
        }
        .padding(.horizontal, Space.sm)
        .frame(height: Size.control + Space.xs)
        .shapeChrome(KitShape.control, fill: RGBA(0, alpha: 0), focused: true)
    }
}

extension View {
    public func kitContextMenu(_ entries: [MenuEntry]) -> some View {
        contextMenu {
            ForEach(entries) { e in
                if e.separatorBefore { Divider() }
                if let on = e.checked {
                    Toggle(isOn: Binding(get: { on }, set: { _ in e.run() })) { Label(e.title, systemImage: e.icon.rawValue) }
                        .disabled(e.disabled)
                } else {
                    Button(role: e.destructive ? .destructive : nil, action: e.run) { Label(e.title, systemImage: e.icon.rawValue) }
                        .disabled(e.disabled)
                }
            }
        }
    }
}
