import Foundation

public struct UsageBucket: Sendable, Codable, Equatable {
    public var key: String
    public var day: String
    public var model: String
    public var project: String
    public var messages: Int
    public var input: Int
    public var output: Int
    public var cacheWrite5m: Int
    public var cacheWrite1h: Int
    public var cacheRead: Int
    public var fast: Bool?

    public init(
        key: String, day: String, model: String, project: String, messages: Int, input: Int, output: Int,
        cacheWrite5m: Int = 0, cacheWrite1h: Int = 0, cacheRead: Int = 0, fast: Bool? = nil
    ) {
        self.fast = fast
        self.key = key
        self.day = day
        self.model = model
        self.project = project
        self.messages = messages
        self.input = input
        self.output = output
        self.cacheWrite5m = cacheWrite5m
        self.cacheWrite1h = cacheWrite1h
        self.cacheRead = cacheRead
    }

    public var cacheWrite: Int { cacheWrite5m + cacheWrite1h }
    public var tokens: Int { input + output + cacheWrite + cacheRead }
}

public enum UsageScanState: String, Sendable, Codable {
    case idle, scanning, ready, unknown

    public init(from decoder: any Decoder) throws {
        let raw = try decoder.singleValueContainer().decode(String.self)
        self = UsageScanState(rawValue: raw) ?? .unknown
    }
}

public struct UsageScan: Sendable, Codable, Equatable {
    public var state: UsageScanState
    public var filesDone: Int
    public var filesTotal: Int

    public init(state: UsageScanState, filesDone: Int = 0, filesTotal: Int = 0) {
        self.state = state
        self.filesDone = filesDone
        self.filesTotal = filesTotal
    }
}

public struct UsageSnapshot: Sendable, Codable, Equatable {
    public var buckets: [UsageBucket]
    public var scan: UsageScan?
    public var roots: [String: String]?

    public init(buckets: [UsageBucket], scan: UsageScan? = nil, roots: [String: String]? = nil) {
        self.buckets = buckets
        self.scan = scan
        self.roots = roots
    }

    enum Keys: String, CodingKey { case buckets, scan, roots }

    public init(from decoder: any Decoder) throws {
        let c = try decoder.container(keyedBy: Keys.self)
        buckets = (try? c.decodeIfPresent(LossyArray<UsageBucket>.self, forKey: .buckets))?.items ?? []
        scan = try? c.decodeIfPresent(UsageScan.self, forKey: .scan)
        roots = try? c.decodeIfPresent([String: String].self, forKey: .roots)
    }

    public mutating func merge(_ updates: [UsageBucket]) {
        var index = Dictionary(buckets.enumerated().map { ($0.element.key, $0.offset) }, uniquingKeysWith: { a, _ in a })
        for b in updates {
            if let i = index[b.key] {
                buckets[i] = b
            } else {
                index[b.key] = buckets.count
                buckets.append(b)
            }
        }
    }

    public static func projectKey(_ path: String) -> String {
        String(path.map { $0.isASCII && ($0.isLetter || $0.isNumber) ? $0 : "-" })
    }
}
