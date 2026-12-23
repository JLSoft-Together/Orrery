import Foundation
import Observation
import OrreryBridge
import OrreryUI

public enum WorktreeBusy: Sendable, Equatable {
    case merge(String)
    case remove(String)
    case sweep, create, setup, config
}

@MainActor
@Observable
public final class WorktreeModel {
    public static let compareMax = 12

    public private(set) var repo = ""
    public private(set) var mainRoot: String?
    public var open = false
    public internal(set) var rows: RemoteLoad<[WorktreeRow]> = .idle
    public internal(set) var compare: [String: WorktreeCompare] = [:]
    public internal(set) var busy: WorktreeBusy?
    public var note: GitNote?
    public internal(set) var expanded: String?
    public internal(set) var files: RemoteLoad<WorktreeFiles> = .idle
    public var branchName = ""
    public internal(set) var cross: WorktreeCrossModel?
    public internal(set) var setupOffer: SetupOffer?
    public internal(set) var cleanupOffer: CleanupOffer?
    public internal(set) var checklists: [String: WorktreeChecklist] = [:]
    public internal(set) var checklistOpen: String?
    public var checklistDraft = ""
    public var scriptDraft = ""
    public internal(set) var scriptEditing: String?
    public internal(set) var checking: Set<String> = []
    public internal(set) var config: RemoteLoad<WorktreeConfig>?
    @ObservationIgnored var checkRepos: [String: String] = [:]
    @ObservationIgnored var configSeq = 0
    @ObservationIgnored public var runCheck: (@MainActor (String, String, String, @escaping @MainActor (Int32?) -> Void) -> Void)?
    public internal(set) var removals: [String: ChecklistRemoval] = [:]
    @ObservationIgnored var removalTimers: [String: Task<Void, Never>] = [:]
    @ObservationIgnored var undoDelay = Duration.seconds(6)
    @ObservationIgnored public var openTerminal: (@MainActor (String, String, String) -> Void)?
    @ObservationIgnored var flow = 0
    @ObservationIgnored public var sessions: @MainActor () -> [WorktreeSession] = { [] }
    @ObservationIgnored public var unsaved: (@MainActor (String) -> Bool)?
    @ObservationIgnored public var mask: @Sendable (String) -> String = { $0 }
    @ObservationIgnored public var onChanged: @MainActor () -> Void = {}
    @ObservationIgnored let channels: any Channels
    @ObservationIgnored let git: any GitSource
    @ObservationIgnored let now: () -> Date
    @ObservationIgnored var seq = 0
    @ObservationIgnored var scanSeq = 0
    @ObservationIgnored var fileSeq = 0

    public init(channels: any Channels, git: any GitSource, now: @escaping () -> Date = { Date() }) {
        self.channels = channels
        self.git = git
        self.now = now
    }

    public var list: [WorktreeRow] { rows.value ?? [] }
    public var removable: [WorktreeRow] { list.filter(canRemove) }

    public var newPath: String? {
        let name = branchName.trimmingCharacters(in: .whitespacesAndNewlines)
        return !repo.isEmpty && GitRefName.isValid(name) ? GitRefName.worktreePath(repo: mainRoot ?? repo, branch: name) : nil
    }

    public var canCreate: Bool { busy == nil && newPath != nil }

    public func setRepo(_ root: String?) {
        let next = root ?? ""
        guard next != repo else { return }
        Task { await flushRemovals() }
        repo = next
        mainRoot = nil
        seq += 1
        scanSeq += 1
        fileSeq += 1
        rows = .idle
        compare = [:]
        busy = nil
        note = nil
        expanded = nil
        files = .idle
        branchName = ""
        cross = nil
        flow += 1
        setupOffer = nil
        cleanupOffer = nil
        checklists = [:]
        checklistOpen = nil
        checklistDraft = ""
        scriptEditing = nil
        scriptDraft = ""
        config = nil
        configSeq += 1
        if open { Task { await scan(ask: true) } }
    }

    public func show() async {
        open = true
        note = nil
        await scan(ask: true)
    }

    public func close() {
        Task { await flushRemovals() }
        open = false
        flow += 1
        setupOffer = nil
        cleanupOffer = nil
        cross = nil
        config = nil
        configSeq += 1
        scriptEditing = nil
        expanded = nil
        fileSeq += 1
        files = .idle
    }

    public func toggleCross() {
        guard cross == nil, !repo.isEmpty else {
            cross = nil
            return
        }
        let next = WorktreeCrossModel(repo: repo, channels: channels, git: git, undoStore: .shared)
        next.sessions = sessions
        next.unsaved = unsaved
        next.mask = mask
        next.onChanged = onChanged
        cross = next
    }

