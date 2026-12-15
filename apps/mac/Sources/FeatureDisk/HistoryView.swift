import SwiftUI
import OrreryBridge
import OrreryUI

public struct HistoryView: View {
    let model: HistoryModel

    public init(model: HistoryModel) {
        self.model = model
    }

    public var body: some View {
        let d = model.data
        VStack(spacing: 0) {
            PageHeader(.history, title: L.s("history.title")) { Spacer(minLength: 0) }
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
                        RecentPanel(rows: d.sessions, open: model.open)
                        InlineNote(L.s("history.gaps"))
                    }
                    .padding(Space.xxl)
                }
            }
        }
        .elevation(.raised, surface: .surface)
    }
}

struct HeatPanel: View {
    let grid: HeatGrid

    var body: some View {
        VStack(alignment: .leading, spacing: Space.sm) {
            SectionLabel(L.s("history.heat"))
            ForEach(0..<7, id: \.self) { wd in
                HStack(spacing: Space.xxs) {
                    KitText(L.s("history.day.\(wd)"), .caption, tone: .tertiary).frame(width: Size.statColumn / 2, alignment: .leading)
                    ForEach(0..<24, id: \.self) { h in
                        HeatCell(level: HeatGrid.level(grid.rows[wd][h], max: grid.max), label: "\(L.s("history.day.\(wd)")) \(h): \(grid.rows[wd][h])")
                    }
                }
            }
            if let p = grid.peak {
                KitText(L.f("history.peak", L.s("history.day.\(p.weekday)"), p.hour), .caption, tone: .tertiary)
            } else {
                KitText(L.s("history.noPeak"), .caption, tone: .tertiary)
            }
        }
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
                        SizeBar(fraction: Double(s.calls) / max, tone: .secondary)
                    }
                    .frame(height: Size.row)
                    .accessibilityElement(children: .combine)
                }
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

struct RecentPanel: View {
    let rows: [HistoryRow]
    let open: (String) -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            SectionLabel(L.s("history.recent"))
            LazyVStack(spacing: 0) {
                ForEach(rows) { r in
                    HStack(spacing: Space.sm) {
                        KitIcon(Icon.status(r.status), tone: .status(r.status))
                        KitText(r.title, .small).frame(maxWidth: .infinity, alignment: .leading)
                        KitText(r.project, .caption, tone: .tertiary).frame(width: Size.sizeBar, alignment: .leading)
                        KitText(r.minutes.map { L.f("history.minutes", $0) } ?? "-", .caption, tone: .tertiary).frame(width: Size.statColumn, alignment: .trailing)
                        KitButton(L.s(r.live ? "history.open" : "history.view"), variant: .ghost) { open(r.id) }
                    }
                    .frame(height: Size.row)
                    .accessibilityElement(children: .contain)
                }
            }
        }
    }
}
