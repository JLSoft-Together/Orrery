import Foundation
import OrreryBridge

extension JSONValue {
    func text(_ k: String) -> String { self[k]?.string ?? "" }
    func opt(_ k: String) -> String? { self[k]?.string }
    func num(_ k: String) -> Double { self[k]?.number ?? 0 }
    func optNum(_ k: String) -> Double? { self[k]?.number }
    func flag(_ k: String) -> Bool { self[k]?.bool ?? false }
    func objects(_ k: String) -> [JSONValue] { (self[k]?.array ?? []).filter { $0.object != nil } }
    func strings(_ k: String) -> [String] { (self[k]?.array ?? []).compactMap(\.string) }
}

public struct EnvIssue: Error, Sendable, Equatable {
    public var code: String
    public var detail: String?

    public init(code: String, detail: String? = nil) {
        self.code = code
        self.detail = detail
    }

    init(_ v: JSONValue) {
        self.init(code: v.text("code"), detail: v.opt("detail"))
    }

    public var message: String {
        guard let d = detail, !d.isEmpty else { return code }
        return "\(code): \(d)"
    }
}

public struct RunSession: Sendable, Equatable, Identifiable {
    public var id: String
    public var configId: String
    public var configName: String
    public var type: String
    public var cwd: String
    public var deviceId: String?
    public var deviceName: String?
    public var state: String
    public var startedAt: Double
    public var endedAt: Double?
    public var failure: EnvIssue?
    public var progress: String?

    public init(id: String = "", configId: String = "", configName: String = "", type: String = "", cwd: String = "", deviceId: String? = nil, deviceName: String? = nil, state: String = "", startedAt: Double = 0, endedAt: Double? = nil, failure: EnvIssue? = nil, progress: String? = nil) {
        self.id = id
        self.configId = configId
        self.configName = configName
        self.type = type
        self.cwd = cwd
        self.deviceId = deviceId
        self.deviceName = deviceName
        self.state = state
        self.startedAt = startedAt
        self.endedAt = endedAt
        self.failure = failure
        self.progress = progress
    }

    init(_ v: JSONValue) {
        self.init(
            id: v.text("id"), configId: v.text("configId"), configName: v.text("configName"), type: v.text("type"), cwd: v.text("cwd"),
            deviceId: v.opt("deviceId"), deviceName: v.opt("deviceName"), state: v.text("state"), startedAt: v.num("startedAt"),
            endedAt: v.optNum("endedAt"), failure: v["failure"].flatMap { $0.object == nil ? nil : EnvIssue($0) }, progress: v.opt("progress")
        )
    }

    public var runState: RunState? { RunState(rawValue: state) }
}

public struct RunLogLine: Sendable, Equatable {
    public var stream: String
    public var text: String
    public var level: String?
    public var tag: String?
    public var at: Double

    public init(stream: String = "app", text: String, level: String? = nil, tag: String? = nil, at: Double = 0) {
        self.stream = stream
        self.text = text
        self.level = level
        self.tag = tag
        self.at = at
    }

    init(_ v: JSONValue) {
        self.init(stream: v.text("stream"), text: v.text("text"), level: v.opt("level"), tag: v.opt("tag"), at: v.num("at"))
    }

    public var isError: Bool { stream == "stderr" || level == "E" }
}

public struct BuildError: Sendable, Equatable {
    public var file: String
    public var line: Int
    public var col: Int
    public var message: String
    public var severity: String

    init(_ v: JSONValue) {
        file = v.text("file")
        line = Int(v.num("line"))
        col = Int(v.num("col"))
        message = v.text("message")
        severity = v.text("severity")
    }
}

public struct RunDevice: Sendable, Equatable, Identifiable {
    public var id: String
    public var name: String
    public var platform: String
    public var emulator: Bool
    public var state: String

    public init(id: String, name: String, platform: String = "android", emulator: Bool = false, state: String = "ready") {
        self.id = id
        self.name = name
        self.platform = platform
        self.emulator = emulator
        self.state = state
    }

    init(_ v: JSONValue) {
        self.init(id: v.text("id"), name: v.text("name"), platform: v.text("platform"), emulator: v.flag("emulator"), state: v.text("state"))
    }
}

public struct RunConfig: Sendable, Equatable, Identifiable {
    public var id: String
    public var name: String
    public var type: String

    public init(id: String, name: String, type: String = "") {
        self.id = id
        self.name = name
        self.type = type
    }

    init(_ v: JSONValue) {
        self.init(id: v.text("id"), name: v.text("name"), type: v.text("type"))
    }
}

public struct RunProject: Sendable, Equatable, Identifiable {
    public var kind: String
    public var dir: String
    public var name: String
    public var platforms: [String]
    public var needsPubGet: Bool

