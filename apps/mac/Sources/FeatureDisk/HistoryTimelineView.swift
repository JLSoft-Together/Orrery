import SwiftUI
import OrreryBridge
import OrreryUI

enum TimelineText {
    static let titleWidth: CGFloat = 200
    static let tickRow: CGFloat = 16
    static let nowWidth: CGFloat = 2

    static func clock(_ d: Date, zone: TimeZone) -> String {
        let f = DateFormatter()
        f.dateFormat = "HH:mm"
        f.timeZone = zone
        return f.string(from: d)
    }

    static func short(_ seconds: TimeInterval) -> String {
        let min = Int((seconds / 60).rounded())
        if min <= 0 { return seconds > 0 ? L.s("history.dur.lt1") : "-" }
        return min >= 60 ? L.f("history.dur.hm", min / 60, min % 60) : L.f("history.dur.m", min)
    }

    static func summary(_ totals: [LaneState: TimeInterval]) -> String {
        LaneState.allCases.compactMap { s in
            guard let t = totals[s], t > 0 else { return nil }
            return L.f("history.tl.sum.\(s.rawValue)", short(t))
        }
        .joined(separator: ", ")
    }

    static func color(_ s: LaneState, _ p: Palette) -> RGBA {
        switch s {
        case .working: p.working
        case .waiting: p.waiting
        case .idle: p.idle.with(alpha: 0.55)
        }
    }

    static func range(_ s: TimelineSegment, zone: TimeZone) -> String {
        "\(clock(s.from, zone: zone)) - \(s.open ? L.s("history.tl.now") : clock(s.to, zone: zone))"
    }
}

struct TimelineChart: View {
    let data: TimelineData
    let zone: TimeZone
    let open: (String) -> Void
    @State private var showHours = false

