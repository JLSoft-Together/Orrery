import Foundation
import Observation
import OrreryBridge
import OrreryUI

public struct InstalledApp: Sendable, Equatable, Identifiable {
    public var id: String
    public var name: String
    public var version: String?
    public var size: Double?
    public var blocked: String?
}

public struct LeftoverItem: Sendable, Equatable, Identifiable {
    public var path: String
    public var size: Double
    public var exact: Bool
    public var id: String { path }
}

public struct Leftovers: Sendable, Equatable {
    public var id: String
    public var name: String
    public var installed: Bool
    public var items: [LeftoverItem]
}

public struct AppList: Sendable, Equatable {
    public var apps: [InstalledApp] = []
    public var removed: [InstalledApp] = []
    public var ok = true
}

@MainActor
@Observable
public final class AppsModel {
    public static let deleteLimit = 200

    public let hub: ChannelHub
    public private(set) var list: Load<AppList> = .idle
    public private(set) var leftovers: Load<Leftovers> = .idle
    public private(set) var working: String?
    public private(set) var deleting = false
    public private(set) var selection = ToolSelection()
    public private(set) var notice: ToolNotice?
    public let outcome = DiskOutcome()
    @ObservationIgnored private var listGeneration = 0
    @ObservationIgnored private var leftGeneration = 0

    public init(hub: ChannelHub) {
        self.hub = hub
    }

    public var busy: Bool { working != nil || deleting }

    public func load() async {
        guard list.value == nil, !list.isLoading else { return }
        await reload()
    }

    public func reload() async {
        listGeneration += 1
        let mine = listGeneration
        list = .loading
        let reply = await hub.call("ccm:diskapps-list", [])
        guard mine == listGeneration else { return }
        list = Load.from(reply, Self.parseList)
    }

    public func openLeftovers(_ app: InstalledApp) async {
        guard app.blocked == nil, !deleting else { return }
        leftGeneration += 1
        let mine = leftGeneration
        leftovers = .loading
        selection.clear()
        outcome.clear()
        notice = nil
        let reply = await hub.call("ccm:diskapps-leftovers", [.object(["id": .string(app.id)])])
        guard mine == leftGeneration else { return }
        switch reply {
        case .failure(let e): leftovers = .failed(e)
        case .success(let v):
            guard v.object != nil else {
                leftovers = .idle
                notice = .code("unknown")
                return
            }
            leftovers = .ready(Self.parseLeftovers(v, name: app.name))
        }
    }

    public func closeLeftovers() {
        guard !deleting else { return }
        leftGeneration += 1
        leftovers = .idle
        selection.clear()
        outcome.clear()
    }

    public func toggle(_ item: LeftoverItem) {
        guard !deleting else { return }
        selection.toggle(item.path, size: item.size)
    }

    public func uninstall(_ app: InstalledApp) async {
        guard !busy, app.blocked == nil else { return }
        guard list.value?.apps.contains(app) == true else {
            notice = .listChanged
            return
        }
        working = app.id
        notice = nil
        let reply = await hub.call("ccm:diskapps-uninstall", [.object(["id": .string(app.id)])])
        working = nil
        switch reply {
        case .failure(let e): notice = .channel(e)
        case .success(let v):
            if ToolParse.flag(v["ok"]) {
                notice = .info(L.f("m6.apps.trashed", app.name))
                await reload()
            } else {
                let code = v["error"]?.string ?? "failed"
                notice = code == "cancelled" ? .cancelled : .code(code)
            }
        }
    }

    public func delete(permanent: Bool) async {
        guard !busy, !selection.isEmpty, let left = leftovers.value else { return }
        guard selection.verify(left.items.map { ToolItem(id: $0.path, size: $0.size) }) else {
            notice = .listChanged
            return
        }
        guard selection.count <= Self.deleteLimit else {
            notice = .warning(L.f("m6.tooMany", Self.deleteLimit))
            return
        }
        let paths = selection.ids
        deleting = true
        notice = nil
        outcome.clear()
        var args: [String: JSONValue] = ["id": .string(left.id), "paths": ToolParse.strings(paths)]
        if permanent { args["permanent"] = .bool(true) }
        let (done, note) = outcome.apply(await hub.call("ccm:diskapps-delete", [.object(args)]))
        deleting = false
        notice = note
        selection.remove(done)
        if var now = leftovers.value, now.id == left.id {
            now.items.removeAll { done.contains($0.path) }
            leftovers = .ready(now)
        }
    }

    static func parseApp(_ a: JSONValue) -> InstalledApp? {
        guard let id = a["id"]?.string else { return nil }
        return InstalledApp(id: id, name: ToolParse.str(a["name"]), version: a["version"]?.string, size: a["size"]?.number, blocked: a["blocked"]?.string)
    }

    static func parseList(_ v: JSONValue) -> AppList {
        AppList(
            apps: ToolParse.list(v["apps"]).compactMap(parseApp).sorted { ($0.size ?? 0) > ($1.size ?? 0) },
            removed: ToolParse.list(v["removed"]).compactMap(parseApp), ok: v["ok"]?.bool ?? false
        )
    }

    static func parseLeftovers(_ v: JSONValue, name: String) -> Leftovers {
        Leftovers(
            id: ToolParse.str(v["id"]), name: name, installed: ToolParse.flag(v["installed"]),
            items: ToolParse.list(v["items"]).compactMap { i in
                i["path"]?.string.map { LeftoverItem(path: $0, size: ToolParse.num(i["size"]), exact: i["match"]?.string == "exact") }
            }
        )
    }
}
