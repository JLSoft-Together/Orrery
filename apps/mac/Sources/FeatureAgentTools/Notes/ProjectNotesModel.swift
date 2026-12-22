import Foundation
import Observation
import OrreryBridge

@MainActor
@Observable
public final class ProjectNotesModel {
    public static let maxBytes = 200_000
    public let root: String
    public var draft = ""
    public private(set) var base = ""
    public private(set) var disk = ""
    public private(set) var loaded = false
    public private(set) var conflict = false
    public private(set) var saving = false
    public private(set) var fail: ToolFail?
    public var confirm: Confirm?
    @ObservationIgnored private let hub: ChannelHub
    @ObservationIgnored private var seq = 0

    public enum Confirm: Sendable, Equatable {
        case overwrite, reload
    }

    public init(root: String, hub: ChannelHub) {
        self.root = root
        self.hub = hub
    }

    public var dirty: Bool { loaded && draft != base }
    public var tooLarge: Bool { draft.utf8.count > Self.maxBytes }
    public var canSave: Bool { dirty && !conflict && !saving && !tooLarge }

    private func read() async -> Result<String, ToolFail> {
        let reply = await hub.call("ccm:notes-read", [.string(root)])
        if let f = ToolFail.of(reply) { return .failure(f) }
        guard case .success(let v) = reply, let text = v["text"]?.string else { return .failure(ToolFail(code: "failed")) }
        return .success(text)
    }

    public func refresh() async {
        guard !saving else { return }
        seq += 1
        let mine = seq
        let result = await read()
        guard mine == seq, !saving else { return }
        switch result {
        case .failure(let f):
            fail = f
        case .success(let text):
            fail = nil
            adopt(text)
        }
    }

    private func adopt(_ text: String) {
        disk = text
        if !loaded || draft == base || draft == text {
            draft = text
            base = text
            loaded = true
            conflict = false
        } else {
            conflict = text != base
        }
    }

    public func save() async {
        guard canSave else { return }
        await write(expecting: base)
    }

    public func askOverwrite() {
        if conflict { confirm = .overwrite }
    }

    public func askReload() {
        if dirty { confirm = .reload } else { Task { await refresh() } }
    }

    public func confirmed() async {
        let what = confirm
        confirm = nil
        switch what {
        case .overwrite:
            guard conflict, !saving, !tooLarge else { return }
            await write(expecting: disk)
        case .reload:
            draft = base
            await refresh()
        case nil:
            break
        }
    }

    private func write(expecting: String) async {
        saving = true
        seq += 1
        defer { saving = false }
        let text = draft
        switch await read() {
        case .failure(let f):
            fail = f
            return
        case .success(let now):
            if now != expecting && now != text {
                disk = now
                conflict = true
                return
            }
        }
        let reply = await hub.call("ccm:notes-write", [.object(["root": .string(root), "text": .string(text)])])
        if let f = ToolFail.of(reply) {
            fail = f
            return
        }
        base = text
        disk = text
        conflict = false
        fail = nil
    }
}
