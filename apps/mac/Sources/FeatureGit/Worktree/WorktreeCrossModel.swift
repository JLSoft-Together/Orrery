import Foundation
import Observation
import OrreryBridge
import OrreryUI

public struct CrossSide: Sendable, Equatable, Identifiable {
    public var path: String
    public var branch: String
    public var id: String { path }
    public var name: String { "\(branch)  \((path as NSString).lastPathComponent)" }
}

public struct CrossPatch: Sendable, Equatable {
    public var file: WorktreeFile
    public var text: String
    public var tooLarge: Bool
    public var lines: [CodeLine]
    public var cut: Bool

    public static func == (a: CrossPatch, b: CrossPatch) -> Bool {
        a.file == b.file && a.text == b.text && a.tooLarge == b.tooLarge
    }
}

public enum CrossText {
    public static let maxLines = 3000

    public static func errorKey(_ code: String) -> String {
        switch code {
        case "dirty": "m8.wt.err.dirty"
        case "stale": "m8.wt.err.stale"
        case "missing": "m8.wt.err.missing"
        case "unknown", "not-repo": "m8.wt.err.unknown"
        case "denied": "m3.err.denied"
        case "unavailable": "m3.err.unavailable"
        default: "m3.err.failed"
        }
    }

    public static func lines(_ patch: String) -> (lines: [CodeLine], cut: Bool) {
        let all = patch.split(separator: "\n", maxSplits: maxLines, omittingEmptySubsequences: false)
        let lines = all.prefix(maxLines).enumerated().map { i, raw in
            let tone: CodeLineTone = if raw.hasPrefix("@@") { .hunk }
            else if raw.hasPrefix("+++") || raw.hasPrefix("---") || raw.hasPrefix("diff ") || raw.hasPrefix("index ") { .meta }
            else if raw.hasPrefix("+") { .added }
            else if raw.hasPrefix("-") { .removed }
            else { .plain }
            return CodeLine(id: i, gutter: "", text: String(raw), tone: tone)
        }
        return (lines, all.count > maxLines)
    }
}

@MainActor
@Observable
public final class WorktreeCrossModel {
    public let repo: String
    public internal(set) var sides: RemoteLoad<[CrossSide]> = .idle
    public private(set) var from: String?
    public private(set) var into: String?
    public private(set) var files: RemoteLoad<WorktreeFiles> = .idle
    public private(set) var selected: String?
    public private(set) var patch: RemoteLoad<CrossPatch> = .idle
    public private(set) var taking = false
    public var note: GitNote?
    @ObservationIgnored public var sessions: @MainActor () -> [WorktreeSession] = { [] }
    @ObservationIgnored public var unsaved: (@MainActor (String) -> Bool)?
    @ObservationIgnored public var mask: @Sendable (String) -> String = { $0 }
    @ObservationIgnored public var onChanged: @MainActor () -> Void = {}
    @ObservationIgnored let channels: any Channels
    @ObservationIgnored let git: any GitSource
    @ObservationIgnored private var listToken = 0
    @ObservationIgnored private var patchToken = 0

    public init(repo: String, channels: any Channels, git: any GitSource) {
        self.repo = repo
        self.channels = channels
        self.git = git
    }

    public var fromSide: CrossSide? { sides.value?.first { $0.path == from } }
    public var intoSide: CrossSide? { sides.value?.first { $0.path == into } }

    public var pair: (from: CrossSide, into: CrossSide)? {
        guard let a = fromSide, let b = intoSide, a.path != b.path, a.branch != b.branch else { return nil }
        return (a, b)
    }

    public var agentsInTarget: [WorktreeSession] {
        guard let target = intoSide else { return [] }
        let owner = { (cwd: String) in
            (self.sides.value ?? []).map(\.path).filter { WorktreeModel.inside(cwd, $0) }.max { $0.count < $1.count }
        }
        return sessions().filter { !$0.ended && owner($0.cwd) == target.path }
    }

    public var canTake: Bool {
        guard !taking, pair != nil, let shown = patch.value else { return false }
        return !shown.tooLarge && shown.file.status != "D"
    }

    public func start() async {
        if sides.value == nil { sides = .loading }
        switch await loadSides() {
        case .failure(let e): sides = .failed(e)
        case .success(let list):
            sides = .ready(list)
            if from == nil || !list.contains(where: { $0.path == from }) { from = list.dropFirst().first?.path }
            if into == nil || !list.contains(where: { $0.path == into }) { into = list.first?.path }
            await compare()
        }
    }

