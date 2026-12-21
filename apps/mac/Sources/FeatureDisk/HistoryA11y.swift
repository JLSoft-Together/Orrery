import Foundation
import OrreryBridge
import OrreryUI

public enum HistoryA11y {
    public static func recentLabel(_ r: HistoryRow) -> String {
        A11yText.joined(
            L.s(r.status.labelKey), r.title, r.project,
            r.minutes.map { L.f("history.minutes", $0) }
        )
    }

    public static func toolValue(_ s: ToolStat) -> String {
        L.f("history.tools.row", s.calls, s.errors)
    }

    public static func hitLabel(_ h: PromptHit, title: String) -> String {
        A11yText.joined(
            title, h.cwd, h.gitBranch,
            Format.age(h.lastAt), L.f("history.ps.matches", h.matches)
        )
    }

    public static func timelineValue(_ data: TimelineData) -> String {
        data.lanes.isEmpty ? L.s("history.tl.empty") : TimelineText.summary(data.overall)
    }
}
