import Foundation
import Observation
import OrreryBridge
import OrreryUI

extension ChannelError {
    var shown: String { detail.isEmpty ? L.s(key) : detail }
}

@MainActor
@Observable
public final class RunConfigEditor {
    public enum Pending: Equatable {
        case select(String)
        case create(ConfigKind)
        case reload
        case close
        case delete
    }

    public let root: String
    public private(set) var configs: Load<[RunConfigDraft]> = .idle
    public private(set) var draft: RunConfigDraft?
    public private(set) var baseline: RunConfigDraft?
    public private(set) var revealed: Set<String> = []
    public private(set) var error: String?
    public private(set) var note: String?
    public private(set) var conflict = false
    public private(set) var busy = false
    public var pending: Pending?
    public var envKey = ""
    public var envValue = ""
    public private(set) var editingKey: String?
    @ObservationIgnored public var onClose: () -> Void = {}
    @ObservationIgnored public var onChanged: () async -> Void = {}
    @ObservationIgnored private let hub: ChannelHub
    @ObservationIgnored private var generation = 0

    public init(hub: ChannelHub, root: String) {
        self.hub = hub
        self.root = root
    }

    public var dirty: Bool { draft != baseline }
    public var canSave: Bool { dirty && !busy && !conflict && draft != nil }
    public var canAddEnv: Bool { RunConfigDraft.validEnvKey(envKey.trimmingCharacters(in: .whitespaces)) && draft != nil }

    private func list() async -> Result<[RunConfigDraft], ChannelError> {
        await hub.call("ccm:run-configs", [.string(root)]).map { v in (v.array ?? []).filter { $0.object != nil }.map(RunConfigDraft.init) }
    }

    public func load(select id: String? = nil) async {
        generation += 1
        let mine = generation
        configs = .loading
        error = nil
        let r = await list()
        guard mine == generation else { return }
        switch r {
        case .success(let all):
            configs = .ready(all)
            show(all.first { $0.id == id } ?? all.first)
        case .failure(let e):
            configs = .failed(e)
            show(nil)
        }
    }

    private func show(_ next: RunConfigDraft?) {
        draft = next
        baseline = next
        conflict = false
        note = nil
        revealed = []
        cancelEnv()
    }

    public func select(_ id: String) {
        guard id != draft?.id else { return }
        if dirty { pending = .select(id); return }
        error = nil
        show(configs.value?.first { $0.id == id })
    }

    public func create(_ kind: ConfigKind) {
        if dirty { pending = .create(kind); return }
        error = nil
        show(RunConfigDraft.blank(kind, root: root, name: L.s("m5.cfg.newName")))
        baseline = nil
    }

    public func close() {
        if dirty { pending = .close; return }
        onClose()
    }

    public func reload() {
        if dirty { pending = .reload; return }
        let id = draft?.id
        Task { await load(select: id) }
    }

    public func requestDelete() {
        guard draft?.id != nil, !busy else { return }
        pending = .delete
    }

    public func confirmPending() async {
        guard let p = pending else { return }
        pending = nil
        switch p {
        case .select(let id):
            show(baseline)
            select(id)
        case .create(let kind):
            show(baseline)
            create(kind)
        case .reload:
            await load(select: draft?.id)
        case .close:
            onClose()
        case .delete:
            await delete()
        }
    }

    public func set(_ field: String, _ value: String) {
        draft?[field] = value
        note = nil
        error = nil
    }

    public func toggleReveal(_ key: String) {
        if revealed.remove(key) == nil { revealed.insert(key) }
    }

    public func editEnv(_ key: String) {
        editingKey = key
        envKey = key
        envValue = ""
    }

    public func cancelEnv() {
        editingKey = nil
        envKey = ""
        envValue = ""
    }

    public func applyEnv() {
        let key = envKey.trimmingCharacters(in: .whitespaces)
        guard canAddEnv else { error = L.s("m5.cfg.envBad"); return }
        if editingKey == nil || !envValue.isEmpty { draft?.setEnv(key, envValue) }
        error = nil
        cancelEnv()
    }