    public var id: String { dir + "|" + kind }

    init(_ v: JSONValue) {
        kind = v.text("kind")
        dir = v.text("dir")
        name = v.text("name")
        platforms = v.strings("platforms")
        needsPubGet = v.flag("needsPubGet")
    }
}

public struct RunDetectResult: Sendable, Equatable {
    public var root: String
    public var projects: [RunProject]

    init(_ v: JSONValue) {
        root = v.text("root")
        projects = v.objects("projects").map(RunProject.init)
    }

    public var summary: String { projects.map { "\($0.name) (\($0.kind))" }.joined(separator: ", ") }
}

public struct RunHistoryEntry: Sendable, Equatable, Identifiable {
    public var id: String
    public var config: String
    public var device: String?
    public var start: Double
    public var exitCode: Int?
    public var lines: Double
    public var pinned: Bool
    public var interrupted: Bool

    init(_ v: JSONValue) {
        id = v.text("id")
        config = v.text("config")
        device = v.opt("device")
        start = v.num("start")
        exitCode = v.optNum("exitCode").map { Int($0) }
        lines = v.num("lines")
        pinned = v.flag("pinned")
        interrupted = v.flag("interrupted")
    }

    public var succeeded: Bool { !interrupted && (exitCode ?? 0) == 0 }
}

public enum RunEvent: Sendable, Equatable {
    case session(RunSession)
    case log(sessionId: String, lines: [RunLogLine])
    case error(sessionId: String, error: BuildError)
    case devices([RunDevice])
    case projects(RunDetectResult)
    case configs(root: String, configs: [RunConfig])
}

public enum RunState: String, Sendable {
    case beforeLaunch = "before-launch"
    case building, installing, launching, starting, running, reloading, stopping, stopped, failed, cancelled

    public var isLive: Bool { !(self == .stopped || self == .failed || self == .cancelled) }

    public var phase: RunPhase {
        switch self {
        case .beforeLaunch, .building, .starting: .building
        case .installing, .launching: .installing
        case .running, .reloading: .running
        case .stopping, .stopped, .cancelled: .stopped
        case .failed: .failed
        }
    }
}

public enum RunPhase: String, Sendable {
    case idle, building, installing, running, stopped, failed
}

public enum RunDTO {
    public static func step(type: String, state: RunState) -> (Int, Int)? {
        guard type == "android" else { return nil }
        switch state {
        case .building: return (1, 3)
        case .installing: return (2, 3)
        case .launching: return (3, 3)
        default: return nil
        }
    }

    static func event(_ v: JSONValue) -> RunEvent? {
        switch v["type"]?.string {
        case "session": v["session"].map { .session(RunSession($0)) }
        case "log": .log(sessionId: v.text("sessionId"), lines: v.objects("lines").map(RunLogLine.init))
        case "error": v["error"].map { .error(sessionId: v.text("sessionId"), error: BuildError($0)) }
        case "devices": .devices(v.objects("devices").map(RunDevice.init))
        case "projects": v["result"].map { .projects(RunDetectResult($0)) }
        case "configs": .configs(root: v.text("root"), configs: v.objects("configs").map(RunConfig.init))
        default: nil
        }
    }

    public static func parseEvent(_ v: JSONValue) -> RunEvent? { event(v) }

    public static func parseDetect(_ v: JSONValue) -> RunDetectResult? {
        v.object == nil ? nil : RunDetectResult(v)
    }

    public static func parseConfigs(_ v: JSONValue) -> [RunConfig] {
        (v.array ?? []).filter { $0.object != nil }.map(RunConfig.init)
    }

    public static func parseDevices(_ v: JSONValue) -> [RunDevice] {
        (v.array ?? []).filter { $0.object != nil }.map(RunDevice.init)
    }

    public static func parseHistory(_ v: JSONValue) -> [RunHistoryEntry] {
        (v.array ?? []).filter { $0.object != nil }.map(RunHistoryEntry.init)
    }

    public static func parseResult(_ v: JSONValue) -> Result<String?, EnvIssue> {
        if v["ok"]?.bool == true { return .success(v["sessionId"]?.string) }
        return .failure(v["error"].map(EnvIssue.init) ?? EnvIssue(code: "failed"))
    }

    public static func startArgs(root: String, configId: String, deviceId: String?) -> [JSONValue] {
        [.object(["root": .string(root), "configId": .string(configId), "deviceId": deviceId.map(JSONValue.string) ?? .null])]
    }

    public static func stopArgs(sessionId: String) -> [JSONValue] { [.string(sessionId)] }

    public static func reloadArgs(sessionId: String, full: Bool) -> [JSONValue] { [.string(sessionId), .bool(full)] }

    public static func rootArgs(_ root: String) -> [JSONValue] { [.string(root)] }
}
