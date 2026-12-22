import Foundation
import Observation
import OrreryBridge
import OrreryUI

public struct DupeFile: Sendable, Equatable {
    public var path: String
    public var mtime: Double
}

public struct DupeGroup: Sendable, Equatable, Identifiable {
    public var size: Double
    public var files: [DupeFile]
    public var id: String { files.first?.path ?? "" }
    public var wasted: Double { size * Double(max(files.count - 1, 0)) }
}

@MainActor
@Observable
public final class DupesModel {
    public static let groupLimit = 500

    public let hub: ChannelHub
    public private(set) var groups: [DupeGroup] = []
    public private(set) var running = false
    public private(set) var finished = false
    public private(set) var deleting = false
    public private(set) var progress: (stage: String, groups: Int, fraction: Double?)?
    public private(set) var wasted: Double?
    public private(set) var selection = ToolSelection()
    public private(set) var notice: ToolNotice?
    public let outcome = DiskOutcome()
    @ObservationIgnored private var generation = 0
    @ObservationIgnored private var stale = 0

    public init(hub: ChannelHub) {
        self.hub = hub
    }

    public var shown: [DupeGroup] { Array(groups.prefix(Self.groupLimit)) }
    var extras: [ToolItem] { shown.flatMap { g in g.files.dropFirst().map { ToolItem(id: $0.path, size: g.size) } } }

    public func toggle(_ path: String) {
        guard !deleting, !running, let item = extras.first(where: { $0.id == path }) else { return }
        selection.toggle(path, size: item.size)
    }

    public func start() async {
        guard !running, !deleting else { return }
        generation += 1
        let mine = generation
        running = true
        finished = false
        notice = nil
        progress = nil
        groups = []
        wasted = nil
        selection.clear()
        outcome.clear()
        let reply = await hub.call("ccm:diskmap-dupes", [.object(["level": .string("balanced")])])
        guard mine == generation, running else {
            if case .success(let v) = reply, ToolParse.flag(v["started"]) { return }
            stale = max(stale - 1, 0)
            return
        }
        switch reply {
        case .failure(let e):
            running = false
            notice = .channel(e)
        case .success(let v):
            if !ToolParse.flag(v["started"]) {
                running = false
                let code = v["error"]?.string ?? "busy"
                notice = code == "not-indexed" ? .warning(L.s("m6.dupes.notIndexed")) : .code(code)
            }
        }
    }

    public func cancel() async {
        guard running else { return }
        generation += 1
        stale += 1
        running = false
        progress = nil
        notice = .cancelled
        if case .failure(let e) = await hub.call("ccm:diskmap-dupes-cancel", []) { notice = .channel(e) }
    }

    public func delete() async {
        guard !running, !deleting, !selection.isEmpty else { return }
        guard selection.verify(extras) else {
            notice = .listChanged
            return
        }
        let paths = selection.ids
        deleting = true
        notice = nil
        outcome.clear()
        let (done, note) = outcome.apply(await hub.call("ccm:diskmap-delete", DiskDTO.deleteArgs(paths: paths, permanent: false)))
        deleting = false
        notice = note
        let gone = Set(done)
        for i in groups.indices { groups[i].files.removeAll { gone.contains($0.path) } }
        groups.removeAll { $0.files.count < 2 }
        selection.remove(done)
    }

    func handle(_ ev: ChannelEvent) {
        if stale > 0 {
            if ev.name == "ccm:diskmap-dupes-done" { stale -= 1 }
            return
        }
        guard running else { return }
        let p = ev.payload
        if ev.name == "ccm:diskmap-dupes-progress" {
            let all = ToolParse.num(p["files"])
            progress = (ToolParse.str(p["stage"]), Int(ToolParse.num(p["groups"])), all > 0 ? ToolParse.num(p["filesDone"]) / all : nil)
        } else if ev.name == "ccm:diskmap-dupes-done" {
            running = false
            progress = nil
            if let e = p["error"]?.string, !e.isEmpty {
                notice = .code(e)
                return
            }
            if ToolParse.flag(p["cancelled"]) {
                notice = .cancelled
                return
            }
            groups = Self.parse(p)
            wasted = p["wasted"]?.number
            finished = true
        }
    }

    static func parse(_ v: JSONValue) -> [DupeGroup] {
        ToolParse.list(v["groups"]).map { g in
            let files = ToolParse.list(g["files"]).compactMap { f in f["path"]?.string.map { DupeFile(path: $0, mtime: ToolParse.num(f["mtime"])) } }
            return DupeGroup(size: ToolParse.num(g["size"]), files: files.sorted { $0.mtime > $1.mtime })
        }
        .filter { $0.files.count >= 2 }
        .sorted { $0.wasted > $1.wasted }
    }
}
