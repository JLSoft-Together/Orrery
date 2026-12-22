import Foundation
import Observation
import OrreryBridge

public struct ScriptItem: Equatable, Sendable, Identifiable {
    public var id: String
    public var name: String
    public var run: String
    public var detail: String
    public var file: String?

    public var pastable: Bool { !run.contains("\n") && !run.contains("\r") }
}

public struct ScriptGroup: Equatable, Sendable, Identifiable {
    public var id: Int
    public var source: String
    public var items: [ScriptItem]
}

@MainActor
@Observable
public final class ScriptsModel {
    public let root: String
    public private(set) var groups: Load<[ScriptGroup]> = .idle
    public private(set) var note: String?
    @ObservationIgnored private let hub: ChannelHub
    @ObservationIgnored private var generation = 0

    public init(hub: ChannelHub, root: String) {
        self.hub = hub
        self.root = root
    }

    static func parse(_ v: JSONValue) -> [ScriptGroup] {
        v.objects("groups").enumerated().map { i, g in
            let file = g.opt("file")
            let items = g.objects("items").enumerated().compactMap { j, s -> ScriptItem? in
                guard let name = s.opt("name"), let run = s.opt("run") else { return nil }
                return ScriptItem(id: "\(i):\(j)", name: name, run: run, detail: s.text("detail"), file: file)
            }
            return ScriptGroup(id: i, source: g.text("source"), items: items)
        }
    }

    public var total: Int { (groups.value ?? []).reduce(0) { $0 + $1.items.count } }

    public func load() async {
        generation += 1
        let mine = generation
        groups = .loading
        note = nil
        let r = await hub.call("ccm:scripts", [.string(root)])
        guard mine == generation else { return }
        groups = Load.from(r, Self.parse)
    }

    public func paste(_ item: ScriptItem, _ send: (String) -> Void) {
        guard item.pastable else {
            note = RunText.t("run.scripts.multiline")
            return
        }
        send(item.run)
    }

    public func openPath(_ item: ScriptItem) -> String? {
        item.file.map { RunText.join(root, $0) }
    }
}
