import Foundation
import Observation
import OrreryBridge
import OrreryUI

public struct CleanCategory: Sendable, Equatable, Identifiable {
    public var id: String
    public var group: String
    public var preselect: Bool
}

public struct CleanItem: Sendable, Equatable, Identifiable {
    public var path: String
    public var size: Double
    public var category: String
    public var locked: String?
    public var hold: Bool
    public var warn: Bool
    public var unknown: Bool
    public var action: String?
    public var files: Double?
    public var detail: String?
    public var id: String { path }
    public var selectable: Bool { locked == nil && !hold && action != "bin" && action != "command" }
}

@MainActor
@Observable
public final class CleanModel {
    public let hub: ChannelHub
    public private(set) var categories: Load<[CleanCategory]> = .idle
    public private(set) var chosen: Set<String> = []
    public private(set) var items: [CleanItem] = []
    public private(set) var scanned = false
    public private(set) var scanning = false
    public private(set) var cancelling = false
    public private(set) var deleting = false
    public private(set) var progress: String?
    public private(set) var selection = ToolSelection()
    public private(set) var notice: ToolNotice?
    public private(set) var root: String?
    public let outcome = DiskOutcome()
    @ObservationIgnored public var openPaths: () -> [String] = { [] }
    @ObservationIgnored private var generation = 0

    public init(hub: ChannelHub) {
        self.hub = hub
    }

    public var busy: Bool { scanning || deleting }

    public func load() async {
        guard categories.value == nil, !categories.isLoading else { return }
        categories = .loading
        let reply = await hub.call("ccm:diskclean-categories", [])
        categories = Load.from(reply, Self.parseCategories)
        chosen = Set((categories.value ?? []).filter(\.preselect).map(\.id))
    }

    public func toggleCategory(_ id: String) {
        guard !scanning else { return }
        if !chosen.insert(id).inserted { chosen.remove(id) }
    }

    public func toggle(_ item: CleanItem) {
        guard item.selectable, !deleting else { return }
        selection.toggle(item.path, size: item.size)
    }

    public func scan(root path: String?) async {
        guard !busy, !chosen.isEmpty else { return }
        generation += 1
        let mine = generation
        scanning = true
        cancelling = false
        notice = nil
        outcome.clear()
        selection.clear()
        items = []
        scanned = false
        root = path
        let ids = (categories.value ?? []).map(\.id).filter(chosen.contains)
        var args: [String: JSONValue] = ["ids": ToolParse.strings(ids), "open": ToolParse.strings(openPaths())]
        if let path { args["roots"] = ToolParse.strings([path]) }
        let reply = await hub.call("ccm:diskclean-scan", [.object(args)])
        guard mine == generation else { return }
        scanning = false
        progress = nil
        switch reply {
        case .failure(let e):
            notice = .channel(e)
        case .success(let v):
            if ToolParse.flag(v["busy"]) {
                notice = .warning(L.s("m6.busy"))
                return
            }
            items = Self.parseItems(v)
            scanned = true
            if cancelling { notice = .cancelled }
        }
        cancelling = false
    }

    public func cancel() async {
        guard scanning else { return }
        cancelling = true
        if case .failure(let e) = await hub.call("ccm:diskclean-cancel", []) { notice = .channel(e) }
    }

    public func delete(permanent: Bool) async {
        guard !busy, !selection.isEmpty else { return }
        guard selection.verify(items.filter(\.selectable).map { ToolItem(id: $0.path, size: $0.size) }) else {
            notice = .listChanged
            return
        }
        let paths = selection.ids
        deleting = true
        notice = nil
        outcome.clear()
        var args: [String: JSONValue] = ["paths": ToolParse.strings(paths), "open": ToolParse.strings(openPaths())]
        if permanent { args["permanent"] = .bool(true) }
        let (done, note) = outcome.apply(await hub.call("ccm:diskclean-delete", [.object(args)]))
        deleting = false
        notice = note
        items.removeAll { done.contains($0.path) }
        selection.remove(done)
    }

    public func special(_ item: CleanItem) async {
        guard !busy, items.contains(item), let action = item.action else { return }
        let channel: String
        var args: [JSONValue] = []
        switch action {
        case "bin": channel = "ccm:diskclean-empty-bin"
        case "command":
            channel = "ccm:diskclean-command"
            args = [.object(["path": .string(item.path)])]
        default: return
        }
        deleting = true
        notice = nil
        let reply = await hub.call(channel, args)
        deleting = false
        switch reply {
        case .failure(let e):
            notice = .channel(e)
        case .success(let v):
            if ToolParse.flag(v["done"]) {
                notice = .info(L.f("m6.freed", DiskFormat.size(ToolParse.num(v["freed"]))))
                if action == "bin" { items.removeAll { $0.path == item.path } }
            } else if ToolParse.flag(v["cancelled"]) {
                notice = .cancelled
            } else {
                notice = .code(v["error"]?.string ?? "failed")
            }
        }
    }

    func handle(_ ev: ChannelEvent) {
        guard ev.name == "ccm:diskclean-progress", scanning else { return }
        let p = ev.payload
        progress = L.f("m6.clean.progress", Self.title(ToolParse.str(p["category"])), Int(ToolParse.num(p["count"])), DiskFormat.size(ToolParse.num(p["bytes"])))
    }

    static func scanRoot(_ path: String, home: String) -> String? {
        path == "/" || path == home ? nil : path
    }

    static func title(_ id: String) -> String {
        localized("diskClean.cat.\(id).title") ?? label(id)
    }

    static func hint(_ id: String) -> String? {
        localized("diskClean.cat.\(id).hint")
    }

    private static func localized(_ key: String) -> String? {
        let t = HostL10n.t(key)
        return t == key || t.isEmpty ? nil : t
    }

    static func label(_ id: String) -> String {
        let s = id.replacingOccurrences(of: "-", with: " ").replacingOccurrences(of: "_", with: " ")
        return s.prefix(1).uppercased() + s.dropFirst()
    }

    static func parseCategories(_ v: JSONValue) -> [CleanCategory] {
        ToolParse.list(v).compactMap { c in
            guard let id = c["id"]?.string else { return nil }
            return CleanCategory(id: id, group: ToolParse.str(c["group"]), preselect: ToolParse.flag(c["preselect"]))
        }
    }

    static func parseItems(_ v: JSONValue) -> [CleanItem] {
        ToolParse.list(v["items"]).compactMap { i in
            guard let path = i["path"]?.string else { return nil }
            return CleanItem(
                path: path, size: ToolParse.num(i["size"]), category: i["category"]?.string ?? i["group"]?.string ?? "other",
                locked: i["locked"]?.string, hold: ToolParse.flag(i["hold"]), warn: ToolParse.flag(i["warn"]), unknown: ToolParse.flag(i["unknown"]),
                action: i["action"]?.string, files: i["files"]?.number, detail: i["detail"]?.string
            )
        }
        .sorted { $0.category == $1.category ? $0.size > $1.size : $0.category < $1.category }
    }
}
