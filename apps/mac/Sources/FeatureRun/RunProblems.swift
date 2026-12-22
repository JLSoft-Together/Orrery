import Foundation

public struct BuildProblem: Equatable, Sendable, Identifiable {
    public var file: String
    public var line: Int
    public var col: Int
    public var message: String
    public var severity: String

    public var id: String { "\(file):\(line):\(col):\(message)" }
    public var isError: Bool { severity != "warning" }
}

public struct RunProblems: Equatable, Sendable {
    public static let maxSlots = 20
    public static let maxPerSlot = 200

    struct Slot: Equatable, Sendable {
        var session: String
        var config: String
        var cwd: String
        var device: String?
        var state: String
        var startedAt: Double
        var items: [BuildProblem]
    }

    private(set) var slots: [Slot] = []

    public init() {}

    public mutating func apply(_ e: RunEvent) {
        switch e {
        case .session(let s):
            if let i = slots.firstIndex(where: { $0.session == s.id }) {
                if s.state == "reloading" && slots[i].state != "reloading" { slots[i].items = [] }
                slots[i].state = s.state
                return
            }
            if let i = slots.firstIndex(where: { $0.cwd == s.cwd && $0.config == s.configId && $0.device == s.deviceId }) {
                if slots[i].startedAt > s.startedAt { return }
                slots.remove(at: i)
            }
            slots.append(Slot(session: s.id, config: s.configId, cwd: s.cwd, device: s.deviceId, state: s.state, startedAt: s.startedAt, items: []))
            if slots.count > Self.maxSlots { slots.removeFirst() }
        case .error(let sid, let err):
            guard let i = slots.firstIndex(where: { $0.session == sid }), !err.file.isEmpty, err.line >= 1, slots[i].items.count < Self.maxPerSlot else { return }
            let path = err.file.hasPrefix("/") ? err.file : (slots[i].cwd as NSString).appendingPathComponent(err.file)
            let p = BuildProblem(file: path, line: err.line, col: err.col, message: err.message, severity: err.severity)
            if !slots[i].items.contains(p) { slots[i].items.append(p) }
        default:
            break
        }
    }

    private static func under(_ path: String, _ root: String) -> Bool {
        let base = root.hasSuffix("/") ? String(root.dropLast()) : root
        return path == base || path.hasPrefix(base + "/")
    }

    public func items(under root: String) -> [BuildProblem] {
        var out: [BuildProblem] = []
        for s in slots where Self.under(s.cwd, root) {
            for p in s.items where !out.contains(p) { out.append(p) }
        }
        return out.sorted { ($0.isError ? 0 : 1) < ($1.isError ? 0 : 1) }
    }

    public mutating func clear(under root: String) {
        for i in slots.indices where Self.under(slots[i].cwd, root) { slots[i].items = [] }
    }
}
