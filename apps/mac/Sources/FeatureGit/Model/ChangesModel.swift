import Foundation
import Observation
import OrreryBridge
import OrreryUI

public struct GitNote: Sendable, Equatable {
    public var text: String
    public var error: Bool
}

public enum GitConfirm: Sendable, Equatable {
    case discardFile(GitFileChange)
    case discardHunk(path: String, hunk: Int, preview: [String])
    case revertBlock(path: String, block: Int, preview: [String])
    case switchBranch(String)
    case discardAll(DiscardAllPlan)
}

@MainActor
@Observable
public final class ChangesModel {
    public let repo: String
    @ObservationIgnored public var onLoaded: ((String) -> Void)?
    @ObservationIgnored public var precommit: (@MainActor (String, [String]) async -> Bool)?
    public let comments: CommentsModel
    public internal(set) var phase: LoadPhase = .loading
    public internal(set) var files: [GitFileChange] = []
    public internal(set) var stats: [String: GitNumstat] = [:]
    public internal(set) var selected: String?
    public internal(set) var side: GitDiffSide = .unstaged
    public internal(set) var rows: [CodeLine] = []
    public internal(set) var added = 0
    public internal(set) var removed = 0
    public internal(set) var diffLoading = false
    public internal(set) var language: SyntaxLanguage?
    public internal(set) var busy = false
    public internal(set) var branches: [GitBranch] = []
    public var note: GitNote?
    public var confirm: GitConfirm?
    public var stashAsk: StashAsk?
    public var commitMessage = ""
    @ObservationIgnored public var unsaved: (@MainActor (String) -> Bool)?
    public internal(set) var canAmend = false
    public internal(set) var amendHead: String?
    @ObservationIgnored var amendText: String?
    @ObservationIgnored var amendToken = 0
    public internal(set) var stashes: StashPanelState?
    public internal(set) var checkpoints: CheckpointModel?
    public internal(set) var picture: ChangePicture?
    @ObservationIgnored var stashSeq = 0
    @ObservationIgnored let core: CoreRepo?
    @ObservationIgnored var coreReady = false
    @ObservationIgnored let git: any GitSource
    @ObservationIgnored var token = 0
    @ObservationIgnored var loadGen = 0
    @ObservationIgnored var numstatTask: Task<Void, Never>?
    @ObservationIgnored let watcher: any RepoWatching
    @ObservationIgnored var watchHandle: RepoWatchHandle?
    @ObservationIgnored var watchTask: Task<Void, Never>?
    @ObservationIgnored var loadTask: Task<Void, Never>?
    @ObservationIgnored var loadedOnce = false
    @ObservationIgnored public internal(set) var visible = false
    @ObservationIgnored var patch = DiffPatch(header: [], hunks: [])
    @ObservationIgnored var hunkOfRow: [Int: Int] = [:]
    public internal(set) var items: [DiffViewItem] = []
    public internal(set) var inline: DiffInline = .empty
    public internal(set) var currentBlock = 0
    public internal(set) var diffOptions = DiffOptions()
    public internal(set) var layout: DiffLayoutMode = .inline
    public internal(set) var split: DiffSplit = .empty
    public var popupBlock: Int?
    @ObservationIgnored var unified = ""
    @ObservationIgnored var commentMap = SplitCommentMap()
    @ObservationIgnored var rowIDs: [Int: Int] = [:]
    @ObservationIgnored var expanded: Set<String> = []

    public init(repo: String, git: any GitSource, defaults: UserDefaults = .standard, watcher: any RepoWatching = NoRepoWatcher(), channels: (any Channels)? = nil) {
        self.repo = repo
        self.core = channels.map { CoreRepo(channels: $0, cwd: repo) }
        self.git = git
        self.watcher = watcher
        self.comments = CommentsModel(repo: repo, defaults: defaults)
    }

    deinit {
        numstatTask?.cancel()
        watchTask?.cancel()
        loadTask?.cancel()
    }

    public var selectedChange: GitFileChange? { files.first { $0.path == selected } }
    public var stagedCount: Int { files.filter(\.staged).count }
    public var canCommit: Bool { !busy && (amending || stagedCount > 0) && !commitMessage.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty }
    public var currentBranch: String? { branches.first { $0.current }?.name }

    public func hunk(forRow id: Int) -> Int? { hunkOfRow[id] }
    public var canApplyHunks: Bool { patch.canApply && selectedChange.map { $0.kind != .untracked && $0.kind != .conflicted } ?? false }

    public func load() async {
        if files.isEmpty { phase = .loading }
        loadedOnce = true
        loadGen += 1
        let gen = loadGen
        let repo = repo
        let git = git
        numstatTask?.cancel()
        let numstat = Task { @MainActor [weak self] in
            let value = try? await git.numstat(repo: repo)
            guard !Task.isCancelled, let self, self.loadGen == gen, self.repo == repo else { return }
            self.stats = value ?? [:]
        }
        numstatTask = numstat
        do {
            let next = try await git.status(repo: repo)
            guard loadGen == gen else { return }
            files = next
            phase = next.isEmpty ? .empty : .ready
            let keep = next.first { $0.path == selected } ?? next.first
            if let keep {
                await select(keep.path, force: true)
            } else {
                clearDiff()
            }
            await numstat.value
        } catch {
            numstat.cancel()
            guard loadGen == gen else { return }
            files = []
            clearDiff()
            phase = .failed(LoadFailure(error))
        }
        guard loadGen == gen else { return }
        branches = (try? await git.branches(repo: repo)) ?? branches
        onLoaded?(repo)
        await refreshAmend(gen)
    }

