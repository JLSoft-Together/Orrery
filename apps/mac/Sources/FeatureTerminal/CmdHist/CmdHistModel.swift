import Foundation
import Observation
import OrreryBridge

@MainActor
@Observable
public final class CmdHistModel {
    public enum Phase: Equatable, Sendable {
        case idle, loading, ready, noProject
        case failed(String)
    }

    public var query = "" {
        didSet { if query != oldValue { selected = 0; armed = nil } }
    }
    public private(set) var selected = 0 {
        didSet { if selected != oldValue { armed = nil } }
    }
    public private(set) var items: [CmdHistEntry] = []
    public private(set) var phase: Phase = .idle
    public private(set) var armed: String?
    public private(set) var removeFailed = false
    @ObservationIgnored let project: String?
    @ObservationIgnored let fetch: @Sendable (String) async -> Result<JSONValue, ChannelError>
    @ObservationIgnored let mask: @Sendable (String) -> String
    @ObservationIgnored let remover: @Sendable (String, CmdHistEntry) async -> Bool

    public init(
        cwd: String?, mask: @escaping @Sendable (String) -> String = { $0 },
        remove: @escaping @Sendable (String, CmdHistEntry) async -> Bool = { _, _ in true },
        fetch: @escaping @Sendable (String) async -> Result<JSONValue, ChannelError>
    ) {
        project = CmdHistRules.project(cwd)
        self.fetch = fetch
        self.mask = mask
        remover = remove
    }

    public var rows: [CmdHistEntry] { CmdHistRules.filter(items, query: query) }

    public var current: CmdHistEntry? {
        let r = rows
        return r.indices.contains(selected) ? r[selected] : nil
    }

    public func load() async {
        guard let project else {
            phase = .noProject
            return
        }
        phase = .loading
        let reply = await fetch(project)
        guard !Task.isCancelled else { return }
        switch reply {
        case .success(let v):
            items = CmdHistRules.parse(v, mask: mask)
            phase = .ready
        case .failure(let e):
            items = []
            phase = .failed(e.key)
        }
    }

    public func move(_ delta: Int) {
        let n = rows.count
        guard n > 0 else { return }
        selected = ((selected + delta) % n + n) % n
    }

    public func select(_ i: Int) { selected = i }

    public func requestRemove(_ e: CmdHistEntry) {
        removeFailed = false
        if armed == e.id {
            Task { await remove(e) }
        } else {
            armed = e.id
        }
    }

    public func disarm() { armed = nil }

    public func remove(_ e: CmdHistEntry) async {
        guard let project, let index = items.firstIndex(where: { $0.id == e.id }) else { return }
        armed = nil
        items.remove(at: index)
        selected = min(selected, max(0, rows.count - 1))
        let ok = await remover(project, e)
        if !ok {
            if !items.contains(where: { $0.id == e.id }) { items.insert(e, at: min(index, items.count)) }
            removeFailed = true
        }
    }
}
