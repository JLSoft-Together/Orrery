import Foundation
import OrreryBridge
import OrreryUI

struct TransferProgress: Equatable {
    var transfer: String
    var name: String
    var push: Bool
    var done: Double = 0
    var total: Double?
    var index = 0
    var count = 1

    var fraction: Double? {
        guard let total, total > 0 else { return nil }
        return min(1, done / total)
    }
}

enum TransferRules {
    static let pushMax = 20

    static func newId() -> String {
        String((0..<16).map { _ in "0123456789abcdef".randomElement() ?? "0" })
    }

    static func dropPaths(_ urls: [URL]) -> [String] {
        urls.filter(\.isFileURL).map(\.path).filter { $0.hasPrefix("/") && !$0.contains("\0") && $0.count <= 4096 }
    }

    static func progress(_ v: JSONValue, current: TransferProgress) -> TransferProgress? {
        guard v.text("transfer") == current.transfer else { return nil }
        var p = current
        p.name = v.text("name").isEmpty ? current.name : v.text("name")
        p.done = max(0, v.num("done"))
        p.total = v.optNum("total")
        p.index = ToolInt.count(v.num("index"))
        p.count = max(1, ToolInt.count(v.num("count")))
        return p
    }
}

extension DeviceFilesModel {
    func listen() {
        guard listener == nil else { return }
        listener = hub.listen { [weak self] ev in self?.handle(ev) }
    }

    public func end() {
        if let l = listener { hub.unlisten(l) }
        listener = nil
        guard let t = transfer else { return }
        let hub = hub
        Task { _ = await hub.call("ccm:devfs-cancel", [.string(t.transfer)]) }
    }

    func handle(_ ev: ChannelEvent) {
        guard ev.name == "ccm:devfs-progress", let cur = transfer, let next = TransferRules.progress(ev.payload, current: cur) else { return }
        transfer = next
    }

    func cancelTransfer() async {
        guard let t = transfer else { return }
        _ = await hub.call("ccm:devfs-cancel", [.string(t.transfer)])
    }

    func canPull(_ e: FsEntry) -> Bool {
        guard writable, !working, let l = listed else { return false }
        return e.kind == "file" || (e.isDir && l.scope == .sdcard)
    }

    func pull(_ e: FsEntry) async {
        guard canPull(e), let l = listed else { return }
        let tid = TransferRules.newId()
        let req: JSONValue = .object([
            "scope": l.arg, "path": .string(Self.join(l.path, e.name)), "kind": .string(e.kind),
            "size": e.size.map { .number($0) } ?? .null, "transfer": .string(tid), "dest": .object(["kind": .string("pick")]),
        ])
        transfer = TransferProgress(transfer: tid, name: e.name, push: false, total: e.isDir ? nil : e.size)
        working = true
        transferNote = nil
        pulledLocal = nil
        let raw = await hub.call("ccm:devfs-pull", [.string(id), req])
        working = false
        transfer = nil
        if DeviceToolText.isCancelled(raw) {
            transferNote = ToolNote(text: L.s("devtools.files.transfer.cancelled"), error: false)
            return
        }
        switch DeviceToolCall.outcome(raw) {
        case .failure(let f): transferNote = ToolNote(text: f.text, error: true)
        case .success(let v):
            pulledLocal = v.opt("local")
            transferNote = ToolNote(text: L.f("devtools.files.pull.done", v.text("name"), v.text("inDir")), error: false)
        }
    }

    func reveal() async {
        guard let local = pulledLocal else { return }
        _ = await hub.call("ccm:devfs-open", [.string(local), .string("reveal")])
    }

    func pickPush() async {
        await push(source: .object(["kind": .string("pick")]))
    }

    func requestDrop(_ paths: [String]) {
        guard writable, !working, listed != nil, !paths.isEmpty else { return }
        guard paths.count <= TransferRules.pushMax else {
            transferNote = ToolNote(text: L.f("devtools.files.push.tooMany", TransferRules.pushMax), error: true)
            return
        }
        transferNote = nil
        pendingDrop = paths
    }

    func dropOverwrites(_ paths: [String]) -> Bool {
        let existing = Set((state.value?.entries ?? []).filter { $0.kind == "file" }.map(\.name))
        return paths.contains { path in
            var isDir: ObjCBool = false
            return FileManager.default.fileExists(atPath: path, isDirectory: &isDir) && !isDir.boolValue
                && existing.contains((path as NSString).lastPathComponent)
        }
    }

    func submitDrop(_ paths: [String]) async {
        requestDrop(paths)
        guard let queued = pendingDrop else { return }
        if dropOverwrites(queued) { await confirmDrop() }
    }

    func confirmDrop() async {
        guard let paths = pendingDrop else { return }
        pendingDrop = nil
        await push(source: .object(["kind": .string("paths"), "paths": .array(paths.map { .string($0) })]))
    }

    private func push(source: JSONValue) async {
        guard writable, !working, let l = listed else { return }
        let tid = TransferRules.newId()
        let req: JSONValue = .object(["scope": l.arg, "dir": .string(l.path), "transfer": .string(tid), "source": source])
        transfer = TransferProgress(transfer: tid, name: "", push: true)
        working = true
        transferNote = nil
        pulledLocal = nil
        let raw = await hub.call("ccm:devfs-push", [.string(id), req])
        working = false
        transfer = nil
        if DeviceToolText.isCancelled(raw) {
            transferNote = ToolNote(text: L.s("devtools.files.transfer.cancelled"), error: false)
            return
        }
        switch DeviceToolCall.outcome(raw) {
        case .failure(let f): transferNote = ToolNote(text: f.text, error: true)
        case .success(let v):
            let pushed = v.strings("pushed").count
            let skipped = v.strings("skipped").count
            transferNote = ToolNote(text: L.f(skipped > 0 ? "devtools.files.push.doneSkipped" : "devtools.files.push.done", pushed, skipped), error: false)
            await load()
        }
    }
}
