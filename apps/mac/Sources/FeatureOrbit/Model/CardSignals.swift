import Foundation
import OrreryBridge

public struct SensitiveHit: Sendable, Equatable, Identifiable {
    public var id: String
    public var at: String
    public var rule: String
    public var tool: String?
    public var path: String?
    public var file: String?
    public var project: String?

    public var ignoreKey: String { "\(project ?? "")|\(rule)" }

    public var canOpen: Bool {
        guard let file, let project, !project.isEmpty else { return false }
        return file.hasPrefix(project.hasSuffix("/") ? project : project + "/")
    }
}

public struct CardSignals: Sendable, Equatable {
    public static let maxHits = 10

    public var quiet: TimeInterval?
    public var cache: CacheSignal?
    public var loop: ErrorLoop?
    public var conflictNames: [String] = []
    public var compactingSince: String?
    public var compactAuto = false
    public var deniedCount = 0
    public var deniedTools: [String] = []
    public var sensitive: [SensitiveHit] = []
    public var sensitiveTotal = 0

    public var isEmpty: Bool {
        quiet == nil && cache == nil && loop == nil && conflictNames.isEmpty && compactingSince == nil && deniedCount == 0 && sensitiveTotal == 0
    }
}

public enum CardSignalsBuilder {
    public static func build(
        _ t: TerminalSession, state: MonitorState, now: Date, stuckMinutes: Int, ignored: Set<String> = []
    ) -> CardSignals {
        guard !t.isEnded else { return CardSignals() }
        let main = state.agents(of: t.id).first { $0.role == .main }
        let events = state.activity(of: t.id)
        let clashes = ClashFinder.find(session: t.id, state: state, ignored: [])
        var names: [String] = []
        for n in clashes.flatMap(\.others) where !names.contains(n) { names.append(n) }
        let hits = events.filter { $0.kind == "sensitive" }.compactMap(hit).filter { !ignored.contains($0.ignoreKey) }
        return CardSignals(
            quiet: MonitorAttention.quiet(t, now: now, thresholdMinutes: stuckMinutes),
            cache: MonitorAttention.cache(agent: main, terminal: t, now: now),
            loop: MonitorAttention.loop(events, now: now),
            conflictNames: names,
            compactingSince: t.compactingSince,
            compactAuto: t.compactTrigger == "auto",
            deniedCount: t.deniedCount ?? 0,
            deniedTools: t.deniedTools ?? [],
            sensitive: Array(hits.sorted { ($0.at, $0.id) > ($1.at, $1.id) }.prefix(CardSignals.maxHits)),
            sensitiveTotal: hits.count
        )
    }

    static func hit(_ e: ActivityEvent) -> SensitiveHit? {
        guard let rule = e.data?.rule, !rule.isEmpty else { return nil }
        return SensitiveHit(id: e.id, at: e.at, rule: rule, tool: e.data?.tool, path: e.data?.path, file: e.data?.file, project: e.data?.project)
    }
}

public enum SensitiveRuleText {
    public static let customPrefix = "custom:"
    public static let builtin: Set<String> = [
        "outside-project", "git-force-push", "git-reset-hard", "git-clean", "rm-rf", "del-s", "remove-item-recurse", "adb-uninstall", "drop-table",
    ]

    public static func key(_ rule: String) -> String? { builtin.contains(rule) ? "sensitive.rule.\(rule)" : nil }

    public static func custom(_ rule: String) -> String {
        rule.hasPrefix(customPrefix) ? String(rule.dropFirst(customPrefix.count)) : rule
    }
}
