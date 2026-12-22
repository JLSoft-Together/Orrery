import Foundation
import Observation
import OrreryBridge

public struct HandoffFile: Sendable, Equatable, Identifiable {
    public var name: String
    public var modifiedAt: Double
    public var bytes: Int

    public var id: String { name }

    static func parse(_ v: JSONValue) -> [HandoffFile] {
        (v.array ?? []).compactMap { f in
            guard let name = f["name"]?.string else { return nil }
            return HandoffFile(name: name, modifiedAt: f["modifiedAt"]?.number ?? 0, bytes: f["bytes"]?.int ?? 0)
        }
    }
}

public enum PromptNote: Sendable, Equatable {
    case exported(Int)
    case imported(added: Int, skipped: Int)
    case duplicates(Int)
    case invalid
    case failed(ToolFail)
}

@MainActor
@Observable
public final class HandoffModel {
    public let root: String
    public private(set) var files: ToolState<[HandoffFile]> = .loading
    public private(set) var selected: String?
    public private(set) var preview: ToolState<[String]>?
    public private(set) var note: PromptNote?
    public private(set) var transferring = false
    @ObservationIgnored private let hub: ChannelHub
    @ObservationIgnored private var seq = 0
    @ObservationIgnored private var previewSeq = 0
    @ObservationIgnored private var epoch = 0
    @ObservationIgnored private var pending: PromptImport?

    public init(root: String, hub: ChannelHub) {
        self.root = root
        self.hub = hub
    }

    public func load() async {
        seq += 1
        let mine = seq
        if files.value == nil { files = .loading }
        let reply = await hub.call("ccm:handoff-list", [.string(root)])
        guard mine == seq else { return }
        switch reply {
        case .success(let v) where v.array != nil: files = .ready(HandoffFile.parse(v))
        case .success: files = .failed(ToolFail(code: "failed"))
        case .failure(let e): files = .failed(ToolFail(e))
        }
    }

    public func open(_ name: String) async {
        previewSeq += 1
        let mine = previewSeq
        selected = name
        preview = .loading
        let reply = await hub.call("ccm:handoff-preview", [.string(root), .string(name)])
        guard mine == previewSeq else { return }
        preview = .from(reply) { v in (v["lines"]?.texts ?? []).map(AgentMask.mask) }
    }

    public func export(_ store: PromptStore) async {
        guard !transferring else { return }
        transferring = true
        defer { transferring = false }
        note = nil
        await store.load()
        let reply = await hub.call("ccm:prompts-export", [.string(PromptTransfer.exportText(store.items))])
        if let f = ToolFail.of(reply) {
            if !f.silent { note = .failed(f) }
        } else if case .success(let v) = reply {
            note = .exported(v["count"]?.int ?? store.items.count)
        }
    }

    public func importFile(_ store: PromptStore) async {
        guard !transferring else { return }
        transferring = true
        defer { transferring = false }
        note = nil
        pending = nil
        let mine = epoch
        let reply = await hub.call("ccm:prompts-import")
        guard mine == epoch else { return }
        if let f = ToolFail.of(reply) {
            if !f.silent { note = .failed(f) }
            return
        }
        guard case .success(let v) = reply, let data = v["data"], let parsed = PromptTransfer.parse(data) else {
            note = .invalid
            return
        }
        await store.load()
        guard mine == epoch else { return }
        let plan = PromptImport(drafts: parsed.drafts, skipped: parsed.skipped)
        let twins = plan.twins(in: store.items)
        if twins > 0 {
            pending = plan
            note = .duplicates(twins)
        } else {
            await apply(plan, .both, store)
        }
    }

    public func resolveImport(_ mode: DupMode, _ store: PromptStore) async {
        guard !transferring, let plan = pending else { return }
        pending = nil
        transferring = true
        defer { transferring = false }
        note = nil
        await apply(plan, mode, store)
    }

    public func cancelImport() {
        guard !transferring else { return }
        pending = nil
        note = nil
    }

    public func closing() {
        epoch += 1
        pending = nil
        note = nil
    }

    private func apply(_ plan: PromptImport, _ mode: DupMode, _ store: PromptStore) async {
        let mine = epoch
        var added = 0
        var skipped = plan.skipped
        for step in plan.steps(in: store.items, mode: mode) {
            if let draft = step.draft, await store.save(draft, id: step.replace) == nil {
                added += 1
            } else {
                skipped += 1
            }
        }
        if mine == epoch { note = .imported(added: added, skipped: skipped) }
    }
}
