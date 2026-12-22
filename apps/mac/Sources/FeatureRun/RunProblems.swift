import Foundation
import OrreryBridge

public struct BuildProblem: Equatable, Sendable, Identifiable {
    public var file: String
    public var line: Int
    public var col: Int
    public var message: String
    public var severity: String

    public var id: String { "\(file):\(line):\(col):\(message)" }
    public var isError: Bool { severity != "warning" }

    func samePlace(_ other: BuildProblem) -> Bool { file == other.file && line == other.line && col == other.col }
}

public struct ProblemScanInput: Sendable, Equatable {
    public var lines: [String]
    public var cwd: String
    public var merge: Bool
    public var generation: Int
}

public struct RunProblems: Equatable, Sendable {
    public static let maxSlots = 20
    public static let maxPerSlot = 200
    public static let maxLines = 5000
    public static let maxLineLength = 2000

    struct Slot: Equatable, Sendable {
        var session: String
        var config: String
        var cwd: String
        var device: String?
        var state: String
        var startedAt: Double
        var scans: Bool
        var ended: Bool
        var drained = false
        var generation = 0
        var parsed: [BuildProblem] = []
        var scanned: [BuildProblem] = []
        var lines: [String] = []

        mutating func reset() {
            parsed = []
            scanned = []
            lines = []
            generation += 1
        }
    }

    private(set) var slots: [Slot] = []
    private(set) var terminal: [BuildProblem] = []

    public init() {}

    private func index(_ session: String) -> Int? { slots.firstIndex { $0.session == session } }

    @discardableResult
    public mutating func apply(_ e: RunEvent) -> String? {
        switch e {
        case .session(let s):
            if let i = index(s.id) {
                if s.state == "reloading" && slots[i].state != "reloading" {
                    slots[i].reset()
                    slots[i].state = s.state
                    return nil
                }
                let ending = s.endedAt != nil && !slots[i].ended
                slots[i].state = s.state
                slots[i].ended = s.endedAt != nil
                return ending && slots[i].scans && !slots[i].lines.isEmpty ? s.id : nil
            }
            if let i = slots.firstIndex(where: { $0.cwd == s.cwd && $0.config == s.configId && $0.device == s.deviceId }) {
                if slots[i].startedAt > s.startedAt { return nil }
                slots.remove(at: i)
            }
            slots.append(Slot(
                session: s.id, config: s.configId, cwd: s.cwd, device: s.deviceId, state: s.state, startedAt: s.startedAt,
                scans: s.type != "flutter" && s.type != "android", ended: s.endedAt != nil
            ))
            if slots.count > Self.maxSlots { slots.removeFirst() }
        case .log(let sid, let lines):
            guard let i = index(sid), slots[i].scans, !lines.isEmpty else { return nil }
            slots[i].lines += lines.suffix(Self.maxLines).map { String($0.text.prefix(Self.maxLineLength)) }
            let over = slots[i].lines.count - Self.maxLines
            if over > 0 { slots[i].lines.removeFirst(over) }
            return sid
        case .error(let sid, let err):
            guard let i = index(sid), !err.file.isEmpty, err.line >= 1, slots[i].parsed.count < Self.maxPerSlot else { return nil }
            let path = err.file.hasPrefix("/") ? err.file : (slots[i].cwd as NSString).appendingPathComponent(err.file)
            let p = BuildProblem(file: path, line: err.line, col: err.col, message: err.message, severity: err.severity)
            if !slots[i].parsed.contains(p) { slots[i].parsed.append(p) }
        default:
            break
        }
        return nil
    }

    public mutating func scanInput(_ session: String) -> ProblemScanInput? {
        guard let i = index(session), !slots[i].lines.isEmpty else { return nil }
        let out = ProblemScanInput(lines: slots[i].lines, cwd: slots[i].cwd, merge: slots[i].drained, generation: slots[i].generation)
        if slots[i].ended {
            slots[i].drained = true
            slots[i].lines = []
        }
        return out
    }

    public mutating func setScanned(_ session: String, _ found: [BuildProblem], input: ProblemScanInput) {
        guard let i = index(session), slots[i].generation == input.generation else { return }
        let inside = found.filter { Self.under($0.file, slots[i].cwd) }
        var out = input.merge ? slots[i].scanned : []
        for p in inside where !out.contains(p) { out.append(p) }
        out = Array(out.prefix(Self.maxPerSlot))
        if out != slots[i].scanned { slots[i].scanned = out }
    }

    private static func under(_ path: String, _ root: String) -> Bool {
        let base = root.hasSuffix("/") ? String(root.dropLast()) : root
        return path == base || path.hasPrefix(base + "/")
    }

    public func items(under root: String) -> [BuildProblem] {
        var out: [BuildProblem] = []
        for s in slots where Self.under(s.cwd, root) {
            for p in s.parsed where !out.contains(p) { out.append(p) }
            for p in s.scanned where !out.contains(where: p.samePlace) { out.append(p) }
        }
        for p in terminal where Self.under(p.file, root) && !out.contains(where: p.samePlace) { out.append(p) }
        return out.sorted { ($0.isError ? 0 : 1) < ($1.isError ? 0 : 1) }
    }

    public mutating func setTerminal(_ found: [BuildProblem]) {
        if found != terminal { terminal = found }
    }

    public mutating func clear(under root: String) {
        terminal.removeAll { Self.under($0.file, root) }
        for i in slots.indices where Self.under(slots[i].cwd, root) { slots[i].reset() }
    }
}