    public func choose(from path: String?) async {
        guard path != from else { return }
        from = path
        note = nil
        await compare()
    }

    public func choose(into path: String?) async {
        guard path != into else { return }
        into = path
        note = nil
        await compare()
    }

    public func compare() async {
        listToken += 1
        patchToken += 1
        let mine = listToken
        selected = nil
        patch = .idle
        guard let pair else {
            files = .idle
            return
        }
        files = .loading
        let reply = await request(pair.into.path, "ccm:wt-diff", ["dir": .string(pair.into.path), "a": .string(pair.into.branch), "b": .string(pair.from.branch)])
        guard mine == listToken else { return }
        switch reply {
        case .failure(let e): files = .failed(e)
        case .success(let v):
            let parsed: [WorktreeFile] = v["files"]?.array?.compactMap { f in
                f["path"]?.string.map { WorktreeFile(path: $0, status: f["status"]?.string ?? "", added: f["added"]?.int ?? 0, removed: f["removed"]?.int ?? 0, binary: f["binary"]?.bool ?? false) }
            } ?? []
            files = .ready(WorktreeFiles(files: parsed, truncated: v["truncated"]?.bool ?? false))
        }
    }

    public func select(_ file: WorktreeFile) async {
        patchToken += 1
        let mine = patchToken
        selected = file.path
        patch = .loading
        guard let pair else { return }
        let result = await loadPatch(pair, file)
        guard mine == patchToken else { return }
        switch result {
        case .failure(let e): patch = .failed(e)
        case .success(let p): patch = .ready(p)
        }
    }

    public func take() async {
        guard canTake, let pair, let shown = patch.value else { return }
        let target = (pair.into.path as NSString).appendingPathComponent(shown.file.path)
        note = nil
        if unsaved?(target) == true {
            note = GitNote(text: L.f("m8.wt.unsaved", shown.file.path), error: true)
            return
        }
        taking = true
        defer { taking = false }
        let mine = patchToken
        let fresh = await loadSides()
        let again = await loadPatch(pair, shown.file)
        guard mine == patchToken else { return }
        guard case .success(let list) = fresh, list.contains(pair.from), list.contains(pair.into), case .success(let now) = again, now == shown else {
            note = GitNote(text: L.s("m8.wt.err.stale"), error: true)
            await compare()
            return
        }
        if unsaved?(target) == true {
            note = GitNote(text: L.f("m8.wt.unsaved", shown.file.path), error: true)
            return
        }
        let reply = await request(pair.into.path, "ccm:wt-take", ["dir": .string(pair.into.path), "from": .string(pair.from.branch), "path": .string(shown.file.path)])
        switch reply {
        case .success:
            onChanged()
            await compare()
            note = GitNote(text: L.f("m8.wt.taken", shown.file.path, pair.into.branch), error: false)
        case .failure(let e):
            if e.code != "cancelled" {
                note = GitNote(text: [L.s(CrossText.errorKey(e.code)), e.detail.map { String(mask($0).prefix(300)) } ?? ""].filter { !$0.isEmpty }.joined(separator: " "), error: true)
            }
        }
    }

    private func loadSides() async -> Result<[CrossSide], CoreOpError> {
        do {
            let found = try await git.worktrees(repo: repo)
            return .success(found.compactMap { w in w.bare ? nil : w.branch.map { CrossSide(path: w.path, branch: $0) } })
        } catch {
            return .failure(CoreOpError("failed"))
        }
    }

    private func loadPatch(_ pair: (from: CrossSide, into: CrossSide), _ file: WorktreeFile) async -> Result<CrossPatch, CoreOpError> {
        let reply = await request(pair.into.path, "ccm:wt-file-diff", [
            "dir": .string(pair.into.path), "a": .string(pair.into.branch), "b": .string(pair.from.branch), "path": .string(file.path),
        ])
        switch reply {
        case .failure(let e): return .failure(e)
        case .success(let v):
            let text = v["text"]?.string ?? ""
            let tooLarge = v["tooLarge"]?.bool ?? false
            let built = await Task.detached(priority: .userInitiated) { CrossText.lines(text) }.value
            return .success(CrossPatch(file: file, text: text, tooLarge: tooLarge, lines: built.lines, cut: built.cut))
        }
    }

    private func request(_ dir: String, _ channel: String, _ req: [String: JSONValue]) async -> Result<JSONValue, CoreOpError> {
        CoreRepo.settled(await CoreRepo(channels: channels, cwd: dir).call(channel, [.object(req)], ask: true))
    }
}
