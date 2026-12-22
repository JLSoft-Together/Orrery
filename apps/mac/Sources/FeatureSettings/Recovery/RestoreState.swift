import Foundation
import OrreryBridge

public enum RestoreSupport: Sendable, Equatable {
    case full, partial, none
}

public struct RestoreSection: Sendable, Equatable, Identifiable {
    public static let known = ["appearance", "settings", "workspace", "notes", "names", "devices", "run", "updates", "github"]

    public var id: String
    public var count: Int
    public var missing: [String]

    public var support: RestoreSupport { Self.support(id) }

    public static func support(_ id: String) -> RestoreSupport {
        switch id {
        case "appearance", "settings", "names", "devices", "updates": .full
        case "workspace", "notes", "run": .partial
        default: .none
        }
    }
}

public struct RestorePreview: Sendable, Equatable {
    public var token: String
    public var file: String
    public var app: String
    public var platform: String
    public var createdAt: String
    public var sections: [RestoreSection]
    public var github: [String]

    public init?(_ v: JSONValue) {
        let token = v["token"]?.string ?? ""
        let sections = (v["sections"]?.array ?? []).compactMap { s -> RestoreSection? in
            guard let id = s["id"]?.string, RestoreSection.known.contains(id) else { return nil }
            return RestoreSection(id: id, count: max(0, s["count"]?.int ?? 0), missing: (s["missingPaths"]?.array ?? []).compactMap(\.string))
        }
        guard v["ok"]?.bool == true, !token.isEmpty, !sections.isEmpty else { return nil }
        self.token = token
        self.sections = sections
        file = v["file"]?.string ?? ""
        app = v["app"]?.string ?? ""
        platform = v["platform"]?.string ?? ""
        createdAt = v["createdAt"]?.string ?? ""
        github = Array((v["github"]?.array ?? []).compactMap(\.string).prefix(20))
    }

    public var selectable: [String] { sections.filter { $0.support != .none }.map(\.id) }

    public var when: String {
        createdAt.count >= 16 ? createdAt.prefix(16).replacingOccurrences(of: "T", with: " ") : createdAt
    }
}

public struct RestoreDone: Sendable, Equatable {
    public var sections: [String]
    public var settings = 0
}

public enum RestoreFailure {
    public static func key(_ code: String) -> String? {
        switch code {
        case "cancelled": nil
        case "invalid": "m11.restore.err.invalid"
        case "too-large": "m11.restore.err.tooLarge"
        case "read": "m11.restore.err.read"
        case "expired": "m11.restore.err.expired"
        case "write": "m11.restore.err.write"
        default: "m11.restore.err.failed"
        }
    }
}
