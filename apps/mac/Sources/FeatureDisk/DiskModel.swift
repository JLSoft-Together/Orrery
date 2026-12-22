import Foundation
import Observation
import OrreryBridge

public enum DiskMode: String, Sendable, CaseIterable {
    case list, map, sun
}

@MainActor
@Observable
public final class DiskModel {
    public static let childLimit = 500
    public static let minQuery = 2

    public let hub: ChannelHub
    public private(set) var volumes: Load<[DiskVolume]> = .idle
    public private(set) var status: Load<DiskStatus> = .idle
    public private(set) var path: String?
    public private(set) var children: Load<DiskChildren> = .idle
    public private(set) var selected: Set<String> = []
    public var mode: DiskMode = .list {
        didSet { if mode == .sun { Task { await loadSunKids() } } }
    }
    var sunKids: [String: [DiskEntry]] = [:]
    @ObservationIgnored var sunLoading: Set<String> = []
    @ObservationIgnored var sunEpoch = 0
    public var query = ""
    public private(set) var results: Load<DiskSearchResult> = .idle
    public private(set) var progress: DiskProgress?
    public private(set) var busy = false
    public private(set) var notice: String?
    public private(set) var note: ToolNotice?
    public let tools: DiskTools
    public let outcome = DiskOutcome()
    @ObservationIgnored private var listener: UUID?

    public init(hub: ChannelHub) {
        self.hub = hub
        self.tools = DiskTools(hub: hub)
    }

    public var unavailable: ChannelError? {
        guard let e = volumes.error else { return nil }
        switch e {
        case .offline, .notPorted: return e
        case .failed, .api: return nil
        }
    }

    public var available: Bool { unavailable == nil }
    public var searching: Bool { query.trimmingCharacters(in: .whitespaces).count >= Self.minQuery }
    public var scanning: Bool { progress != nil }
    public var canScan: Bool { available && path != nil && !scanning }
    public var canDelete: Bool { available && !selected.isEmpty && !busy }
    public var crumbs: [Crumb] { path.map(DiskPath.breadcrumbs) ?? [] }

    public func start() {
        guard listener == nil else { return }
        listener = hub.listen { [weak self] ev in self?.handle(ev) }
    }

    public func stop() {
        if let listener { hub.unlisten(listener) }
        listener = nil
    }

    public func reload() async {
        start()
        volumes = .loading
        async let vols = hub.call("ccm:diskmap-volumes", [])
        async let stat = hub.call("ccm:diskmap-status", [])
        let (v, s) = await (vols, stat)
        volumes = Load.from(v) { DiskDTO.volumes($0).filter { !$0.isSystem } }
        status = Load.from(s, DiskDTO.status)
        if let p = path {
            await open(p)
        } else if let first = volumes.value?.first {
            await open(first.mount)
        }
    }

    public func open(_ target: String, keepSelection: Bool = false) async {
        path = target
        children = .loading
        dropSunKids()
        if !keepSelection { selected = [] }
        let reply = await hub.call("ccm:diskmap-children", DiskDTO.childrenArgs(path: target, limit: Self.childLimit))
        guard path == target else { return }
        switch reply {
        case .success(let v): children = .ready(DiskDTO.children(v) ?? DiskChildren())
        case .failure(let e): children = .failed(e)
        }
        await loadSunKids()
    }

    public func up() async {
        guard let p = path, let parent = DiskPath.parent(p) else { return }
        await open(parent)
    }

    public func toggle(_ p: String) {
        if !selected.insert(p).inserted { selected.remove(p) }
    }

    public func clearSelection() {
        selected = []
    }

    public func search() async {
        let q = query.trimmingCharacters(in: .whitespaces)
        guard q.count >= Self.minQuery else {
            results = .idle
            return
        }
        results = .loading
        let reply = await hub.call("ccm:diskmap-search", DiskDTO.searchArgs(query: q))
        guard query.trimmingCharacters(in: .whitespaces) == q else { return }
        results = Load.from(reply, DiskDTO.search)
    }

    public func scan() async {
        guard canScan, let root = path else { return }
        progress = DiskProgress()
        notice = nil
        switch await hub.call("ccm:diskmap-scan", DiskDTO.scanArgs(roots: [root])) {
        case .success(let v):
            let s = DiskDTO.scanStarted(v)
            if s.started == false, let e = s.error {
                progress = nil
                notice = e
            }
        case .failure(let e):
            progress = nil
            notice = e.detail.isEmpty ? nil : e.detail
        }
    }

    public func cancelScan() async {
        _ = await hub.call("ccm:diskmap-cancel", [])
    }

    public func delete(permanent: Bool) async {
        guard canDelete else { return }
        let visible = searching ? results.value?.items : children.value?.items
        var shown = Set((visible ?? []).map(\.path))
        if !searching, mode == .sun { shown.formUnion(sunItems.map(\.entry.path)) }
        guard selected.isSubset(of: shown) else {
            selected.formIntersection(shown)
            note = .listChanged
            return
        }
        let paths = selected.sorted()
        busy = true
        note = nil
        outcome.clear()
        let (done, result) = outcome.apply(await hub.call("ccm:diskmap-delete", DiskDTO.deleteArgs(paths: paths, permanent: permanent)))
        busy = false
        note = result
        selected.subtract(done)
        if outcome.result != nil, let cur = path { await open(cur, keepSelection: true) }
    }

    public func reveal(_ p: String) async {
        guard available else { return }
        _ = await hub.call("ccm:diskmap-reveal", [.string(p)])
    }

    func handle(_ ev: ChannelEvent) {
        let name = ev.name.hasPrefix("ccm:") ? String(ev.name.dropFirst(4)) : ev.name
        switch name {
        case "diskmap-progress":
            progress = DiskDTO.progress(ev.payload)
        case "diskmap-done":
            progress = nil
            let done = DiskDTO.done(ev.payload)
            notice = done.error
            if let p = path { Task { await open(p) } }
        case "diskmap-status":
            status = .ready(DiskDTO.status(ev.payload))
        default:
            break
        }
    }
}
