import Foundation
import Observation
import OrreryBridge
import OrreryUI

public enum CheckpointScope: String, Sendable, Equatable, CaseIterable {
    case since, turn
}

public struct CheckpointFileDiff: Sendable, Equatable {
    public var path: String
    public var loading = true
    public var tooLarge = false
    public var failed = false
    public var patch = DiffPatch(header: [], hunks: [])
}

@MainActor
@Observable
public final class CheckpointModel {
    public private(set) var root = ""
    public private(set) var on: Bool?
    public private(set) var list: [Checkpoint] = []
    public private(set) var loading = true
    public private(set) var error: String?
    public private(set) var picked: String?
    public private(set) var scope = CheckpointScope.since
    public private(set) var files: [CheckpointFile] = []
    public private(set) var filesLoading = false
    public private(set) var filesError: String?
    public private(set) var diff: CheckpointFileDiff?
    public private(set) var busy = false
    public var note: GitNote?
    public var askingToggle = false
    @ObservationIgnored public var prefer: String?
    @ObservationIgnored public var mask: @Sendable (String) -> String = { $0 }
    @ObservationIgnored let core: CoreRepo
    @ObservationIgnored public var unsaved: (@MainActor (String) -> Bool)?
    @ObservationIgnored public var onChanged: (@MainActor () async -> Void)?
    @ObservationIgnored private var listToken = 0
    @ObservationIgnored private var filesToken = 0
    @ObservationIgnored private var diffToken = 0
    @ObservationIgnored private(set) var closed = false

    public init(core: CoreRepo) {
        self.core = core
    }

    public var pair: CheckpointPair? { picked.flatMap { CheckpointPair.turn(list, id: $0) } }

    var own: Checkpoint? { prefer.flatMap { id in list.first { CheckpointLabel.parse($0.label).terminalId == id } } }
    var foreign: Bool { prefer != nil && !loading && !list.isEmpty && own == nil }

    public func close() {
        closed = true
        listToken += 1
        filesToken += 1
        diffToken += 1
    }

    private func fetch() async -> Result<JSONValue, CoreOpError> {
        CoreRepo.settled(await core.call("ccm:cp-state", [.string(core.cwd)]))
    }

    private func take(state v: JSONValue) {
        root = v["root"]?.string ?? core.cwd
        on = v["on"]?.bool
        list = v["list"]?.array?.compactMap(Checkpoint.parse) ?? []
    }

    public func load() async {
        listToken += 1
        let mine = listToken
        loading = true
        error = nil
        let reply = await fetch()
        guard mine == listToken else { return }
        loading = false
        switch reply {
        case .success(let v):
            take(state: v)
        case .failure(let e):
            on = nil
            list = []
            error = Self.errorText(e)
        }
        if let id = list.first(where: { $0.id == picked })?.id ?? own?.id ?? list.first?.id {
            await pick(id)
        } else {
            picked = nil
            clearFiles()
        }
    }

    private func clearFiles() {
        filesToken += 1
        diffToken += 1
        files = []
        filesLoading = false
        filesError = nil
        diff = nil
        scope = .since
    }

    public func pick(_ id: String) async {
        guard list.contains(where: { $0.id == id }) else { return }
        if picked != id {
            picked = id
            note = nil
            scope = prefer != nil && pair != nil ? .turn : .since
        }
        if pair == nil { scope = .since }
        await loadFiles()
    }

    public func setScope(_ next: CheckpointScope) async {
        guard next != scope, next == .since || pair != nil else { return }
        scope = next
        note = nil
        await loadFiles()
    }

    func pickScope(_ next: CheckpointScope) {
        Task { await setScope(next) }
    }

    private func loadFiles() async {
        guard let id = picked else { return }
        filesToken += 1
        diffToken += 1
        let mine = filesToken
        files = []
        diff = nil
        filesError = nil
        filesLoading = true
        var req: [String: JSONValue] = ["root": .string(root), "id": .string(id)]
        if scope == .turn, let pair {
            req["id"] = .string(pair.before.id)
            req["to"] = .string(pair.after.id)
        }
        let reply = CoreRepo.settled(await core.call("ccm:cp-diff", [.object(req)]))
        guard mine == filesToken else { return }
        filesLoading = false
        switch reply {
        case .success(let v): files = v["files"]?.array?.compactMap(CheckpointFile.parse) ?? []
        case .failure(let e): filesError = Self.errorText(e)
        }
    }

