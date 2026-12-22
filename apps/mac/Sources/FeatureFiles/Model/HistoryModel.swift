import Foundation
import OrreryBridge

public struct FileVersion: Sendable, Equatable, Identifiable {
    public var id: String
    public var time: Double
    public var size: Double
}

public struct HistoryState: Equatable {
    public var path: String
    public var versions: [FileVersion] = []
    public var loading = true
    public var error: String?
    public var picked: String?
    public var compare: DraftCompare?
    public var text: String?
    public var current: EditorDiskView?
    public var confirm = false
    public var restoring = false
    public var note: String?

    public var pickedVersion: FileVersion? { versions.first { $0.id == picked } }

    public var restorable: Bool {
        guard let current, current.kind == "text", !current.invalidUtf8, let text else { return false }
        return !restoring && HistoryState.plain(text) != HistoryState.plain(current.text)
    }

    static func plain(_ s: String) -> String { s.replacingOccurrences(of: "\r\n", with: "\n") }

    static func keepingLineEndings(_ text: String, like current: String) -> String {
        current.contains("\r\n") ? plain(text).replacingOccurrences(of: "\n", with: "\r\n") : plain(text)
    }
}

extension FilesModel {
    public var canShowHistory: Bool { desk != nil && openPath != nil && edit == nil && history == nil }

    public func openHistory() async {
        guard desk != nil, let path = openPath else { return }
        history = HistoryState(path: path)
        await loadHistory()
    }

    public func closeHistory() {
        guard history?.restoring != true else { return }
        historyToken += 1
        history = nil
    }

    public func loadHistory() async {
        guard let desk, var h = history else { return }
        historyToken += 1
        let mine = historyToken
        h.loading = true
        h.error = nil
        h.compare = nil
        h.text = nil
        h.confirm = false
        history = h
        let list = await desk.hub.call("ccm:lh-list", [.string(h.path)])
        let read = await desk.hub.call("ccm:read-file", [.string(h.path)])
        guard mine == historyToken, var now = history else { return }
        now.loading = false
        if case .success(let v) = read { now.current = EditorDiskView.parse(v) }
        if case .success(let v) = list, v["ok"]?.bool == true {
            now.versions = v["versions"]?.array?.compactMap { x in
                x["id"]?.string.map { FileVersion(id: $0, time: x["time"]?.number ?? 0, size: x["size"]?.number ?? 0) }
            } ?? []
            if !now.versions.contains(where: { $0.id == now.picked }) { now.picked = now.versions.first?.id }
        } else {
            now.versions = []
            now.picked = nil
            now.error = Self.historyError(list)
        }
        history = now
        if let id = now.picked { await pickVersion(id) }
    }

    public func pickVersion(_ id: String) async {
        guard let desk, var h = history, h.versions.contains(where: { $0.id == id }) else { return }
        historyToken += 1
        let mine = historyToken
        h.picked = id
        h.compare = .loading
        h.text = nil
        h.confirm = false
        history = h
        let reply = await desk.hub.call("ccm:lh-read", [.object(["path": .string(h.path), "id": .string(id)])])
        guard mine == historyToken, var now = history else { return }
        guard case .success(let v) = reply, v["ok"]?.bool == true, let text = v["text"]?.string else {
            now.compare = .failed
            now.note = Self.historyError(reply)
            history = now
            return
        }
        now.note = nil
        now.text = text
        guard let current = now.current, current.kind == "text" else {
            now.compare = .failed
            now.note = "files.m2.history.err.current"
            history = now
            return
        }
        history = now
        let diff = await Task.detached(priority: .userInitiated) {
            FileRules.draftDiff(disk: HistoryState.plain(current.text), draft: HistoryState.plain(text))
        }.value
        guard mine == historyToken else { return }
        history?.compare = diff.identical ? .same : .ready(diff)
    }

    static func historyError(_ reply: Result<JSONValue, ChannelError>) -> String {
        guard case .success(let v) = reply else { return "files.m2.history.err.failed" }
        return switch v["error"]?.string {
        case "denied": "files.m2.history.err.denied"
        case "missing": "files.m2.history.err.missing"
        default: "files.m2.history.err.failed"
        }
    }

    public func askRestore() {
        guard let h = history, h.restorable else { return }
        if desk?.unsaved(under: h.path) == true {
            history?.note = "files.m2.history.restore.unsaved"
            return
        }
        history?.note = nil
        history?.confirm = true
    }

    public func cancelRestore() {
        history?.confirm = false
    }

    public func confirmRestore() async {
        guard let desk, let h = history, h.confirm, h.restorable, let current = h.current, let text = h.text else { return }
        history?.confirm = false
        if desk.unsaved(under: h.path) {
            history?.note = "files.m2.history.restore.unsaved"
            return
        }
        history?.restoring = true
        let args: [String: JSONValue] = [
            "path": .string(h.path), "text": .string(HistoryState.keepingLineEndings(text, like: current.text)),
            "expectedMtime": .number(current.mtimeMs), "requireHistory": .bool(true),
        ]
        let outcome = SaveOutcome.parse(await desk.hub.call("ccm:file-write", [.object(args)]))
        guard history?.path == h.path else { return }
        history?.restoring = false
        let note = switch outcome {
        case .saved: "files.m2.history.restore.done"
        case .conflict: "files.m2.history.restore.changed"
        case .failed: "files.m2.history.restore.failed"
        }
        await loadHistory()
        history?.note = note
        if case .saved = outcome, openPath == h.path { await open(h.path) }
    }
}
