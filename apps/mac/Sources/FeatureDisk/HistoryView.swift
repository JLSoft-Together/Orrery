import SwiftUI
import OrreryBridge
import OrreryUI

enum HistoryMetrics {
    static let rateColumn: CGFloat = 44
    static let unusedMax = 12
}

public struct HistoryView: View {
    @Bindable var model: HistoryModel
    @State private var recap: RecapModel?
    var usage: () -> UsageSnapshot? = { nil }

    public init(model: HistoryModel, usage: @escaping () -> UsageSnapshot? = { nil }) {
        self.model = model
        self.usage = usage
    }

    public var body: some View {
        let d = model.data
        VStack(spacing: 0) {
            PageHeader(.history, title: L.s("history.title")) {
                Spacer(minLength: 0)
                KitButton(L.s("recap.open"), icon: .history, variant: .secondary, id: "history-recap") {
                    recap = RecapModel(usage: usage(), feed: model.feed, zone: model.timeZone)
                }
            }
            ScrollView(.vertical) {
                if model.isEmpty {
                    EmptyState(.history, title: L.s("history.emptyTitle"), message: L.s("history.emptyBody"))
                        .padding(Space.xxl)
                } else {
                    VStack(alignment: .leading, spacing: Space.x4) {
                        HStack(spacing: Space.x4) {
                            StatBlock("\(d.totalSessions)", label: L.s("history.stat.sessions"))
                            StatBlock(String(format: "%.1f", Double(d.totalMinutes) / 60), label: L.s("history.stat.hours"))
                            StatBlock("\(d.totalCalls)", label: L.s("history.stat.calls"))
                        }
                        HStack(alignment: .top, spacing: Space.x4) {
                            HeatPanel(grid: d.heat)
                            ToolsPanel(tools: d.tools)
                        }
                        if !model.unused.isEmpty { UnusedToolsPanel(items: model.unused) }
                        TimelineChart(data: model.timeline, zone: model.timeZone, open: model.open)
                        SectionLabel(L.s("history.ps.title"))
                        PromptSearchCard(
                            model: model.promptSearch, liveRow: model.liveRow(forSession:), open: model.open, resume: model.resumePrompt, resumeReason: model.promptResumeReason
                        )
                        KitTextField(L.s("history.search"), text: $model.search, icon: .search, id: "history-search")
                        RecentPanel(rows: model.shown, open: model.open, resume: model.resume, state: model.resumeState)
                        if !d.coreHeat || !d.coreTools { InlineNote(L.s("history.gaps")) }
                    }
                    .padding(Space.xxl)
                }
            }
        }
        .elevation(.raised, surface: .surface)
        .overlay {
            if let r = recap { HistoryRecapView(recap: r, dismiss: { recap = nil }) }
        }
        .onAppear { model.appeared() }
        .onDisappear { model.disappeared() }
        .kitID("view", "history")
    }
}

struct HeatPanel: View {
    let grid: HeatGrid

    var body: some View {
        VStack(alignment: .leading, spacing: Space.sm) {
            SectionLabel(L.s("history.heat"))
            heatGrid
            peakLine
        }
    }

    private var peakText: String {
        if let p = grid.peak { return L.f("history.peak", L.s("history.day.\(p.weekday)"), p.hour) }
        return L.s("history.noPeak")
    }

    private var peakLine: some View {
        KitText(peakText, .caption, tone: .tertiary)
    }

    private var heatGrid: some View {
        VStack(alignment: .leading, spacing: Space.sm) {
            ForEach(0..<7, id: \.self) { wd in
                HStack(spacing: Space.xxs) {
                    KitText(L.s("history.day.\(wd)"), .caption, tone: .tertiary).frame(width: Size.statColumn / 2, alignment: .leading)
                    ForEach(0..<24, id: \.self) { h in
                        HeatCell(level: HeatGrid.level(grid.rows[wd][h], max: grid.max), label: "\(L.s("history.day.\(wd)")) \(h): \(grid.rows[wd][h])")
                    }
                }
            }
        }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(L.s("history.heat"))
        .accessibilityValue(peakText)
        .kitID("chart", "history-heat")
    }
}

struct ToolsPanel: View {
    let tools: [ToolStat]

    var body: some View {
        let top = Array(tools.prefix(12))
        let max = Double(top.first?.calls ?? 1)
        VStack(alignment: .leading, spacing: 0) {
            SectionLabel(L.s("history.tools"))
            if top.isEmpty {
                KitText(L.s("history.noTools"), .caption, tone: .tertiary)
            } else {
                ForEach(top) { s in
                    HStack(spacing: Space.sm) {
                        KitText(s.tool, .small).frame(maxWidth: .infinity, alignment: .leading)
                        KitText(String(s.calls), .monoSmall, tone: .secondary).frame(width: Size.statColumn, alignment: .trailing)
                        KitText(String(s.errors), .monoSmall, tone: s.errors > 0 ? .status(.error) : .tertiary).frame(width: Size.statColumn, alignment: .trailing)
                        KitText(s.errorRate.map { "\(Int(($0 * 100).rounded()))%" } ?? "-", .monoSmall, tone: .tertiary).frame(width: HistoryMetrics.rateColumn, alignment: .trailing)
                        SizeBar(fraction: Double(s.calls) / max, tone: .secondary)
                    }
                    .frame(height: Size.row)
                    .accessibilityElement(children: .ignore)
                    .accessibilityLabel(s.tool)
                    .accessibilityValue(HistoryA11y.toolValue(s))
                }
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

struct RecentPanel: View {
    let rows: [HistoryRow]
    let open: (String) -> Void
    let resume: (HistoryRow) -> Void
    let state: (HistoryRow) -> CoreResumeState?

    @ViewBuilder private func resumeControl(_ r: HistoryRow) -> some View {
        if r.live {
            KitButton(L.s("history.open"), variant: .ghost, id: "history-open") { open(r.id) }
                .accessibilityLabel(L.f("history.open.for", r.title))
        } else {
            let st = state(r)
            let reason = HistoryResume.reasonKey(st)
            HStack(spacing: Space.xs) {
                if let reason { KitText(L.s(reason), .caption, tone: .tertiary, lines: 1) }
                KitButton(L.s("history.resume"), variant: .ghost, disabled: reason != nil, id: "history-resume") { resume(r) }
                    .accessibilityLabel(L.f("history.resume.for", r.title))
            }
            .accessibilityElement(children: .contain)
            .help(reason.map { L.s($0) } ?? "")
        }
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            SectionLabel(L.s("history.recent"))
            KitBigList(rows, name: "history", spacing: 0, scrolls: false, maxHeight: 480) { r in
                HStack(spacing: Space.sm) {
                    KitIcon(Icon.status(r.status), tone: .status(r.status))
                    KitText(r.title, .small).frame(maxWidth: .infinity, alignment: .leading)
                    KitText(r.project, .caption, tone: .tertiary).frame(width: Size.sizeBar, alignment: .leading)
                    KitText(r.minutes.map { L.f("history.minutes", $0) } ?? "-", .caption, tone: .tertiary).frame(width: Size.statColumn, alignment: .trailing)
                    resumeControl(r)
                }
                .frame(height: Size.row)
                .accessibilityElement(children: .contain)
                .accessibilityLabel(HistoryA11y.recentLabel(r))
            }
        }
    }
}
