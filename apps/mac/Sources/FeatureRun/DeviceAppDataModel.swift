import Foundation
import Observation
import OrreryBridge

struct AppDataFile: Equatable, Identifiable {
    var name: String
    var size: Double?
    var wal: Bool
    var id: String { name }
}

struct AppDataListing: Equatable {
    var pkg: String
    var databases: [AppDataFile]
    var prefs: [AppDataFile]
    var skipped: Int
}

struct PrefEntry: Equatable, Identifiable {
    var key: String
    var type: String
    var value: String
    var raw: JSONValue = .null
    var id: String { key }
    var sensitive: Bool { PrefMask.isSensitive(key) }
}

struct DbTable: Equatable, Identifiable {
    var name: String
    var type: String
    var rows: Double?
    var id: String { name }
}

struct AppDataDetail: Equatable {
    enum Kind: Equatable {
        case prefs([PrefEntry], hasOriginal: Bool)
        case db(handle: String, tables: [DbTable], walFrames: Int)
    }

    var name: String
    var kind: Kind
}

@MainActor
@Observable
public final class DeviceAppDataModel {
    let id: String
    @ObservationIgnored let hub: ChannelHub
    @ObservationIgnored let defaults: UserDefaults
    @ObservationIgnored var gen = 0
    @ObservationIgnored var detailGen = 0
    var state: ToolLoad<AppDataListing> = .idle
    var detail: ToolLoad<AppDataDetail> = .idle
    var openName: String?
    public var pkg: String
    var edit = PrefEditState()
    var dbView = DbViewState()
    public internal(set) var working = false
    var actionNote: ToolNote?
    public var pendingClear = false
    var backup = BackupState()

    public init(id: String, hub: ChannelHub, defaults: UserDefaults = .standard) {
        self.id = id
        self.hub = hub
        self.defaults = defaults
        pkg = PkgRule.remembered(defaults)
    }

    public var pkgReady: Bool { PkgRule.isValid(pkg) }

    public func load() async {
        guard pkgReady else { return }
        gen += 1
        let g = gen
        await closeDetail()
        state = .loading
        PkgRule.remember(pkg, defaults)
        let r = DeviceToolCall.outcome(await hub.call("ccm:appdata-list", [.string(id), .string(pkg)]))
        guard g == gen else { return }
        switch r {
        case .failure(let f): state = .failed(f.text)
        case .success(let v): state = .ready(Self.listing(v))
        }
    }

    func openPrefs(_ name: String) async {
        let g = await beginDetail(name)
        let r = DeviceToolCall.outcome(await hub.call("ccm:appdata-prefs-read", [.string(id), .string(pkg), .string(name)]))
        guard g == detailGen else { return }
        switch r {
        case .failure(let f): detail = .failed(f.text)
        case .success(let v): detail = .ready(AppDataDetail(name: name, kind: .prefs(Self.prefs(v), hasOriginal: v.flag("hasOriginal"))))
        }
    }

    func openDb(_ name: String) async {
        let g = await beginDetail(name)
        let r = DeviceToolCall.outcome(await hub.call("ccm:appdata-db-open", [.string(id), .string(pkg), .string(name)]))
        guard g == detailGen else {
            if case .success(let v) = r, let h = v["handle"]?.string { _ = await hub.call("ccm:appdata-db-close", [.string(h)]) }
            return
        }
        switch r {
        case .failure(let f): detail = .failed(f.text)
        case .success(let v):
            let handle = v.text("handle")
            detail = .ready(AppDataDetail(name: name, kind: .db(handle: handle, tables: Self.tables(v), walFrames: ToolInt.count(v.num("walFrames")))))
        }
    }

    func reopen() async {
        guard let name = openName, let l = state.value else { return }
        if l.prefs.contains(where: { $0.name == name }) { await openPrefs(name) } else { await openDb(name) }
    }

    func closeDetail() async {
        detailGen += 1
        edit = PrefEditState()
        dbView = DbViewState()
        if case .ready(let d) = detail, case .db(let handle, _, _) = d.kind {
            _ = await hub.call("ccm:appdata-db-close", [.string(handle)])
        }
        detail = .idle
        openName = nil
    }

    public func end() async {
        gen += 1
        await closeDetail()
    }

    private func beginDetail(_ name: String) async -> Int {
        await closeDetail()
        detailGen += 1
        openName = name
        detail = .loading
        return detailGen
    }

    static func listing(_ v: JSONValue) -> AppDataListing {
        func files(_ k: String) -> [AppDataFile] {
            v.objects(k).map { AppDataFile(name: $0.text("name"), size: $0.optNum("size"), wal: $0.flag("wal")) }
        }
        return AppDataListing(pkg: v.text("pkg"), databases: files("databases"), prefs: files("prefs"), skipped: ToolInt.count(v.num("skipped")))
    }

    static func prefs(_ v: JSONValue) -> [PrefEntry] {
        v.objects("entries").map { e in
            let raw = e["value"]
            let text: String
            if let list = raw?.array {
                text = list.compactMap(\.string).joined(separator: ", ")
            } else if let s = raw?.string {
                text = s
            } else {
                text = ""
            }
            return PrefEntry(key: e.text("key"), type: e.text("type"), value: text, raw: raw ?? .null)
        }
    }

    static func tables(_ v: JSONValue) -> [DbTable] {
        v.objects("tables").map { DbTable(name: $0.text("name"), type: $0.text("type"), rows: $0.optNum("rows")) }
    }
}
