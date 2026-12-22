import AppKit
import Foundation
import Observation
import OrreryBridge

public struct DraftRow: Sendable, Equatable, Identifiable {
    public var path: String
    public var root: String
    public var owner: String
    public var time: Double
    public var seq: UInt64
    public var changed: Bool
    public var missing: Bool
    public var id: String { owner + "|" + path }

    public var name: String { (path as NSString).lastPathComponent }
    public var folder: String { (path as NSString).deletingLastPathComponent }

    static func parse(_ reply: Result<JSONValue, ChannelError>) -> [DraftRow]? {
        guard case .success(let v) = reply, v["ok"]?.bool == true, let list = v["drafts"]?.array else { return nil }
        return list.compactMap { r in
            guard let path = r["path"]?.string, let root = r["root"]?.string, let owner = r["owner"]?.string else { return nil }
            return DraftRow(
                path: path, root: root, owner: owner, time: r["time"]?.number ?? 0, seq: UInt64(max(r["seq"]?.number ?? 0, 0)),
                changed: r["changed"]?.bool ?? false, missing: r["missing"]?.bool ?? false
            )
        }
    }

    static func text(_ reply: Result<JSONValue, ChannelError>) -> String? {
        guard case .success(let v) = reply, v["ok"]?.bool == true else { return nil }
        return v["text"]?.string
    }
}

@MainActor
@Observable
public final class DraftCenter {
    public enum Phase: Sendable, Equatable { case loading, ready, failed }

    public private(set) var found = 0
    public private(set) var phase = Phase.loading
    public private(set) var rows: [DraftRow] = []
    public private(set) var confirm: String?
    public private(set) var copied: (id: String, ok: Bool)?
    public var listOpen = false

    @ObservationIgnored let queue: DraftQueue
    @ObservationIgnored var timing = DraftTiming()
    @ObservationIgnored var startupDelay: Duration = .seconds(2)
    @ObservationIgnored var copy: (String) -> Void = { text in
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setString(text, forType: .string)
    }
    @ObservationIgnored private var token = 0
    @ObservationIgnored private var checked = false

    init(hub: ChannelHub) {
        queue = DraftQueue(hub: hub)
    }

    func list(_ extra: [String: JSONValue] = [:]) async -> [DraftRow]? {
        var args = extra
        args["live"] = .array(queue.live())
        return DraftRow.parse(await queue.hub.call("ccm:draft-list", [.object(args)]))
    }

    func read(_ path: String, _ owner: String) async -> String? {
        DraftRow.text(await queue.hub.call("ccm:draft-read", [.object(["path": .string(path), "owner": .string(owner)])]))
    }

    func markShown(_ path: String?, _ owners: [String]) {
        var args: [String: JSONValue] = ["seen": .array(owners.map { .string($0) })]
        if let path { args["path"] = .string(path) }
        Task { _ = await list(args) }
    }

    public func checkStartup(tries: Int = 60) async {
        guard !checked else { return }
        checked = true
        for attempt in 0...tries {
            if let rows = await list() {
                found = rows.filter { queue.offerable($0.owner) }.count
                return
            }
            if attempt < tries { try? await Task.sleep(for: startupDelay) }
            if Task.isCancelled { break }
        }
        checked = false
    }

    public func dismissNotice() { found = 0 }

    public func openList() {
        found = 0
        listOpen = true
        Task { await load() }
    }

    public func closeList() {
        listOpen = false
        token += 1
    }

    public func load() async {
        token += 1
        let mine = token
        phase = .loading
        rows = []
        confirm = nil
        copied = nil
        let got = await list()
        guard mine == token else { return }
        guard let got else {
            phase = .failed
            return
        }
        rows = got.filter { queue.offerable($0.owner) }
        phase = .ready
        if !rows.isEmpty { markShown(nil, rows.map(\.owner)) }
    }

    private func stillThere(_ row: DraftRow) -> Bool {
        if queue.offerable(row.owner) { return true }
        Task { await load() }
        return false
    }

    public func discard(_ row: DraftRow) {
        guard stillThere(row) else { return }
        guard confirm == row.id else {
            confirm = row.id
            return
        }
        confirm = nil
        queue.claim(row.owner)
        queue.push(.drop(row.path, row.owner, row.seq))
        rows.removeAll { $0.id == row.id }
    }

    public func copyText(_ row: DraftRow) async {
        guard stillThere(row) else { return }
        let mine = token
        let text = await read(row.path, row.owner)
        guard mine == token else { return }
        if let text { copy(text) }
        copied = (row.id, text != nil)
    }
}
