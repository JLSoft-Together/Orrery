import Foundation
import OrreryBridge

@MainActor
public final class EditorDesk {
    private struct Slot {
        weak var model: FilesModel?
    }

    private struct Report: Equatable {
        var files: [JSONValue]
        var auto: Bool
    }

    public let hub: ChannelHub
    public var autoSave: () -> AutoSavePrefs
    public let drafts: DraftCenter
    var draftDeadline: Duration = .milliseconds(800)
    var reportRetry: Duration = .seconds(1)
    private var slots: [Slot] = []
    private var sent: Report?
    private var busy = false
    private var failed = false
    private var retry: Task<Void, Never>?
    private var flushes: [Int: CheckedContinuation<Bool, Never>] = [:]
    private var flushSeq = 0

    public init(hub: ChannelHub, autoSave: @escaping () -> AutoSavePrefs = { AutoSavePrefs() }) {
        self.hub = hub
        self.autoSave = autoSave
        drafts = DraftCenter(hub: hub)
        drafts.queue.liveOwners = { [weak self] in self?.edits.map(\.draft.owner) ?? [] }
        hub.listen { [weak self] event in self?.received(event) }
    }

    func register(_ model: FilesModel) {
        slots.removeAll { $0.model == nil }
        slots.append(Slot(model: model))
    }

    private var edits: [FileEdit] { slots.compactMap { $0.model?.edit } }

    private var dirty: [FileEdit] { edits.filter(\.isDirty) }

    public var dirtyCount: Int { dirty.count }

    public var marks: [String: UInt64] {
        var out: [String: UInt64] = [:]
        for (i, slot) in slots.enumerated() {
            if let e = slot.model?.edit, e.isDirty { out["\(i)|\(e.path)"] = e.state.revision }
        }
        return out
    }

    private func received(_ event: ChannelEvent) {
        switch event.name {
        case ChannelEventBridge.editorSaveAllEvent: saveAll(event.payload)
        case ChannelEventBridge.editorDraftFlushEvent: flushDrafts(event.payload)
        case ChannelEventBridge.previewChangedEvent:
            for slot in slots { slot.model?.diskChanged(event.payload) }
        default: break
        }
    }

    private func reply(_ id: JSONValue, _ ok: Bool) {
        Task { _ = await hub.call("ccm:editor-save-reply", [id, .bool(ok)]) }
    }

    private func saveAll(_ id: JSONValue) {
        let targets = dirty
        guard !targets.isEmpty else {
            reply(id, true)
            return
        }
        var left = targets.count
        var all = true
        for edit in targets {
            edit.saveThen { [weak self] ok in
                left -= 1
                all = all && ok
                if left == 0 { self?.reply(id, all) }
            }
        }
    }

    private func flushDrafts(_ id: JSONValue) {
        Task { reply(id, await keepDrafts()) }
    }

    public func keepDrafts() async -> Bool {
        let targets = dirty
        guard !targets.isEmpty else { return true }
        let wait = Waiting(targets.count)
        let limit = draftDeadline
        return await withCheckedContinuation { c in
            wait.answer = c
            for edit in targets { edit.keepDraft { wait.one($0) } }
            Task {
                try? await Task.sleep(for: limit)
                wait.finish(false)
            }
        }
    }

    private final class Waiting {
        var answer: CheckedContinuation<Bool, Never>?
        private var left: Int
        private var all = true

        init(_ count: Int) { left = count }

        func one(_ ok: Bool) {
            left -= 1
            all = all && ok
            if left == 0 { finish(all) }
        }

        func finish(_ ok: Bool) {
            answer?.resume(returning: ok)
            answer = nil
        }
    }

    private var models: [FilesModel] { slots.compactMap(\.model) }

    public func unsaved(under path: String) -> Bool {
        let real = { (p: String) in URL(fileURLWithPath: p).resolvingSymlinksInPath().path }
        let base = real(path)
        return dirty.contains { EntryRules.within(real($0.path), base) }
    }

    func dirtyWithin(_ path: String) -> Bool {
        dirty.contains { EntryRules.within($0.path, path) }
    }

    func changed(_ dir: String) async {
        for model in models { await model.folderChanged(dir) }
    }

    func renamed(_ from: String, to: String) async {
        for model in models { await model.entryRenamed(from, to: to) }
    }

    func removed(_ path: String) async {
        for model in models { await model.entryRemoved(path) }
    }

    private func current() -> Report {
        let files = dirty.map { JSONValue.object(["path": .string($0.path), "name": .string($0.name)]) }
        return Report(files: files, auto: autoSave().isOn)
    }

    private func isSettled(_ next: Report) -> Bool {
        sent == next || (sent == nil && !failed && next.files.isEmpty)
    }

    public func report() {
        guard !busy else { return }
        let next = current()
        guard !isSettled(next) else {
            finishFlushes(true)
            return
        }
        sent = next
        busy = true
        failed = false
        Task {
            let reply = await hub.call("ccm:editor-dirty", [.array(next.files), .bool(next.auto)])
            busy = false
            if case .success = reply {
                report()
                return
            }
            sent = nil
            failed = true
            finishFlushes(false)
            if current().files != next.files { report() } else { retryLater() }
        }
    }

    private func retryLater() {
        guard retry == nil else { return }
        retry = Task {
            try? await Task.sleep(for: reportRetry)
            retry = nil
            report()
        }
    }

    public func flush(timeout: Duration = .seconds(2)) async -> Bool {
        report()
        if !busy, isSettled(current()) { return true }
        flushSeq += 1
        let id = flushSeq
        let ok = await withCheckedContinuation { c in
            flushes[id] = c
            Task {
                try? await Task.sleep(for: timeout)
                flushes.removeValue(forKey: id)?.resume(returning: false)
            }
        }
        return ok || dirty.isEmpty
    }

    private func finishFlushes(_ ok: Bool) {
        let all = flushes
        flushes = [:]
        for c in all.values { c.resume(returning: ok) }
    }
}
