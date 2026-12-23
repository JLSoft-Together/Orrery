import Foundation

public enum LinkRoute: Equatable, Sendable {
    case open
    case focus
    case menu
    case snooze
}

public enum LinkRouter {
    public static let scheme = "agent-monitor"
    static let presets: Set<String> = ["claude", "codex", "shell"]
    static let cwdMax = 1024

    public static func route(_ raw: String) -> LinkRoute? {
        guard let parts = URLComponents(string: raw), parts.scheme?.lowercased() == scheme, let host = parts.host else { return nil }
        let query = Dictionary(parts.queryItems?.compactMap { item in item.value.map { (item.name, $0) } } ?? [], uniquingKeysWith: { first, _ in first })
        switch host {
        case "open": return validOpen(query) ? .open : nil
        case "focus": return (query["k"] ?? "").isEmpty ? nil : .focus
        case "menu": return .menu
        case "snooze": return .snooze
        default: return nil
        }
    }

    private static func validOpen(_ query: [String: String]) -> Bool {
        guard let cwd = query["cwd"], !cwd.isEmpty, cwd.count <= cwdMax, cwd.hasPrefix("/"), !cwd.hasPrefix("//") else { return false }
        if cwd.unicodeScalars.contains(where: { CharacterSet.controlCharacters.contains($0) }) { return false }
        return presets.contains(query["agent"] ?? "claude")
    }
}

public struct LinkQueue: Sendable {
    public static let max = 10
    public private(set) var waiting: [String] = []
    public private(set) var ready = false

    public init() {}

    public mutating func offer(_ raw: String) -> String? {
        if ready { return raw }
        if waiting.count >= Self.max { waiting.removeFirst() }
        waiting.append(raw)
        return nil
    }

    public mutating func handedOver() {
        waiting = []
    }

    public mutating func markReady() -> [String] {
        ready = true
        defer { waiting = [] }
        return waiting
    }
}
