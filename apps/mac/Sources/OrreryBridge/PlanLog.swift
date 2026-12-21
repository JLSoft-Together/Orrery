import Foundation

public struct PlanTurn: Sendable, Equatable, Identifiable {
    public var id: String
    public var at: Double?
    public var nextPromptAt: Double?
    public var plan: PlanCardModel?
    public var files: ChangedFilesModel?
}

public struct PlanLog: Sendable, Equatable {
    public enum Kind: Sendable, Equatable {
        case plan(PlanCardDTO)
        case files([ChangedFileDTO])
        case prompt
    }

    public struct Entry: Sendable, Equatable {
        public var rev: Int
        public var at: Double?
        public var kind: Kind
    }

    public enum PollResult: Sendable, Equatable { case applied, reset }

    public private(set) var gen: String?
    public private(set) var entries: [String: Entry] = [:]

    public init() {}

    public var isWatching: Bool { gen != nil }

    public static func parse(_ v: JSONValue) -> (id: String, entry: Entry)? {
        guard let id = v["id"]?.string, !id.isEmpty, let k = v["k"]?.string else { return nil }
        let rev = v["rev"]?.int ?? 0
        let at = v["at"]?.number.map { $0 / 1000 }
        switch k {
        case "me": return (id, Entry(rev: rev, at: at, kind: .prompt))
        case "plan": return (id, Entry(rev: rev, at: at, kind: .plan(plan(v))))
        case "files": return (id, Entry(rev: rev, at: at, kind: .files(files(v))))
        default: return nil
        }
    }

    static func plan(_ v: JSONValue) -> PlanCardDTO {
        var steps: [PlanStepDTO] = []
        if case .array(let list)? = v["items"] {
            for item in list {
                guard let text = item["text"]?.string else { continue }
                steps.append(PlanStepDTO(text: text, status: item["status"]?.string ?? "pending"))
            }
        }
        return PlanCardDTO(
            items: steps, done: UInt32(clamping: max(v["done"]?.int ?? 0, 0)), total: UInt32(clamping: max(v["total"]?.int ?? 0, 0)),
            source: v["source"]?.string ?? "desktop", recap: v["recap"]?.string,
            subagentsRunning: UInt32(clamping: max(v["subagents_running"]?.int ?? 0, 0))
        )
    }

    static func files(_ v: JSONValue) -> [ChangedFileDTO] {
        guard case .array(let list)? = v["files"] else { return [] }
        return list.compactMap { f in
            guard let path = f["path"]?.string, !path.isEmpty else { return nil }
            return ChangedFileDTO(path: path, status: "M", added: UInt32(clamping: max(f["add"]?.int ?? 0, 0)), removed: UInt32(clamping: max(f["del"]?.int ?? 0, 0)))
        }
    }

    private mutating func upsert(_ items: JSONValue?) {
        guard case .array(let list)? = items else { return }
        for raw in list {
            guard let (id, entry) = Self.parse(raw) else { continue }
            if let prev = entries[id], entry.rev < prev.rev { continue }
            entries[id] = entry
        }
    }

    public mutating func apply(page v: JSONValue) -> Bool {
        guard v["ok"] == JSONValue.bool(true), let g = v["gen"]?.string else { return false }
        if gen != g {
            entries = [:]
            gen = g
        }
        upsert(v["items"])
        return true
    }

    public mutating func apply(poll v: JSONValue) -> PollResult {
        guard v["ok"] == JSONValue.bool(true), v["reset"] != JSONValue.bool(true), let g = v["gen"]?.string, g == gen else {
            gen = nil
            return .reset
        }
        upsert(v["items"])
        return .applied
    }

    public func turns(stale: Bool = false) -> [PlanTurn] {
        var byKey: [String: (at: Double?, plan: PlanCardDTO?, files: [ChangedFileDTO])] = [:]
        var prompts: [Double] = []
        for (id, e) in entries {
            let key = id.firstIndex(of: ":").map { String(id[id.index(after: $0)...]) } ?? id
            var cur = byKey[key] ?? (nil, nil, [])
            switch e.kind {
            case .prompt:
                if let at = e.at { prompts.append(at) }
                continue
            case .plan(let dto):
                cur.plan = dto
                cur.at = min(cur.at ?? .infinity, e.at ?? .infinity)
            case .files(let list):
                cur.files = list
                cur.at = min(cur.at ?? .infinity, e.at ?? .infinity)
            }
            byKey[key] = cur
        }
        prompts.sort()
        let keys = byKey.keys.sorted { (Int($0) ?? 0, $0) < (Int($1) ?? 0, $1) }
        let lastPlanKey = keys.last { byKey[$0]?.plan?.items.isEmpty == false }
        return keys.compactMap { key in
            guard var cur = byKey[key] else { return nil }
            if key != lastPlanKey { cur.plan?.subagentsRunning = 0 }
            let at = cur.at.flatMap { $0.isFinite ? $0 : nil }
            let plan = cur.plan.flatMap { PlanCardModel.from($0, id: key, stale: stale) }
            let files = ChangedFilesModel.from(cur.files, id: key)
            guard plan != nil || files != nil else { return nil }
            return PlanTurn(id: key, at: at, nextPromptAt: at.flatMap { a in prompts.first { $0 > a } }, plan: plan, files: files)
        }
    }

    public func progress(stale: Bool) -> PlanProgress? {
        turns(stale: stale).last { $0.plan != nil }?.plan?.progress
    }
}
