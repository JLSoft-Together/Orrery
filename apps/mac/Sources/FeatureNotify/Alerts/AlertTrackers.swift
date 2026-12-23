import Foundation
import OrreryBridge

public struct ContextWarnTracker: Sendable {
    private var over: [String: Bool] = [:]
    private var threshold: Int?

    public init() {}

    public mutating func crossed(_ samples: [(id: String, tokens: Int?)], threshold limit: Int) -> [String] {
        let rebase = threshold != limit
        threshold = limit
        guard limit > 0 else {
            over = [:]
            return []
        }
        var next: [String: Bool] = [:]
        var fire: [String] = []
        for s in samples {
            let before = rebase ? nil : over[s.id]
            guard let tokens = s.tokens else {
                next[s.id] = before
                continue
            }
            let now = tokens >= limit
            next[s.id] = now
            if now, before == false { fire.append(s.id) }
        }
        over = next
        return fire
    }
}

public struct BudgetTracker: Sendable {
    public static let key = "ccm.budgetWarned"
    public static let warnPct = 80

    public private(set) var mark: String?

    public init(mark: String? = nil) {
        self.mark = mark
    }

    public static func level(cost: Double, limit: Int) -> Int {
        guard limit > 0, cost.isFinite, cost > 0 else { return 0 }
        let pct = cost / Double(limit) * 100
        return pct >= 100 ? 100 : pct >= Double(warnPct) ? warnPct : 0
    }

    public mutating func crossed(day: String?, cost: Double, limit: Int) -> Int? {
        guard let day, !day.isEmpty, limit > 0 else { return nil }
        let level = Self.level(cost: cost, limit: limit)
        let head = "\(day)|\(limit)|"
        let told = mark.flatMap { $0.hasPrefix(head) ? Int($0.dropFirst(head.count)) : nil } ?? 0
        guard level > told else { return nil }
        mark = head + String(level)
        return level
    }
}

public enum ShellDoneRule {
    public static func pick(_ commands: [HubCommand], seconds: Int) -> HubCommand? {
        commands.last { c in
            c.trusted && c.elapsedMs >= UInt64(max(seconds, 0)) * 1000 && !c.command.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
        }
    }
}

public enum AlertLink: Equatable, Sendable {
    case tab(String)
    case session(String)
    case usage
    case disk

    private static let scheme = "orrery-alert:"

    public var text: String {
        switch self {
        case .tab(let id): "\(Self.scheme)tab:\(id)"
        case .session(let id): "\(Self.scheme)session:\(id)"
        case .usage: "\(Self.scheme)usage"
        case .disk: "\(Self.scheme)disk"
        }
    }

    public init?(_ text: String) {
        guard text.hasPrefix(Self.scheme) else { return nil }
        let rest = text.dropFirst(Self.scheme.count)
        if rest == "usage" {
            self = .usage
        } else if rest == "disk" {
            self = .disk
        } else if rest.hasPrefix("tab:"), rest.count > 4 {
            self = .tab(String(rest.dropFirst(4)))
        } else if rest.hasPrefix("session:"), rest.count > 8 {
            self = .session(String(rest.dropFirst(8)))
        } else {
            return nil
        }
    }
}

@MainActor
public final class AlertDesk {
    public var post: ((CoreNotice) -> Void)?
    public var appActive: () -> Bool = { false }
    public var shellTitle: ((HubCommand) async -> String?)?
    public var context = ContextWarnTracker()
    public var budget = BudgetTracker()

    public init() {}
}