    public func removeEnv(_ key: String) {
        draft?.removeEnv(key)
        revealed.remove(key)
    }

    public func save() async {
        guard canSave, let edited = draft?.cleaned else { return }
        if let bad = edited.invalidField {
            error = L.f("m5.cfg.invalid", L.s("m5.cfg.f.\(bad)"))
            return
        }
        busy = true
        error = nil
        note = nil
        defer { busy = false }
        let mine = generation
        if let id = edited.id {
            let fresh = await list()
            guard mine == generation else { return }
            switch fresh {
            case .failure(let e):
                error = e.shown
                return
            case .success(let all):
                configs = .ready(all)
                if all.first(where: { $0.id == id }) != baseline {
                    conflict = true
                    return
                }
            }
        }
        let r = await hub.call("ccm:run-config-save", [.string(root), edited.json])
        guard mine == generation else { return }
        switch r {
        case .success(let v) where v.object != nil:
            let saved = RunConfigDraft(v)
            var all = configs.value ?? []
            if let i = all.firstIndex(where: { $0.id == saved.id }) { all[i] = saved } else { all.append(saved) }
            configs = .ready(all)
            show(saved)
            note = L.s("m5.cfg.saved")
            await onChanged()
        case .success:
            error = L.s("m5.cfg.saveFailed")
        case .failure(let e):
            error = e.shown
        }
    }

    private func delete() async {
        guard let id = draft?.id, !busy else { return }
        busy = true
        defer { busy = false }
        let mine = generation
        let r = await hub.call("ccm:run-config-delete", [.string(root), .string(id)])
        guard mine == generation else { return }
        switch r {
        case .success(let v) where v.bool == true:
            await load()
            await onChanged()
        case .success:
            error = L.s("m5.cfg.deleteFailed")
        case .failure(let e):
            error = e.shown
        }
    }
}

@MainActor
@Observable
public final class RunImportModel {
    public let root: String
    public private(set) var items: Load<[ImportCandidate]> = .idle
    public private(set) var picked: Set<String> = []
    public private(set) var note: String?
    public private(set) var error: String?
    public private(set) var busy = false
    @ObservationIgnored public var onChanged: () async -> Void = {}
    @ObservationIgnored private let hub: ChannelHub
    @ObservationIgnored private var generation = 0

    public init(hub: ChannelHub, root: String) {
        self.hub = hub
        self.root = root
    }

    public var canImport: Bool { !picked.isEmpty && !busy }

    public func scan() async {
        generation += 1
        let mine = generation
        items = .loading
        picked = []
        error = nil
        let have = await hub.call("ccm:run-configs", [.string(root)])
        guard mine == generation else { return }
        let found = await hub.call("ccm:run-config-import", [.string(root), .string("scan")])
        guard mine == generation else { return }
        switch (have, found) {
        case (.success(let h), .success(let f)):
            items = .ready(ImportCandidate.classify(found: drafts(f), have: drafts(h)))
        case (.failure(let e), _), (_, .failure(let e)):
            items = .failed(e)
        }
    }

    private func drafts(_ v: JSONValue) -> [RunConfigDraft] {
        (v.array ?? []).filter { $0.object != nil }.map(RunConfigDraft.init)
    }

    public func toggle(_ id: String) {
        guard items.value?.contains(where: { $0.id == id && !$0.imported }) == true else { return }
        if picked.remove(id) == nil { picked.insert(id) }
    }

    public func importPicked() async {
        guard canImport else { return }
        busy = true
        defer { busy = false }
        note = nil
        let mine = generation
        let ids = picked.sorted().map(JSONValue.string)
        let r = await hub.call("ccm:run-config-import", [.string(root), .array(ids)])
        guard mine == generation else { return }
        switch r {
        case .success(let v):
            let n = v.array?.count ?? 0
            let message = n == 0 ? L.s("m5.imp.none") : L.f("m5.imp.done", n)
            await scan()
            note = message
            await onChanged()
        case .failure(let e):
            error = e.shown
        }
    }
}
