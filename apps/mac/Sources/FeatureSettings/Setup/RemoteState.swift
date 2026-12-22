import Foundation
import OrreryBridge
import OrreryUI

public enum PhoneRole: String, Sendable, CaseIterable, Comparable {
    case view, chat, full

    public static func < (a: PhoneRole, b: PhoneRole) -> Bool { a.level < b.level }

    private var level: Int {
        switch self {
        case .view: 0
        case .chat: 1
        case .full: 2
        }
    }

    public var key: String { "set.remote.role.\(rawValue)" }
}

public struct PhoneProbe: Sendable, Equatable {
    public var status: SessionStatus
    public var key: String
    public var ms: Int?
    public var code: String?

    init(_ status: SessionStatus, _ key: String, ms: Int? = nil, code: String? = nil) {
        self.status = status
        self.key = "m4.remote.check.\(key)"
        self.ms = ms
        self.code = code
    }

    static func lan(_ v: JSONValue?) -> PhoneProbe {
        guard v?["ok"]?.bool == true else { return PhoneProbe(.idle, "notLinked") }
        guard let ms = v?["ms"]?.int else { return PhoneProbe(.error, "noReply") }
        return PhoneProbe(.done, "ok", ms: max(0, ms))
    }

    static func relay(_ v: JSONValue?) -> PhoneProbe {
        switch v?["state"]?.string ?? "off" {
        case "off": return PhoneProbe(.idle, "off")
        case "online":
            guard let ms = v?["ms"]?.int else { return PhoneProbe(.error, "noReply") }
            return PhoneProbe(.done, "ok", ms: max(0, ms))
        case "connecting": return PhoneProbe(.waiting, "connecting")
        default: return PhoneProbe(.error, "error")
        }
    }

    static func push(_ v: JSONValue?) -> PhoneProbe {
        if v?["ok"]?.bool == true { return PhoneProbe(.done, "sent") }
        switch v?["error"]?.string ?? "failed" {
        case "none": return PhoneProbe(.idle, "pushNone")
        case "rate": return PhoneProbe(.waiting, "rate")
        case let other: return PhoneProbe(.error, "error", code: String(SetupText.clean(other).prefix(40)))
        }
    }
}

public enum PhoneCheck: Sendable, Equatable {
    case running, failed
    case done(lan: PhoneProbe, relay: PhoneProbe, push: PhoneProbe)

    init(_ v: JSONValue) {
        guard v.object != nil else {
            self = .failed
            return
        }
        self = .done(lan: .lan(v["lan"]), relay: .relay(v["relay"]), push: .push(v["push"]))
    }
}

public struct AccessBlock: Sendable, Equatable, Identifiable {
    public var key: String
    public var source: String
    public var why: String
    public var count: Int
    public var until: Double?
    public var id: String { key }
}

public struct AccessEntry: Sendable, Equatable, Identifiable {
    public var id: Int
    public var at: Double
    public var ip: String
    public var via: String
    public var country: String?
    public var device: String?
    public var dev: String?
    public var result: String
    public var why: String
    public var n: Int

    public var who: String { device ?? dev ?? ip }

    public var notMe: JSONValue? {
        var o: [String: JSONValue] = [:]
        if let dev { o["device"] = .string(dev) }
        if !ip.isEmpty, ip.utf8.count <= 64 { o["ip"] = .string(ip) }
        guard !o.isEmpty else { return nil }
        o["op"] = .string("not-me")
        return .object(o)
    }

    public var status: SessionStatus {
        switch result {
        case "ok": .done
        case "closed": .idle
        case "fail", "blocked": .error
        case "denied": .waiting
        default: .unknown
        }
    }

    public var resultKey: String {
        ["ok", "closed", "fail", "blocked", "denied"].contains(result) ? "m4.remote.log.result.\(result)" : "m4.remote.log.result.other"
    }
}

public struct GuardState: Sendable, Equatable {
    public static let logMax = 40
    static let whys: Set<String> = [
        "session", "session_end", "pair", "paired", "role", "manual", "held", "install_busy", "install_pair", "code",
        "device", "handshake", "hello", "loopback", "pair_ip", "pairing", "rate", "timeout", "guest",
    ]

    public var blocked: [AccessBlock] = []
    public var trusted: [String] = []
    public var log: [AccessEntry] = []

    public init(_ v: JSONValue?) {
        guard let v else { return }
        let s = v["state"] ?? v
        blocked = (s["blocked"]?.array ?? []).compactMap { b in
            guard let key = b["key"]?.string, !key.isEmpty else { return nil }
            return AccessBlock(key: key, source: b["source"]?.string ?? "", why: b["why"]?.string ?? "", count: b["count"]?.int ?? 0, until: b["until"]?.number)
        }
        trusted = (s["trusted"]?.array ?? []).compactMap(\.string)
        let text: (JSONValue?) -> String? = { $0?.string.flatMap { $0.isEmpty ? nil : $0 } }
        let rows = (s["log"]?.array ?? []).enumerated().compactMap { i, r -> AccessEntry? in
            guard let at = r["at"]?.number else { return nil }
            return AccessEntry(
                id: i, at: at, ip: r["ip"]?.string ?? "", via: r["via"]?.string ?? "", country: text(r["country"]), device: text(r["device"]),
                dev: text(r["dev"]), result: r["result"]?.string ?? "", why: r["why"]?.string ?? "", n: max(1, r["n"]?.int ?? 1)
            )
        }
        log = Array(rows.sorted { $0.at > $1.at }.prefix(Self.logMax))
    }

    public static func whyKey(_ code: String) -> String { whys.contains(code) ? "m4.remote.why.\(code)" : "m4.remote.why.other" }

    public static func viaKey(_ code: String) -> String {
        ["lan", "relay", "manual"].contains(code) ? "m4.remote.via.\(code)" : "m4.remote.via.other"
    }

    public static func age(_ now: Double, _ at: Double) -> (key: String, n: Int) {
        let s = Int(max(0, now - at))
        switch s {
        case ..<60: return ("m4.remote.ago.now", 0)
        case ..<3600: return ("m4.remote.ago.min", s / 60)
        case ..<86_400: return ("m4.remote.ago.hour", s / 3600)
        default: return ("m4.remote.ago.day", s / 86_400)
        }
    }
}

public enum BlockTTL: String, Sendable, CaseIterable {
    case hour, day, week, forever

    public var json: JSONValue {
        switch self {
        case .hour: .number(3600)
        case .day: .number(86_400)
        case .week: .number(604_800)
        case .forever: .null
        }
    }

    public var key: String { "m4.remote.block.ttl.\(rawValue)" }
}
