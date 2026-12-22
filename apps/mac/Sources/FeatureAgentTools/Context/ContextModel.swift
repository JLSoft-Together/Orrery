import Foundation
import Observation
import OrreryBridge

public struct ContextFile: Sendable, Equatable, Identifiable {
    public var path: String
    public var kind: String
    public var load: String
    public var bytes: Int

    public var id: String { path }
}

public struct ContextSources: Sendable, Equatable {
    public var home: String
    public var files: [ContextFile]
    public var mcp: Int
    public var plugins: Int
    public var truncated: Bool

    public var startBytes: Int { files.filter { $0.load == "start" }.reduce(0) { $0 + $1.bytes } }

    static func count(_ v: JSONValue?) -> Int {
        if let a = v?.array { return a.count }
        if case .object(let o)? = v { return o.count }
        return 0
    }

    static func parse(_ v: JSONValue) -> ContextSources {
        let files = (v["files"]?.array ?? []).compactMap { f -> ContextFile? in
            guard let path = f["path"]?.string else { return nil }
            return ContextFile(path: path, kind: f["kind"]?.string ?? "project", load: f["load"]?.string ?? "start", bytes: f["bytes"]?.int ?? 0)
        }
        return ContextSources(
            home: v["home"]?.string ?? "",
            files: files.sorted { $0.kind != $1.kind ? $0.kind < $1.kind : $0.bytes > $1.bytes },
            mcp: count(v["mcp"]), plugins: count(v["plugins"]), truncated: v["truncated"]?.bool == true
        )
    }
}

public struct MemoryFinding: Sendable, Equatable, Identifiable {
    public var id: Int
    public var file: String
    public var line: Int
    public var kind: String
    public var text: String
}

public struct MemoryReport: Sendable, Equatable {
    public var findings: [MemoryFinding]
    public var truncated: Bool

    static func parse(_ v: JSONValue) -> MemoryReport {
        let rows = (v["findings"]?.array ?? []).enumerated().map { i, f in
            MemoryFinding(id: i, file: f["file"]?.string ?? "", line: f["line"]?.int ?? 0, kind: f["kind"]?.string ?? "", text: AgentMask.mask(f["text"]?.string ?? ""))
        }
        return MemoryReport(findings: rows, truncated: v["truncated"]?.bool == true)
    }
}

public enum ShortPath {
    public static func of(_ path: String, root: String, home: String) -> String {
        if !root.isEmpty, path.hasPrefix(root + "/") { return String(path.dropFirst(root.count + 1)) }
        if !home.isEmpty, path.hasPrefix(home + "/") { return "~/" + path.dropFirst(home.count + 1) }
        return path
    }
}

@MainActor
@Observable
public final class ContextModel {
    public let root: String
    public private(set) var sources: ToolState<ContextSources> = .loading
    public private(set) var doctor: ToolState<MemoryReport>?
    @ObservationIgnored private let hub: ChannelHub
    @ObservationIgnored private var seq = 0
    @ObservationIgnored private var doctorSeq = 0

    public init(root: String, hub: ChannelHub) {
        self.root = root
        self.hub = hub
    }

    public func load() async {
        seq += 1
        let mine = seq
        if sources.value == nil { sources = .loading }
        let reply = await hub.call("ccm:ctx-sources", [.string(root)])
        guard mine == seq else { return }
        sources = .from(reply, ContextSources.parse)
    }

    public func runDoctor() async {
        doctorSeq += 1
        let mine = doctorSeq
        doctor = .loading
        let reply = await hub.call("ccm:memory-doctor", [.string(root)])
        guard mine == doctorSeq else { return }
        doctor = .from(reply, MemoryReport.parse)
    }
}
