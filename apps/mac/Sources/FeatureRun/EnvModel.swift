import Foundation
import Observation
import OrreryBridge

public struct EnvKeyRow: Equatable, Sendable, Identifiable {
    public var file: String
    public var key: String
    public var status: String
    public var line: Int?

    public var id: String { file + "\u{1f}" + key }
    public var revealable: Bool { status == "ok" || status == "extra" }
}

public struct EnvFileRows: Equatable, Sendable, Identifiable {
    public var name: String
    public var error: String?
    public var rows: [EnvKeyRow]
    public var id: String { name }
}

@MainActor
@Observable
public final class EnvModel: CustomReflectable {
    public static let mask = SecretMask.hidden

    public let root: String
    public private(set) var files: Load<[EnvFileRows]> = .idle
    public private(set) var template: String?
    public private(set) var error: String?
    private var shownId: String?
    private var shownValue: String?
    @ObservationIgnored private let hub: ChannelHub
    @ObservationIgnored private var generation = 0
    @ObservationIgnored private var revealToken = 0

    public init(hub: ChannelHub, root: String) {
        self.hub = hub
        self.root = root
    }

    nonisolated public var customMirror: Mirror { Mirror(self, children: [:]) }

    static func parse(_ v: JSONValue) -> [EnvFileRows] {
        v.objects("files").map { f in
            let name = f.text("name")
            let rows = f.objects("rows").map { EnvKeyRow(file: name, key: $0.text("key"), status: $0.opt("status") ?? "ok", line: $0.optNum("line").map { Int($0) }) }
            return EnvFileRows(name: name, error: f.opt("error"), rows: rows)
        }
    }

    public func value(_ row: EnvKeyRow) -> String? {
        shownId == row.id ? shownValue : nil
    }

    public func display(_ row: EnvKeyRow) -> String {
        if row.status == "missing" { return RunText.t("run.envf.notSet") }
        if let v = value(row) { return v }
        return row.status == "empty" ? "" : Self.mask
    }

    public func count(_ status: String) -> Int {
        (files.value ?? []).flatMap(\.rows).filter { $0.status == status }.count
    }

    public var missing: [(file: String, key: String)] {
        (files.value ?? []).flatMap { f in f.rows.filter { $0.status == "missing" }.map { (f.name, $0.key) } }
    }

    public var prompt: String? {
        let list = missing.map { "\($0.key) (\($0.file))" }.joined(separator: ", ")
        return list.isEmpty ? nil : RunText.t("run.envf.prompt", ["keys": list, "template": template ?? ""])
    }

    public func forget() {
        revealToken += 1
        shownId = nil
        shownValue = nil
    }

    public func load() async {
        generation += 1
        let mine = generation
        forget()
        files = .loading
        error = nil
        let r = await hub.call("ccm:env-check", [.string(root)])
        guard mine == generation else { return }
        switch r {
        case .success(let v) where v.flag("ok"):
            template = v["template"]?.opt("name")
            files = .ready(Self.parse(v))
        case .success(let v):
            error = RunText.t("run.envf.failed", ["error": v.opt("error") ?? "failed"])
            files = .ready([])
        case .failure(let e):
            files = .failed(e)
        }
    }

    public func reveal(_ row: EnvKeyRow) async {
        guard row.revealable else { return }
        forget()
        let mine = revealToken
        let r = await hub.call("ccm:env-reveal", [.object(["root": .string(root), "file": .string(row.file), "key": .string(row.key)])])
        guard mine == revealToken else { return }
        switch r {
        case .success(let v) where v.flag("ok") && v.opt("value") != nil:
            shownId = row.id
            shownValue = v.opt("value")
        case .success(let v):
            error = RunText.t("run.envf.failed", ["error": v.opt("error") ?? "failed"])
        case .failure(let e):
            error = e.shown
        }
    }
}
