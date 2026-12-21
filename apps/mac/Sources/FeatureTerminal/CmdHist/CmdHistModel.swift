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
        didSet { if query != oldValue { selected = 0 } }
    }
    public private(set) var selected = 0
    public private(set) var items: [CmdHistEntry] = []
    public private(set) var phase: Phase = .idle
    @ObservationIgnored let project: String?
    @ObservationIgnored let fetch: @Sendable (String) async -> Result<JSONValue, ChannelError>
    @ObservationIgnored let mask: @Sendable (String) -> String

    public init(
        cwd: String?, mask: @escaping @Sendable (String) -> String = { $0 },
        fetch: @escaping @Sendable (String) async -> Result<JSONValue, ChannelError>
    ) {
        project = CmdHistRules.project(cwd)
        self.fetch = fetch
        self.mask = mask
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
}