    public func openDiff(_ path: String) async {
        guard scope == .turn, let pair else { return }
        diffToken += 1
        let mine = diffToken
        note = nil
        diff = CheckpointFileDiff(path: path)
        let req: [String: JSONValue] = ["root": .string(root), "from": .string(pair.before.id), "to": .string(pair.after.id), "path": .string(path)]
        let reply = CoreRepo.settled(await core.call("ccm:cp-file-diff", [.object(req)]))
        guard mine == diffToken, diff?.path == path else { return }
        diff?.loading = false
        switch reply {
        case .success(let v):
            if v["tooLarge"]?.bool == true {
                diff?.tooLarge = true
            } else {
                diff?.patch = DiffPatch.parse(v["text"]?.string ?? "")
            }
        case .failure(let e):
            diff?.failed = true
            note = GitNote(text: Self.errorText(e), error: true)
        }
    }

    public func closeDiff() {
        diffToken += 1
        diff = nil
    }

    private func held(_ path: String) -> Bool {
        guard let unsaved, unsaved(root + "/" + path) else { return false }
        note = GitNote(text: L.s("git.m2.unsaved"), error: true)
        return true
    }

    public func revertHunk(_ index: Int) async {
        guard !busy, scope == .turn, let open = diff, !open.loading, let patch = open.patch.patch(hunk: index) else { return }
        note = nil
        if held(open.path) { return }
        busy = true
        let req: [String: JSONValue] = ["root": .string(root), "path": .string(open.path), "patch": .string(patch)]
        let reply = CoreRepo.settled(await core.call("ccm:cp-revert-hunk", [.object(req)]))
        busy = false
        switch reply {
        case .success:
            if diff?.path == open.path, diff?.patch == open.patch { diff?.patch.hunks.remove(at: index) }
            note = GitNote(text: L.s("git.m2b.cp.hunkReverted"), error: false)
            await onChanged?()
            await reloadList()
        case .failure(let e):
            if e.cancelled { return }
            note = GitNote(text: e.code == "stale" ? L.s("git.m2b.cp.hunkStale") : Self.errorText(e), error: true)
        }
    }

    public func restore(_ path: String) async {
        guard !busy, scope == .since, let id = picked, files.contains(where: { $0.path == path }) else { return }
        note = nil
        if held(path) { return }
        busy = true
        let req: [String: JSONValue] = ["root": .string(root), "id": .string(id), "paths": .array([.string(path)])]
        let reply = CoreRepo.settled(await core.call("ccm:cp-restore", [.object(req)]))
        busy = false
        switch reply {
        case .success:
            note = GitNote(text: L.f("git.m2b.cp.restored", path), error: false)
            await onChanged?()
            if !closed, picked == id { await loadFiles() }
        case .failure(let e):
            if !e.cancelled { note = GitNote(text: Self.errorText(e), error: true) }
        }
    }

    private func reloadList() async {
        listToken += 1
        let mine = listToken
        let reply = await fetch()
        guard mine == listToken, case .success(let v) = reply else { return }
        take(state: v)
    }

    public func takeNow() async {
        guard !busy, on == true else { return }
        busy = true
        note = nil
        let reply = CoreRepo.settled(await core.call("ccm:cp-take", [.object(["root": .string(root), "label": .string("manual")])]))
        busy = false
        guard !closed else { return }
        switch reply {
        case .success(let v):
            picked = v["id"]?.string ?? picked
            scope = .since
            await load()
            note = GitNote(text: L.s("git.m2b.cp.taken"), error: false)
        case .failure(let e):
            note = GitNote(text: Self.errorText(e), error: true)
        }
    }

    public func askToggle() {
        guard !busy, on != nil else { return }
        askingToggle = true
    }

    public func toggle() async {
        guard !busy, askingToggle, let now = on else { return }
        askingToggle = false
        busy = true
        note = nil
        let reply = await core.call("ccm:cp-set", [.object(["root": .string(root), "on": .bool(!now)])])
        busy = false
        guard !closed else { return }
        guard case .success(.bool(true)) = reply else {
            note = GitNote(text: L.s("git.m2b.cp.setFailed"), error: true)
            return
        }
        await load()
    }

    static func errorText(_ e: CoreOpError) -> String {
        let known = ["denied", "busy", "unknown", "off", "unavailable"]
        let text = L.s("git.m2b.cp.error." + (known.contains(e.code) ? e.code : "failed"))
        return [text, e.detail ?? ""].filter { !$0.isEmpty }.joined(separator: " ")
    }
}

extension ChangesModel {
    public var hasCheckpoints: Bool { core != nil }

    public func openCheckpoints() async {
        guard let core, checkpoints == nil else { return }
        let next = CheckpointModel(core: core)
        next.unsaved = unsaved
        next.onChanged = { [weak self] in await self?.load() }
        checkpoints = next
        await next.load()
    }

    public func closeCheckpoints() {
        guard checkpoints?.busy != true else { return }
        checkpoints?.close()
        checkpoints = nil
    }
}
