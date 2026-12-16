import Foundation
import OrreryBridge

public enum OrbitLayout: String, Sendable, CaseIterable {
    case grid, list, board
}

public enum OrbitGrouping: String, Sendable, CaseIterable {
    case status, project, agent
}

public struct OrbitFilter: Sendable, Equatable {
    public var bucket: OrbitBucket?
    public var provider: Provider?
    public var machine: String?
    public var project: String?
    public var query: String = ""

    public init(bucket: OrbitBucket? = nil, provider: Provider? = nil, machine: String? = nil, query: String = "", project: String? = nil) {
        self.bucket = bucket
        self.provider = provider
        self.machine = machine
        self.query = query
        self.project = project
    }

    public static func fold(_ s: String) -> String {
        s.folding(options: [.diacriticInsensitive, .caseInsensitive, .widthInsensitive], locale: nil)
    }

    public func matches(_ c: OrbitCard) -> Bool {
        if let bucket, c.bucket != bucket { return false }
        if let provider, c.provider != provider { return false }
        if let machine, c.ref.machine != machine { return false }
        if let project, c.project != project { return false }
        let q = Self.fold(query.trimmingCharacters(in: .whitespaces))
        guard !q.isEmpty else { return true }
        let hay = [c.title, c.project, c.branch ?? "", c.machine, c.model ?? "", c.detail ?? ""].map(Self.fold)
        return q.split(separator: " ").allSatisfy { term in hay.contains { $0.contains(term) } }
    }
}

public struct OrbitSection: Sendable, Equatable, Identifiable {
    public var id: String
    public var title: String
    public var bucket: OrbitBucket?
    public var cards: [OrbitCard]
    public var provider: Provider?
    public var needs: Int { cards.filter(\.needsOwner).count }
}

public struct OrbitCounts: Sendable, Equatable {
    public var total = 0
    public var running = 0
    public var needs = 0
    public var failed = 0
    public var ended = 0
    public var buckets: [OrbitBucket: Int] = [:]
    public var providers: [Provider: Int] = [:]
}

public enum OrbitArrange {
    public static func sorted(_ cards: [OrbitCard], previous: [String: Int]? = nil) -> [OrbitCard] {
        if let previous {
            return cards.sorted { a, b in
                let ia = previous[a.id] ?? Int.max
                let ib = previous[b.id] ?? Int.max
                return ia != ib ? ia < ib : a.id < b.id
            }
        }
        return cards.sorted { a, b in
            if a.pinned != b.pinned { return a.pinned }
            let ea = a.bucket == .ended
            let eb = b.bucket == .ended
            if ea != eb { return eb }
            if a.activity != b.activity { return a.activity > b.activity }
            return a.id < b.id
        }
    }

    public static func sections(_ cards: [OrbitCard], grouping: OrbitGrouping, keepOrder: Bool = false) -> [OrbitSection] {
        switch grouping {
        case .status:
            return OrbitBucket.allCases.compactMap { b in
                let list = cards.filter { $0.bucket == b }
                return list.isEmpty ? nil : OrbitSection(id: "b:\(b.rawValue)", title: b.rawValue, bucket: b, cards: list)
            }
        case .project:
            var order: [String] = []
            var groups: [String: [OrbitCard]] = [:]
            for c in cards {
                let key = "\(c.ref.machine)|\(c.project)"
                if groups[key] == nil { order.append(key) }
                groups[key, default: []].append(c)
            }
            let sections = order.map { key -> OrbitSection in
                let list = groups[key] ?? []
                let first = list.first
                let title = first.map { $0.isLocal ? $0.project : "\($0.machine) / \($0.project)" } ?? key
                return OrbitSection(id: "p:\(key)", title: title, bucket: nil, cards: list)
            }
            if keepOrder { return sections }
            return sections.sorted { a, b in
                if (a.needs > 0) != (b.needs > 0) { return a.needs > 0 }
                let la = a.cards.map(\.activity).max() ?? ""
                let lb = b.cards.map(\.activity).max() ?? ""
                return la != lb ? la > lb : a.title < b.title
            }
        case .agent:
            return agentSections(cards, keepOrder: keepOrder)
        }
    }

    static func agentSections(_ cards: [OrbitCard], keepOrder: Bool) -> [OrbitSection] {
        let byId = Dictionary(cards.map { ($0.id, $0) }, uniquingKeysWith: { a, _ in a })
        let position = Dictionary(cards.enumerated().map { ($0.element.id, $0.offset) }, uniquingKeysWith: { a, _ in a })
        let rows = cards.filter { $0.provider != .shell }.map { c in
            LaneSourceRow(
                id: c.id, status: c.bucket == .ended || c.status == .done ? "stale" : c.status.rawValue, cwd: c.cwd, provider: c.provider.rawValue,
                lastActivityAt: c.activity.isEmpty ? nil : c.activity
            )
        }
        var out = MonitorAttention.lanes(rows, byAgent: true).compactMap { lane -> OrbitSection? in
            var ids = lane.active + lane.ended
            if keepOrder { ids.sort { (position[$0] ?? 0) < (position[$1] ?? 0) } }
            let list = ids.compactMap { byId[$0] }
            guard !list.isEmpty, let p = Provider(rawValue: lane.key) else { return nil }
            return OrbitSection(id: "a:\(lane.key)", title: lane.key, bucket: nil, cards: list, provider: p)
        }
        let shell = cards.filter { $0.provider == .shell }
        if !shell.isEmpty { out.append(OrbitSection(id: "a:shell", title: Provider.shell.rawValue, bucket: nil, cards: shell, provider: .shell)) }
        return out
    }

    public static func counts(_ cards: [OrbitCard]) -> OrbitCounts {
        var c = OrbitCounts()
        for card in cards {
            c.total += 1
            c.buckets[card.bucket, default: 0] += 1
            c.providers[card.provider, default: 0] += 1
            if card.bucket == .running { c.running += 1 }
            if card.bucket == .needs { c.needs += 1 }
            if card.bucket == .ended { c.ended += 1 }
            if card.failed { c.failed += 1 }
        }
        return c
    }
}