    public func sessions(in row: WorktreeRow) -> [WorktreeSession] {
        sessions().filter { !$0.ended && Self.inside($0.cwd, row.path) }
    }

    public func blockers(_ row: WorktreeRow) -> [String] {
        var out = row.reasons
        if row.clean != true, !out.contains("dirty"), !out.contains("unknown") { out.append(row.clean == false ? "dirty" : "unknown") }
        if !sessions(in: row).isEmpty, !out.contains("open") { out.append("open") }
        return out
    }

    public func canRemove(_ row: WorktreeRow) -> Bool {
        row.eligible && row.clean == true && row.branch != nil && sessions(in: row).isEmpty
    }

    public func canMerge(_ row: WorktreeRow) -> Bool {
        guard row.branch != nil, row.mergedInto == nil, let c = compare[row.path] else { return false }
        return c.ahead > 0 && !c.merged
    }

    static func inside(_ child: String, _ parent: String) -> Bool {
        let c = child.count > 1 && child.hasSuffix("/") ? String(child.dropLast()) : child
        let p = parent.count > 1 && parent.hasSuffix("/") ? String(parent.dropLast()) : parent
        return c == p || c.hasPrefix(p + "/")
    }

    func request(_ channel: String, _ req: [String: JSONValue], ask: Bool = true) async -> Result<JSONValue, CoreOpError> {
        CoreRepo.settled(await CoreRepo(channels: channels, cwd: repo).call(channel, [.object(req)], ask: ask))
    }

    func activity() -> [String: JSONValue] {
        let cwds = sessions().map(\.cwd).filter { !$0.isEmpty }
        let at = (now().timeIntervalSince1970 * 1000).rounded()
        return [
            "busy": .array(cwds.map { .string($0) }),
            "sessions": .array(cwds.map { .object(["cwd": .string($0), "at": .number(at)]) }),
        ]
    }

    public func scan(ask: Bool) async {
        guard !repo.isEmpty else { return }
        scanSeq += 1
        let mine = scanSeq
        if rows.value == nil { rows = .loading }
        var req = activity()
        req["op"] = .string("scan")
        req["roots"] = .array([.string(repo)])
        let reply = await request("ccm:wt-sweep", req, ask: ask)
        let entries = WorktreeTable.entries(from: (try? await git.worktrees(repo: repo)) ?? [])
        guard mine == scanSeq else { return }
        mainRoot = entries.first?.main
        switch reply {
        case .failure(let e):
            rows = .failed(e)
        case .success(let v):
            let found = v["repos"]?.array?.flatMap { $0["worktrees"]?.array ?? [] }.compactMap(WorktreeRow.parse) ?? []
            rows = .ready(found)
            var next: [String: WorktreeCompare] = [:]
            for row in found.prefix(Self.compareMax) {
                guard let branch = row.branch else { continue }
                let reply = await request("ccm:wt-compare", ["dir": .string(row.root), "branch": .string(branch)], ask: false)
                guard mine == scanSeq else { return }
                if case .success(let v) = reply { next[row.path] = WorktreeCompare.parse(v) }
            }
            compare = next
            await loadChecklists(found, mine: mine)
        }
    }

    public func toggleFiles(_ row: WorktreeRow) async {
        fileSeq += 1
        let mine = fileSeq
        guard expanded != row.path, let branch = row.branch, let base = compare[row.path].map(\.base).flatMap({ $0.isEmpty ? nil : $0 }) ?? row.base else {
            expanded = nil
            files = .idle
            return
        }
        expanded = row.path
        files = .loading
        let reply = await request("ccm:wt-diff", ["dir": .string(row.root), "a": .string(base), "b": .string(branch)])
        guard mine == fileSeq else { return }
        switch reply {
        case .failure(let e):
            files = .failed(e)
        case .success(let v):
            let parsed: [WorktreeFile] = v["files"]?.array?.compactMap { f in
                f["path"]?.string.map { WorktreeFile(path: $0, status: f["status"]?.string ?? "", added: f["added"]?.int ?? 0, removed: f["removed"]?.int ?? 0, binary: f["binary"]?.bool ?? false) }
            } ?? []
            files = .ready(WorktreeFiles(files: parsed, truncated: v["truncated"]?.bool ?? false))
        }
    }

    public func errorText(_ e: CoreOpError) -> String {
        [L.s(WorktreeText.errorKey(e.code)), e.detail.map { String(mask($0).prefix(300)) } ?? ""].filter { !$0.isEmpty }.joined(separator: " ")
    }
}