    public func select(_ path: String, force: Bool = false) async {
        guard force || path != selected, let change = files.first(where: { $0.path == path }) else { return }
        if path != selected { comments.clearSelection() }
        selected = path
        if !force || (side == .unstaged && !change.unstaged) || (side == .staged && !change.staged) {
            side = change.unstaged ? .unstaged : .staged
        }
        await loadDiff(change)
    }

    public func show(_ next: GitDiffSide) async {
        guard next != side, let change = selectedChange else { return }
        side = next
        comments.clearSelection()
        await loadDiff(change)
    }

    public func pick(_ next: GitDiffSide) {
        Task { await show(next) }
    }

    func loadDiff(_ change: GitFileChange) async {
        token += 1
        let mine = token
        diffLoading = true
        let text = (try? await git.diff(repo: repo, change: change, side: side)) ?? ""
        let lang = SyntaxLanguage.detect(path: change.path)
        let options = diffOptions
        let parsed = await Task.detached(priority: .userInitiated) { Self.parse(text, language: lang, options: options) }.value
        guard mine == token else { return }
        rows = parsed.lines
        patch = parsed.patch
        hunkOfRow = parsed.hunks
        added = parsed.added
        removed = parsed.removed
        language = lang
        unified = text
        commentMap = SplitCommentMap(rows: parsed.lines)
        rowIDs = parsed.rowIDs
        expanded = []
        currentBlock = 0
        inline = parsed.inline
        split = .empty
        popupBlock = nil
        rebuildItems()
        if layout == .split { await recompute() }
        diffLoading = false
        comments.reconcile(path: change.path, rows: rows)
        await loadPicture(change, mine)
    }

    func clearDiff() {
        selected = nil
        picture = nil
        rows = []
        added = 0
        removed = 0
        hunkOfRow = [:]
        patch = DiffPatch(header: [], hunks: [])
        unified = ""
        commentMap = SplitCommentMap()
        rowIDs = [:]
        expanded = []
        inline = .empty
        split = .empty
        popupBlock = nil
        items = []
        currentBlock = 0
        diffLoading = false
    }

    struct Parsed: Sendable {
        var lines: [CodeLine]
        var patch: DiffPatch
        var hunks: [Int: Int]
        var added: Int
        var removed: Int
        var inline: DiffInline
        var rowIDs: [Int: Int]
    }

    nonisolated static func rowIDs(_ rows: [DiffRow]) -> [Int: Int] {
        var out: [Int: Int] = [:]
        var counters: [Int: Int] = [:]
        for r in rows where r.kind == .context || r.kind == .added || r.kind == .removed || r.kind == .note {
            guard let h = r.hunk else { continue }
            let n = counters[h, default: 0]
            counters[h] = n + 1
            out[DiffItemsBuilder.key(hunk: h, line: n)] = r.id
        }
        return out
    }

    nonisolated static func parse(_ text: String, language: SyntaxLanguage?, options: DiffOptions = DiffOptions()) -> Parsed {
        let rows = DiffParse.rows(text)
        let c = DiffParse.counts(rows)
        var lines = Self.lines(rows)
        if let language {
            let code = rows.indices.filter { [.context, .added, .removed].contains(rows[$0].kind) }
            let states = SyntaxTokenizer.states(code.map { rows[$0].text }, language)
            for (k, i) in code.enumerated() { lines[i].state = states[k] }
        }
        var hunks: [Int: Int] = [:]
        for r in rows where r.kind == .hunk { hunks[r.id] = r.hunk }
        return Parsed(
            lines: lines, patch: DiffPatch.parse(text), hunks: hunks, added: c.added, removed: c.removed,
            inline: DiffCore.inline(text, options: options), rowIDs: Self.rowIDs(rows)
        )
    }

    nonisolated static func lines(_ rows: [DiffRow]) -> [CodeLine] {
        rows.map { r in
            CodeLine(id: r.id, gutter: r.oldLine.map(String.init) ?? "", gutter2: r.newLine.map(String.init) ?? "", text: r.text, tone: tone(r.kind))
        }
    }

    nonisolated static func tone(_ kind: DiffRowKind) -> CodeLineTone {
        switch kind {
        case .added: .added
        case .removed: .removed
        case .hunk: .hunk
        case .meta, .note: .meta
        case .context: .plain
        }
    }

    nonisolated public static func tone(_ kind: GitChangeKind) -> Tone {
        switch kind {
        case .added, .untracked: .status(.done)
        case .deleted, .conflicted: .status(.error)
        case .renamed, .typeChanged: .accent
        case .modified: .status(.waiting)
        }
    }
}
