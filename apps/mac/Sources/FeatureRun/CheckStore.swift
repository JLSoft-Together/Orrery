import Foundation
import Observation
import OrreryBridge

public struct CheckPick: Equatable, Sendable, Identifiable {
    public var source: String
    public var name: String
    public var run: String
    public var id: String { source + ":" + name }
}

public enum CheckPhase: Equatable, Sendable {
    case running, passed, failed(Int?), timedOut, cancelled, refused(String)
}

public struct CheckState: Equatable, Sendable {
    public var root: String
    public var pick: CheckPick
    public var phase: CheckPhase = .running
    public var errors: [BuildProblem] = []
    public var truncated = false
    public var ms = 0
    public var cancelling = false
    var token = 0

    public var errorCount: Int { errors.filter(\.isError).count }
    public var warningCount: Int { errors.count - errorCount }
}

@MainActor
@Observable
public final class CheckStore {
    public static let maxStates = 20

    public private(set) var states: [String: CheckState] = [:]
    public private(set) var picking: String?
    public private(set) var options: Load<[CheckPick]> = .idle
    @ObservationIgnored var mask: (String) -> String = { $0 }
    @ObservationIgnored private let hub: ChannelHub
    @ObservationIgnored private var tokens = 0
    @ObservationIgnored private var listToken = 0

    public init(hub: ChannelHub) {
        self.hub = hub
    }

    public func state(_ root: String) -> CheckState? { states[root] }

    public func shows(_ root: String) -> Bool { picking == root || states[root] != nil }

    static func parseOptions(_ v: JSONValue, flutter: Bool) -> [CheckPick] {
        var out = flutter ? [CheckPick(source: "flutter", name: "analyze", run: "flutter analyze --no-pub")] : []
        for g in v.objects("groups") {
            for s in g.objects("items") {
                guard let name = s.opt("name"), let run = s.opt("run") else { continue }
                out.append(CheckPick(source: g.text("source"), name: name, run: run))
            }
        }
        return out
    }

    public func open(_ root: String) async {
        picking = root
        options = .loading
        listToken += 1
        let mine = listToken
        let pubspec = RunText.join(root, "pubspec.yaml")
        let flutter = await Task.detached { FileManager.default.fileExists(atPath: pubspec) }.value
        let r = await hub.call("ccm:scripts", [.string(root)])
        guard mine == listToken else { return }
        options = Load.from(r) { Self.parseOptions($0, flutter: flutter) }
    }

    public func close(_ root: String) {
        picking = nil
        listToken += 1
        if states[root]?.phase != .running { states[root] = nil }
    }

    public func closePicker() {
        picking = nil
        listToken += 1
    }

    public func run(_ root: String, _ pick: CheckPick) async {
        guard states[root]?.phase != .running else { return }
        picking = nil
        if states.count >= Self.maxStates, let old = states.first(where: { $0.value.phase != .running })?.key { states[old] = nil }
        tokens += 1
        let mine = tokens
        states[root] = CheckState(root: root, pick: pick, token: mine)
        let args: JSONValue = .object(["dir": .string(root), "check": .object(["source": .string(pick.source), "name": .string(pick.name)])])
        let r = await hub.call("ccm:check-run", [args])
        let real = await Task.detached { URL(fileURLWithPath: root).resolvingSymlinksInPath().path }.value
        finish(root, token: mine, reply: r, real: real)
    }

    func finish(_ root: String, token: Int, reply: Result<JSONValue, ChannelError>, real: String) {
        guard var s = states[root], s.token == token, s.phase == .running else { return }
        defer { states[root] = s }
        guard case .success(let v) = reply else {
            s.phase = .refused("files.check.failedToRun")
            return
        }
        guard v.flag("ok") else {
            switch v.opt("error") {
            case "cancelled": s.phase = s.cancelling ? .cancelled : .timedOut
            case "busy": s.phase = .refused("files.check.busy")
            case "unknown-script": s.phase = .refused("files.check.unknown")
            case "denied": s.phase = .refused("files.check.denied")
            default: s.phase = .refused("files.check.failedToRun")
            }
            return
        }
        s.errors = v.objects("errors").compactMap { e in
            let line = Int(e.num("line"))
            var file = e.text("file")
            guard !file.isEmpty, line >= 1 else { return nil }
            if real != root, file.hasPrefix(real + "/") { file = root + String(file.dropFirst(real.count)) }
            return BuildProblem(file: file, line: line, col: Int(e.optNum("col") ?? 1), message: mask(e.text("message")), severity: e.opt("severity") ?? "error")
        }
        s.truncated = v.flag("errorsTruncated")
        s.ms = Int(v.num("ms"))
        let code = v.optNum("code").map { Int($0) }
        s.phase = code == 0 ? .passed : .failed(code)
    }

    public func cancel(_ root: String) async {
        guard var s = states[root], s.phase == .running, !s.cancelling else { return }
        s.cancelling = true
        states[root] = s
        _ = await hub.call("ccm:check-cancel", [.string(root)])
    }

    func items(under root: String) -> [BuildProblem] {
        states.values.filter { CheckStore.under($0.root, root) }.sorted { $0.token < $1.token }.flatMap(\.errors)
    }

    func clear(under root: String) {
        for (key, var s) in states {
            let kept = s.errors.filter { !CheckStore.under($0.file, root) }
            if kept.count != s.errors.count {
                s.errors = kept
                states[key] = s
            }
        }
    }

    static func under(_ path: String, _ root: String) -> Bool {
        let base = root.hasSuffix("/") ? String(root.dropLast()) : root
        return path == base || path.hasPrefix(base + "/")
    }
}
