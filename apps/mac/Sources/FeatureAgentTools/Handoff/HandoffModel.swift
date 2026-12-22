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
        let reply = await hub.call("ccm:prompts-import")
        if let f = ToolFail.of(reply) {
            if !f.silent { note = .failed(f) }
            return
        }
        guard case .success(let v) = reply, let data = v["data"], let parsed = PromptTransfer.parse(data) else {
            note = .invalid
            return
        }
        await store.load()
        var added = 0
        var skipped = parsed.skipped
        for draft in parsed.drafts {
            if store.items.contains(where: { $0.title == draft.title && $0.body == draft.body && $0.scope == draft.scope }) {
                skipped += 1
            } else if await store.save(draft) == nil {
                added += 1
            } else {
                skipped += 1
            }
        }
        note = .imported(added: added, skipped: skipped)
    }
}
