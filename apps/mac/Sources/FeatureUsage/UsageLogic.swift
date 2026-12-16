import Foundation
import OrreryBridge

public enum UsageSeries {
    public static let all = ["input", "output", "cacheWrite", "cacheRead"]

    public static func index(_ key: String) -> Int {
        all.firstIndex(of: key) ?? 0
    }
}

public enum UsageText {
    public static func value(_ v: Double, metric: UsageMetric) -> String {
        metric == .cost ? UsageMoney.text(v) : Format.tokens(Int(v.rounded()))
    }

    public static func day(_ iso: String) -> String {
        iso.count >= 10 ? String(iso.suffix(5)) : iso
    }

    public static func percent(_ change: Double) -> String {
        let n = Int((change * 100).rounded())
        return (n > 0 ? "+" : "") + "\(n)%"
    }
}

public enum UsageSortKey: String, Sendable, CaseIterable {
    case name, tokens, cost, models, days, last
}

public enum UsageProjectSort {
    public static func name(_ id: String) -> String {
        Format.lastPathComponent(id) ?? id
    }

    public static func filter(_ rows: [CoreProjectRow], search: String) -> [CoreProjectRow] {
        let q = search.trimmingCharacters(in: .whitespaces).lowercased()
        guard !q.isEmpty else { return rows }
        return rows.filter { name($0.id).lowercased().contains(q) || $0.id.lowercased().contains(q) }
    }

    public static func sort(_ rows: [CoreProjectRow], key: UsageSortKey, ascending: Bool) -> [CoreProjectRow] {
        let base: (CoreProjectRow, CoreProjectRow) -> Bool = { a, b in
            switch key {
            case .name: name(a.id).localizedCaseInsensitiveCompare(name(b.id)) == .orderedAscending
            case .tokens: a.tokens != b.tokens ? a.tokens < b.tokens : a.id < b.id
            case .cost: a.row.cost != b.row.cost ? a.row.cost < b.row.cost : a.id < b.id
            case .models: a.models != b.models ? a.models < b.models : a.id < b.id
            case .days: a.activeDays != b.activeDays ? a.activeDays < b.activeDays : a.id < b.id
            case .last: a.lastDay != b.lastDay ? a.lastDay < b.lastDay : a.id < b.id
            }
        }
        return rows.sorted { ascending ? base($0, $1) : base($1, $0) }
    }

    public static func defaultAscending(_ key: UsageSortKey) -> Bool {
        key == .name
    }
}