    var body: some View {
        VStack(alignment: .leading, spacing: Space.md) {
            HStack(alignment: .firstTextBaseline, spacing: Space.lg) {
                SectionLabel(L.s("history.timeline"))
                if !data.lanes.isEmpty { KitText(TimelineText.summary(data.overall), .caption, tone: .tertiary, lines: 2) }
            }
            if data.lanes.isEmpty {
                KitText(L.s("history.tl.empty"), .caption, tone: .tertiary).frame(maxWidth: .infinity, alignment: .center).padding(.vertical, Space.x3)
            } else {
                ForEach(data.activeRows) { SummaryRow(lane: $0, open: open) }
                let idle = data.idleOnly
                if idle.count > 0 {
                    HStack {
                        KitIcon(Icon.status(.idle), size: .sm, tone: .status(.idle))
                        KitText(L.f(idle.count == 1 ? "history.tl.idleOnlyOne" : "history.tl.idleOnly", idle.count), .caption, tone: .tertiary)
                        Spacer(minLength: Space.md)
                        KitText("\(L.s("history.tl.state.idle")) \(TimelineText.short(idle.idle))", .caption, tone: .tertiary)
                    }
                }
                KitButton(showHours ? L.s("history.tl.hideHours") : L.s("history.tl.showHours"), icon: showHours ? .chevronUp : .timeline, variant: .secondary, id: "history-timeline-hours") { showHours.toggle() }
                    .accessibilityValue(A11yText.fold(showHours) ?? "")
                if showHours, let span = data.span { HoursView(data: data, span: span, zone: zone, open: open) }
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .accessibilityElement(children: .contain)
        .accessibilityLabel(L.s("history.timeline"))
        .accessibilityValue(HistoryA11y.timelineValue(data))
        .kitID("chart", "history-timeline")
    }
}

struct SummaryRow: View {
    @Environment(ThemeStore.self) private var theme
    let lane: TimelineLane
    let open: (String) -> Void

    var body: some View {
        let p = theme.palette
        HStack(alignment: .top, spacing: Space.lg) {
            LaneTitle(lane: lane, open: open).frame(width: TimelineText.titleWidth, alignment: .leading)
            VStack(alignment: .leading, spacing: Space.xs) {
                GeometryReader { geo in
                    HStack(spacing: Space.xxs) {
                        ForEach(LaneState.allCases, id: \.self) { s in
                            let w = geo.size.width * lane.share(s)
                            if w > 0 { RoundedRectangle(cornerRadius: 2).fill(TimelineText.color(s, p).color).frame(width: max(w - Space.xxs, 1)) }
                        }
                    }
                }
                .frame(height: Size.meterHeight + 2)
                .background(p.line2.color, in: Capsule())
                .clipShape(Capsule())
                HStack(spacing: Space.lg) {
                    ForEach(LaneState.allCases, id: \.self) { s in
                        if lane.total(s) > 0 {
                            HStack(spacing: Space.xs) {
                                KitIcon(Icon.status(s.session), size: .xs, tone: .status(s.session))
                                KitText("\(L.s("history.tl.state.\(s.rawValue)")) \(TimelineText.short(lane.total(s)))", .caption, tone: .status(s.session))
                            }
                        }
                    }
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            KitText(L.f("history.tl.doing", Int((lane.share(.working) * 100).rounded())), .caption, tone: .tertiary)
        }
        .accessibilityElement(children: .combine)
        .accessibilityLabel(L.f("history.tl.laneLabel", lane.title, TimelineText.short(lane.total(.working)), TimelineText.short(lane.total(.waiting))))
        .accessibilityAction(named: L.s("history.open")) { if lane.live { open(lane.id) } }
    }
}

struct LaneTitle: View {
    let lane: TimelineLane
    let open: (String) -> Void

    var body: some View {
        HStack(spacing: Space.sm) {
            if let c = lane.current, lane.live { KitIcon(Icon.status(c.session), size: .sm, tone: .status(c.session)) }
            if lane.live {
                Button { open(lane.id) } label: { KitText(lane.title, .smallStrong, lines: 1) }.buttonStyle(.plain)
            } else {
                KitText(lane.title, .smallStrong, tone: .secondary, lines: 1)
            }
        }
    }
}

struct HoursView: View {
    @Environment(ThemeStore.self) private var theme
    @State private var hover: Hover?
    let data: TimelineData
    let span: TimelineSpan
    let zone: TimeZone
    let open: (String) -> Void

    struct Hover: Equatable {
        var lane: String
        var index: Int
    }

    var body: some View {
        VStack(alignment: .leading, spacing: Space.md) {
            GeometryReader { geo in
                ForEach(Array(span.ticks.enumerated()), id: \.offset) { _, t in
                    KitText(TimelineText.clock(t.at, zone: zone), .caption, tone: .tertiary).fixedSize().position(x: min(max(geo.size.width * t.fraction, 16), geo.size.width - 16), y: 8)
                }
            }
            .frame(height: TimelineText.tickRow)
            .accessibilityHidden(true)
            ForEach(data.lanes) { lane in
                VStack(alignment: .leading, spacing: Space.xs) {
                    HStack(spacing: Space.lg) {
                        LaneTitle(lane: lane, open: open)
                        Spacer(minLength: Space.md)
                        KitText(TimelineText.summary(lane.totals.filter { $0.key != .idle }), .caption, tone: .tertiary)
                    }
                    track(lane)
                }
            }
        }
    }

    private func setHover(_ h: Hover, inside: Bool) {
        if inside {
            hover = h
        } else if hover == h {
            hover = nil
        }
    }

    private func track(_ lane: TimelineLane) -> some View {
        let p = theme.palette
        return GeometryReader { geo in
            let w = geo.size.width
            ZStack(alignment: .topLeading) {
                RoundedRectangle(cornerRadius: Radius.tag, style: .continuous).fill(p.canvas.color)
                RoundedRectangle(cornerRadius: Radius.tag, style: .continuous).strokeBorder(p.line.color, lineWidth: Size.seam)
                ForEach(Array(span.ticks.enumerated()), id: \.offset) { _, t in
                    Rectangle().fill(p.line.color).frame(width: Size.seam).offset(x: w * t.fraction)
                }
                ForEach(Array(lane.segments.enumerated()), id: \.offset) { i, s in
                    let left = w * span.fraction(s.from)
                    let width = max(w * (span.fraction(s.to) - span.fraction(s.from)), 3)
                    let on = hover == Hover(lane: lane.id, index: i)
                    RoundedRectangle(cornerRadius: 3, style: .continuous)
                        .fill(TimelineText.color(s.state, p).color)
                        .overlay(RoundedRectangle(cornerRadius: 3, style: .continuous).strokeBorder(on ? p.ink.color.opacity(0.5) : p.surface.color, lineWidth: 1))
                        .frame(width: width, height: Size.row - 8)
                        .offset(x: left, y: 4)
                        .onHover { inside in setHover(Hover(lane: lane.id, index: i), inside: inside) }
                        .accessibilityElement()
                        .accessibilityLabel("\(L.s("history.tl.state.\(s.state.rawValue)")) \(TimelineText.range(s, zone: zone)), \(TimelineText.short(s.length))")
                }
                Rectangle().fill(p.accent.color).frame(width: TimelineText.nowWidth, height: Size.row).offset(x: w * span.fraction(data.now) - TimelineText.nowWidth / 2)
                if let h = hover, h.lane == lane.id, h.index < lane.segments.count {
                    tooltip(lane.segments[h.index], width: w, below: lane.id == data.lanes.first?.id)
                }
            }
        }
        .frame(height: Size.row)
        .accessibilityElement(children: .contain)
        .accessibilityLabel(L.f("history.tl.laneLabel", lane.title, TimelineText.short(lane.total(.working)), TimelineText.short(lane.total(.waiting))))
    }

    private func tooltip(_ s: TimelineSegment, width: CGFloat, below: Bool) -> some View {
        let mid = width * (span.fraction(s.from) + span.fraction(s.to)) / 2
        return VStack(alignment: .leading, spacing: Space.xxs) {
            HStack(spacing: Space.xs) {
                KitIcon(Icon.status(s.state.session), size: .xs, tone: .status(s.state.session))
                KitText(L.s("history.tl.state.\(s.state.rawValue)"), .smallStrong, tone: .status(s.state.session))
                KitText(TimelineText.short(s.length), .monoSmall)
            }
            KitText(TimelineText.range(s, zone: zone), .caption, tone: .secondary)
        }
        .padding(Space.md)
        .fixedSize()
        .elevation(.floating, surface: .raised, radius: Radius.control)
        .allowsHitTesting(false)
        .position(x: min(max(mid, 70), max(width - 70, 70)), y: below ? Size.row + 30 : -22)
        .kitID("tooltip", "history-timeline")
    }
}
