import SwiftUI
import OrreryBridge
import OrreryUI

public enum UsageMetrics {
    public static let searchWidth: CGFloat = 200
    public static let xLabelWidth: CGFloat = 44
    public static let tooltipWidth: CGFloat = 180
}

public enum UsageA11y {
    static func pair(_ column: UsageSortKey, _ value: String) -> String {
        "\(L.s("usage.col.\(column.rawValue)")): \(value)"
    }

    public static func projectValue(_ r: CoreProjectRow) -> String {
        let cost = r.unpriced > 0 && r.row.cost == 0 ? L.s("usage.noPrice") : UsageMoney.text(r.row.cost)
        return A11yText.joined(
            pair(.tokens, Format.tokens(r.tokens)), pair(.cost, cost), pair(.models, String(r.models)),
            pair(.days, String(r.activeDays)), pair(.last, UsageText.day(r.lastDay))
        )
    }

    public static func modelValue(value: String, unpriced: Bool) -> String {
        A11yText.joined(value, unpriced ? L.s("usage.noPrice") : nil)
    }

    public static func sortValue(active: Bool, ascending: Bool) -> String {
        guard active else { return "" }
        return L.s(ascending ? "usage.sort.asc" : "usage.sort.desc")
    }
}
