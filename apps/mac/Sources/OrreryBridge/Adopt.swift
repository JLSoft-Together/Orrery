import Foundation

public enum AdoptChannel {
    public static let name = "ccm:session-adopt"
    public static let event = "ccm:session-adopt-event"

    public static func list() -> [JSONValue] { [.object(["op": .string("list")])] }
    public static func flows() -> [JSONValue] { [.object(["op": .string("flows")])] }

    public static func start(_ terminalId: String) -> [JSONValue] {
        [.object(["op": .string("start"), "terminalId": .string(terminalId)])]
    }

    public static func confirm(_ s: AdoptStarted) -> [JSONValue] {
        var req: [String: JSONValue] = ["op": .string("confirm"), "terminalId": .string(s.terminalId)]
        if let stamp = s.stamp { req["stamp"] = .string(stamp) }
        return [.object(req)]
    }

    public static func cancel(_ flow: String) -> [JSONValue] {
        [.object(["op": .string("cancel"), "flow": .string(flow)])]
    }

    public static func errorCode(_ v: JSONValue) -> String? {
        if v["ok"]?.bool == true { return nil }
        return v["error"]?.string ?? "other"
    }

    public static func ids(_ v: JSONValue?) -> Set<String> {
        Set((v?.array ?? []).compactMap(\.string))
    }

    public static func reasonKey(_ code: String) -> String {
        switch code {
        case "notFound", "inPane", "noCwd", "self", "unavailable", "newTurn", "session", "timeout", "stuck", "denied": "adopt.r.\(code)"
        case "provider", "noSession": "adopt.r.provider"
        case "pid", "noPid": "adopt.r.pid"
        default: "adopt.r.other"
        }
    }
}

public enum AdoptPlan: String, Sendable, Equatable, CaseIterable {
    case idle, busy, asking, gone

    public var titleKey: String { "adopt.\(rawValue).title" }
    public var bodyKey: String { "adopt.\(rawValue).body" }
    public var confirmKey: String { self == .busy || self == .asking ? "adopt.waitOpen" : "adopt.open" }
}

public struct AdoptError: Error, Sendable, Equatable {
    public var code: String

    public init(_ code: String) { self.code = code }
}

public struct AdoptStarted: Sendable, Equatable {
    public var plan: AdoptPlan
    public var terminalId: String
    public var title: String
    public var stamp: String?
    public var fresh: Bool

    public init(plan: AdoptPlan, terminalId: String, title: String, stamp: String?, fresh: Bool) {
        self.plan = plan
        self.terminalId = terminalId
        self.title = title
        self.stamp = stamp
        self.fresh = fresh
    }

    public static func parse(_ v: JSONValue) -> Result<AdoptStarted, AdoptError> {
        if let code = AdoptChannel.errorCode(v) { return .failure(AdoptError(code)) }
        guard let plan = v["plan"]?.string.flatMap(AdoptPlan.init(rawValue:)), let id = v["terminalId"]?.string, !id.isEmpty else {
            return .failure(AdoptError("other"))
        }
        return .success(AdoptStarted(plan: plan, terminalId: id, title: v["title"]?.string ?? "", stamp: v["stamp"]?.string, fresh: v["fresh"]?.bool == true))
    }
}

public struct AdoptFlow: Sendable, Equatable, Identifiable {
    public var flow: String
    public var terminalId: String
    public var sessionId: String
    public var preset: String
    public var cwd: String
    public var title: String
    public var stage: String
    public var reason: String?
    public var fresh: Bool

    public var id: String { flow }
    public var isLive: Bool { ["waiting", "asking", "stopping"].contains(stage) }
    public var canCancel: Bool { isLive && stage != "stopping" }

    public var bannerKey: String {
        switch stage {
        case "asking": "adopt.banner.asking"
        case "stopping": "adopt.banner.stopping"
        default: "adopt.banner.waiting"
        }
    }

    public static func parse(_ v: JSONValue) -> AdoptFlow? {
        let text = { (key: String) in v[key]?.string ?? "" }
        let flow = text("flow"), stage = text("stage")
        guard !flow.isEmpty, !stage.isEmpty else { return nil }
        return AdoptFlow(
            flow: flow, terminalId: text("terminalId"), sessionId: text("sessionId"), preset: text("preset"), cwd: text("cwd"),
            title: text("title"), stage: stage, reason: v["reason"]?.string, fresh: v["fresh"]?.bool == true
        )
    }
}

public enum AdoptStep: Sendable, Equatable {
    case none
    case external
    case live
    case open(AdoptFlow)
    case canceled(AdoptFlow)
    case failed(AdoptFlow)
}

public struct AdoptState: Sendable, Equatable {
    public private(set) var external: Set<String> = []
    public private(set) var flows: [AdoptFlow] = []
    public private(set) var externalRevision = 0
    private var finished: Set<String> = []

    public init() {}

    public func liveFlow(for terminalId: String) -> AdoptFlow? {
        flows.first { $0.terminalId == terminalId }
    }

    public mutating func apply(_ v: JSONValue) -> AdoptStep {
        switch v["kind"]?.string {
        case "external":
            external = AdoptChannel.ids(v["ids"])
            externalRevision += 1
            return .external
        case "flow":
            guard let flow = AdoptFlow.parse(v) else { return .none }
            return apply(flow)
        default:
            return .none
        }
    }

    public mutating func apply(_ f: AdoptFlow) -> AdoptStep {
        guard !finished.contains(f.flow) else { return .none }
        if f.isLive {
            if let i = flows.firstIndex(where: { $0.flow == f.flow }) { flows[i] = f } else { flows.append(f) }
            return .live
        }
        finished.insert(f.flow)
        flows.removeAll { $0.flow == f.flow }
        switch f.stage {
        case "open":
            external.remove(f.terminalId)
            externalRevision += 1
            return .open(f)
        case "canceled":
            return .canceled(f)
        default:
            return .failed(f)
        }
    }

    public mutating func seedExternal(_ ids: Set<String>, ifRevision revision: Int) -> Bool {
        guard revision == externalRevision, ids != external else { return false }
        external = ids
        return true
    }

    public mutating func seedFlows(_ list: [AdoptFlow]) {
        for f in list where f.isLive && !finished.contains(f.flow) && !flows.contains(where: { $0.flow == f.flow }) {
            flows.append(f)
        }
    }
}
