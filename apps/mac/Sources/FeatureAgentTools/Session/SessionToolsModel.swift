import Foundation
import Observation
import OrreryBridge

public struct ProjectExtension: Sendable, Equatable, Identifiable {
    public var kind: String
    public var name: String
    public var scope: String
    public var enabled: Bool
    public var locked: Bool

    public var id: String { "\(kind):\(name)" }

    static func parse(_ v: JSONValue) -> [ProjectExtension] {
        func rows(_ kind: String, _ key: String) -> [ProjectExtension] {
            (v[key]?.array ?? []).compactMap { x in
                guard let name = x["name"]?.string else { return nil }
                return ProjectExtension(kind: kind, name: name, scope: x["scope"]?.string ?? "", enabled: x["enabled"]?.bool == true, locked: x["locked"]?.bool == true)
            }
        }
        return rows("mcp", "mcp") + rows("plugin", "plugins")
    }
}

public struct SessionUsage: Sendable, Equatable {
    public var total: Int
    public var servers: [String: Int]

    static func parse(_ v: JSONValue) -> SessionUsage {
        var servers: [String: Int] = [:]
        if case .object(let o)? = v["servers"] { servers = o.compactMapValues(\.int) }
        return SessionUsage(total: v["total"]?.int ?? 0, servers: servers)
    }

    static func toolName(_ server: String) -> String {
        String(server.map { $0.isASCII && ($0.isLetter || $0.isNumber || $0 == "_" || $0 == "-") ? $0 : "_" })
    }

    public func uses(_ server: String) -> Int { servers[Self.toolName(server)] ?? servers[server] ?? 0 }
}

public struct Checkout: Sendable, Equatable, Identifiable {
    public var cwd: String
    public var label: String

    public var id: String { cwd }

    public init(cwd: String, label: String) {
        self.cwd = cwd
        self.label = label
    }
}

public struct Overlap: Sendable, Equatable, Identifiable {
    public var other: Checkout
    public var branch: String?
    public var files: [String]

    public var id: String { other.cwd }
}

public struct OverlapReport: Sendable, Equatable {
    public var branch: String?
    public var overlaps: [Overlap]
    public var skipped: Int
}

public enum DryRun: Sendable, Equatable {
    case running
    case clean
    case conflicts([String])
    case failed(ToolFail)
}

@MainActor
@Observable
public final class SessionToolsModel {
    public static let othersMax = 8
    public let root: String
    public let session: String?
    public private(set) var items: ToolState<[ProjectExtension]> = .loading
    public private(set) var usage: ToolState<SessionUsage>?
    public private(set) var draft: [String: Bool] = [:]
    public private(set) var applying = false
    public private(set) var fail: ToolFail?
    public private(set) var overlap: ToolState<OverlapReport>?
    public private(set) var dry: [String: DryRun] = [:]
    @ObservationIgnored private let hub: ChannelHub
    @ObservationIgnored private var seq = 0
    @ObservationIgnored private var overlapSeq = 0

    public init(root: String, session: String?, hub: ChannelHub) {
        self.root = root
        self.session = session
        self.hub = hub
    }

    public func load() async {
        seq += 1
        let mine = seq
        if items.value == nil { items = .loading }
        let reply = await hub.call("ccm:ext-project", [.string(root), .bool(false)])
        guard mine == seq else { return }
        items = .from(reply, ProjectExtension.parse)
        guard let session else { return }
        usage = .loading
        let used = await hub.call("ccm:ext-session-usage", [.string(session)])
        guard mine == seq else { return }
        usage = .from(used, SessionUsage.parse)
    }

    public func wanted(_ item: ProjectExtension) -> Bool { draft[item.id] ?? item.enabled }

    public func toggle(_ item: ProjectExtension) {
        guard !item.locked, !applying else { return }
        let next = !wanted(item)
        draft[item.id] = next == item.enabled ? nil : next
    }

    public func unused(_ item: ProjectExtension) -> Bool {
        item.kind == "mcp" && !item.locked && usage?.value?.uses(item.name) == 0
    }

    public func offUnused() {
        for item in items.value ?? [] where unused(item) && wanted(item) { toggle(item) }
    }

    public var changes: [JSONValue] {
        (items.value ?? []).filter { !$0.locked && wanted($0) != $0.enabled }
            .map { .object(["kind": .string($0.kind), "name": .string($0.name), "enabled": .bool(wanted($0))]) }
    }

    public func apply() async {
        let list = changes
        guard !applying, !list.isEmpty else { return }
        applying = true
        fail = nil
        let reply = await hub.call("ccm:ext-project-toggle", [.object(["dir": .string(root), "changes": .array(list)])])
        applying = false
        if let f = ToolFail.of(reply) {
            if !f.silent { fail = f }
        } else {
            draft = [:]
        }
        await load()
    }

    private func files(_ reply: Result<JSONValue, ChannelError>) -> (String?, Set<String>)? {
        guard ToolFail.of(reply) == nil, case .success(let v) = reply else { return nil }
        return (v["branch"]?.string, Set(v["files"]?.texts ?? []))
    }

    public func scan(_ others: [Checkout]) async {
        overlapSeq += 1
        let mine = overlapSeq
        overlap = .loading
        dry = [:]
        let reply = await hub.call("ccm:overlap-files", [.string(root)])
        guard mine == overlapSeq else { return }
        guard let own = files(reply) else {
            overlap = .failed(ToolFail.of(reply) ?? ToolFail(code: "failed"))
            return
        }
        var found: [Overlap] = []
        var skipped = 0
        for other in others.prefix(Self.othersMax) {
            let r = await hub.call("ccm:overlap-files", [.string(other.cwd)])
            guard mine == overlapSeq else { return }
            guard let theirs = files(r) else {
                skipped += 1
                continue
            }
            let both = own.1.intersection(theirs.1).sorted()
            if !both.isEmpty { found.append(Overlap(other: other, branch: theirs.0, files: both)) }
        }
        overlap = .ready(OverlapReport(branch: own.0, overlaps: found, skipped: skipped))
    }

    public func canDryRun(_ o: Overlap) -> Bool {
        guard let mine = overlap?.value?.branch, let theirs = o.branch else { return false }
        return mine != theirs && dry[o.id] != .running
    }

    public func dryRun(_ o: Overlap) async {
        guard canDryRun(o), let a = overlap?.value?.branch, let b = o.branch else { return }
        let mine = overlapSeq
        dry[o.id] = .running
        let reply = await hub.call("ccm:overlap-dryrun", [.object(["dir": .string(root), "a": .string(a), "b": .string(b)])])
        guard mine == overlapSeq else { return }
        if let f = ToolFail.of(reply) {
            dry[o.id] = .failed(f)
        } else if case .success(let v) = reply {
            dry[o.id] = v["clean"]?.bool == true ? .clean : .conflicts(v["conflicts"]?.texts ?? [])
        }
    }
}
